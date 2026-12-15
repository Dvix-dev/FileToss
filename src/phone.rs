//! Native Android/MTP support through the Windows Portable Devices (WPD) API.
//!
//! Paths look like `mtp:<Device friendly name>\<Storage>\folder\file`. Scans
//! are progressive: the top-level list appears immediately and folder sizes
//! fill in as they are weighed.

use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{json, Value};
use tokio::sync::mpsc;
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Devices::PortableDevices::{
    IEnumPortableDeviceObjectIDs, IPortableDevice, IPortableDeviceContent, IPortableDeviceManager,
    IPortableDeviceProperties, IPortableDevicePropVariantCollection, IPortableDeviceResources,
    IPortableDeviceValues, PortableDevice, PortableDeviceKeyCollection, PortableDeviceManager,
    PortableDevicePropVariantCollection, PortableDeviceValues, WPD_OBJECT_CONTENT_TYPE,
    WPD_OBJECT_NAME, WPD_OBJECT_ORIGINAL_FILE_NAME, WPD_OBJECT_SIZE, WPD_RESOURCE_DEFAULT,
    WPD_STORAGE_CAPACITY, WPD_STORAGE_FREE_SPACE_IN_BYTES,
};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PROPVARIANT};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemAlloc, CoTaskMemFree, CoUninitialize, IStream,
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, STREAM_SEEK_SET,
};
use windows::Win32::System::Variant::VT_LPWSTR;

use crate::model::{FileRec, Progress, ScanJob, ScanResult, TopFiles};
use crate::safety::{
    apply_phone_annotations, phone_parts, phone_protection_reason,
};

const FOLDER_GUID: windows::core::GUID =
    windows::core::GUID::from_u128(0x27e2e392_a111_48e0_ab0c_e17705a05f85);
const FUNCTIONAL_GUID: windows::core::GUID =
    windows::core::GUID::from_u128(0x99ed0160_17ff_4c44_9d98_1d7a6f941921);

#[derive(Debug, Clone, Serialize)]
pub struct PhoneInfo {
    pub name: String,
    pub path: String,
    pub storages: Vec<StorageInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StorageInfo {
    pub name: String,
    pub path: String,
    pub total: u64,
    pub free: u64,
    pub used: u64,
    pub spots: Vec<PhoneSpot>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PhoneSpot {
    pub label: String,
    pub path: String,
}

#[derive(Default)]
pub struct PhoneCache {
    ts: Option<Instant>,
    data: Vec<PhoneInfo>,
}

fn wide_nul(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

struct ComGuard {
    uninit: bool,
}

impl ComGuard {
    fn new() -> Self {
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        // RPC_E_CHANGED_MODE means COM is already initialized in another
        // apartment on this thread: do not balance it with CoUninitialize.
        Self {
            uninit: hr.is_ok(),
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.uninit {
            unsafe { CoUninitialize() };
        }
    }
}

unsafe fn take_pwstr(p: PWSTR) -> String {
    if p.is_null() {
        return String::new();
    }
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0 as *const c_void));
    s
}

fn value_string(values: &IPortableDeviceValues, key: &PROPERTYKEY) -> Option<String> {
    match unsafe { values.GetStringValue(key) } {
        Ok(p) => Some(unsafe { take_pwstr(p) }),
        Err(_) => None,
    }
}

fn device_ids(mgr: &IPortableDeviceManager) -> Result<Vec<String>, String> {
    let mut count = 0u32;
    let _ = unsafe { mgr.GetDevices(std::ptr::null_mut(), &mut count) };
    if count == 0 {
        return Ok(Vec::new());
    }
    let mut buf: Vec<PWSTR> = vec![PWSTR::null(); count as usize];
    let mut fetched = count;
    unsafe { mgr.GetDevices(buf.as_mut_ptr(), &mut fetched) }.map_err(|e| e.message())?;
    let mut out = Vec::with_capacity(fetched as usize);
    for p in buf.into_iter().take(fetched as usize) {
        out.push(unsafe { take_pwstr(p) });
    }
    Ok(out)
}

fn device_friendly_name(mgr: &IPortableDeviceManager, pnp_id: &str) -> String {
    let pnp_w = wide_nul(pnp_id);
    let mut len = 0u32;
    let _ = unsafe {
        mgr.GetDeviceFriendlyName(PCWSTR(pnp_w.as_ptr()), PWSTR::null(), &mut len)
    };
    if len == 0 {
        return pnp_id.to_string();
    }
    let mut buf = vec![0u16; len as usize + 1];
    let mut out_len = buf.len() as u32;
    let _ = unsafe {
        mgr.GetDeviceFriendlyName(
            PCWSTR(pnp_w.as_ptr()),
            PWSTR(buf.as_mut_ptr()),
            &mut out_len,
        )
    };
    let end = buf
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(out_len as usize)
        .min(buf.len());
    let name = String::from_utf16_lossy(&buf[..end]);
    if name.is_empty() {
        pnp_id.to_string()
    } else {
        name
    }
}

struct ObjInfo {
    name: String,
    is_dir: bool,
    size: u64,
}

struct PhoneDevice {
    device: IPortableDevice,
    content: IPortableDeviceContent,
    props: IPortableDeviceProperties,
    keys: windows::Win32::Devices::PortableDevices::IPortableDeviceKeyCollection,
}

impl PhoneDevice {
    fn open(pnp_id: &str) -> Result<Self, String> {
        let client_info: IPortableDeviceValues =
            unsafe { CoCreateInstance(&PortableDeviceValues, None, CLSCTX_INPROC_SERVER) }
                .map_err(|e| e.message())?;
        let device: IPortableDevice =
            unsafe { CoCreateInstance(&PortableDevice, None, CLSCTX_INPROC_SERVER) }
                .map_err(|e| e.message())?;
        let pnp_w = wide_nul(pnp_id);
        unsafe { device.Open(PCWSTR(pnp_w.as_ptr()), &client_info) }
            .map_err(|e| e.message())?;
        let content = unsafe { device.Content() }.map_err(|e| e.message())?;
        let props = unsafe { content.Properties() }.map_err(|e| e.message())?;
        let keys: windows::Win32::Devices::PortableDevices::IPortableDeviceKeyCollection =
            unsafe {
                CoCreateInstance(
                    &PortableDeviceKeyCollection,
                    None,
                    CLSCTX_INPROC_SERVER,
                )
            }
            .map_err(|e| e.message())?;
        for key in [
            &WPD_OBJECT_NAME,
            &WPD_OBJECT_ORIGINAL_FILE_NAME,
            &WPD_OBJECT_CONTENT_TYPE,
            &WPD_OBJECT_SIZE,
        ] {
            unsafe { keys.Add(key) }.map_err(|e| e.message())?;
        }
        Ok(Self {
            device,
            content,
            props,
            keys,
        })
    }

    fn open_for_path(path: &str) -> Result<(Self, Vec<String>, String), String> {
        let parts = phone_parts(path);
        if parts.is_empty() {
            return Err("Phone path has no device name.".to_string());
        }
        let want = parts[0];
        let mgr: IPortableDeviceManager =
            unsafe { CoCreateInstance(&PortableDeviceManager, None, CLSCTX_INPROC_SERVER) }
                .map_err(|e| e.message())?;
        let ids = device_ids(&mgr)?;
        let pnp = ids
            .iter()
            .find(|pnp| device_friendly_name(&mgr, pnp).eq_ignore_ascii_case(want))
            .cloned()
            .ok_or_else(|| {
                format!(
                    "Phone '{}' isn't connected (unlock it and pick File Transfer).",
                    want
                )
            })?;
        let dev = Self::open(&pnp)?;
        let parts_owned: Vec<String> = parts.iter().map(|p| (*p).to_string()).collect();
        Ok((dev, parts_owned, pnp))
    }

    fn children(&self, object_id: &str) -> Result<Vec<String>, String> {
        let id_w = wide_nul(object_id);
        let enumerator: IEnumPortableDeviceObjectIDs = unsafe {
            self.content
                .EnumObjects(0, PCWSTR(id_w.as_ptr()), None::<&IPortableDeviceValues>)
        }
        .map_err(|e| e.message())?;
        let mut out = Vec::new();
        loop {
            let mut arr = [PWSTR::null(); 128];
            let mut fetched = 0u32;
            let hr = unsafe { enumerator.Next(&mut arr, &mut fetched) };
            if fetched == 0 {
                break;
            }
            for p in arr.iter().take(fetched as usize) {
                out.push(unsafe { take_pwstr(*p) });
            }
            if hr.is_err() {
                break;
            }
        }
        Ok(out)
    }

    fn info(&self, object_id: &str) -> Result<ObjInfo, String> {
        let id_w = wide_nul(object_id);
        let values = unsafe {
            self.props
                .GetValues(PCWSTR(id_w.as_ptr()), &self.keys)
        }
        .map_err(|e| e.message())?;
        let name = value_string(&values, &WPD_OBJECT_ORIGINAL_FILE_NAME)
            .or_else(|| value_string(&values, &WPD_OBJECT_NAME))
            .unwrap_or_default();
        let content_type = unsafe { values.GetGuidValue(&WPD_OBJECT_CONTENT_TYPE) }.ok();
        let is_dir = matches!(content_type, Some(g) if g == FOLDER_GUID || g == FUNCTIONAL_GUID);
        let size = if is_dir {
            0
        } else {
            unsafe { values.GetUnsignedLargeIntegerValue(&WPD_OBJECT_SIZE) }.unwrap_or(0)
        };
        Ok(ObjInfo {
            name,
            is_dir,
            size,
        })
    }

    fn storage_info(&self, object_id: &str) -> Option<(String, u64, u64)> {
        let keys: windows::Win32::Devices::PortableDevices::IPortableDeviceKeyCollection =
            unsafe {
                CoCreateInstance(
                    &PortableDeviceKeyCollection,
                    None,
                    CLSCTX_INPROC_SERVER,
                )
            }
            .ok()?;
        for key in [
            &WPD_OBJECT_NAME,
            &WPD_OBJECT_ORIGINAL_FILE_NAME,
            &WPD_STORAGE_CAPACITY,
            &WPD_STORAGE_FREE_SPACE_IN_BYTES,
        ] {
            unsafe { keys.Add(key) }.ok()?;
        }
        let id_w = wide_nul(object_id);
        let values = unsafe { self.props.GetValues(PCWSTR(id_w.as_ptr()), &keys) }.ok()?;
        let cap = unsafe { values.GetUnsignedLargeIntegerValue(&WPD_STORAGE_CAPACITY) }.ok()?;
        if cap == 0 {
            return None;
        }
        let free = unsafe {
            values.GetUnsignedLargeIntegerValue(&WPD_STORAGE_FREE_SPACE_IN_BYTES)
        }
        .unwrap_or(0);
        let name = value_string(&values, &WPD_OBJECT_NAME)
            .or_else(|| value_string(&values, &WPD_OBJECT_ORIGINAL_FILE_NAME))?;
        Some((name, cap, free))
    }

    fn find_child(&self, parent_id: &str, name: &str) -> Result<Option<String>, String> {
        let kids = self.children(parent_id)?;
        let mut ci_match = None;
        for kid in kids {
            let info = match self.info(&kid) {
                Ok(i) => i,
                Err(_) => continue,
            };
            if info.name == name {
                return Ok(Some(kid));
            }
            if ci_match.is_none() && info.name.eq_ignore_ascii_case(name) {
                ci_match = Some(kid);
            }
        }
        Ok(ci_match)
    }

    /// Resolve `\Storage\folder\...` (the part after the device name).
    fn resolve_parts(&self, parts: &[String]) -> Result<String, String> {
        let mut current = "DEVICE".to_string();
        for part in parts.iter().skip(1) {
            current = self
                .find_child(&current, part)?
                .ok_or_else(|| format!("'{part}' not found on the phone"))?;
        }
        Ok(current)
    }

    fn resolve_path(&self, path: &str) -> Result<(String, Vec<String>), String> {
        let parts: Vec<String> = phone_parts(path).iter().map(|p| (*p).to_string()).collect();
        if parts.len() < 2 {
            return Err("That's the whole phone - open it and choose a storage first.".to_string());
        }
        let id = self.resolve_parts(&parts)?;
        Ok((id, parts))
    }

    fn open_stream(&self, object_id: &str) -> Result<IStream, String> {
        let resources: IPortableDeviceResources =
            unsafe { self.content.Transfer() }.map_err(|e| e.message())?;
        let id_w = wide_nul(object_id);
        let mut optimal = 0u32;
        let mut stream: Option<IStream> = None;
        unsafe {
            resources.GetStream(
                PCWSTR(id_w.as_ptr()),
                &WPD_RESOURCE_DEFAULT,
                0,
                &mut optimal,
                &mut stream,
            )
        }
        .map_err(|e| e.message())?;
        stream.ok_or_else(|| "The phone did not return a data stream.".to_string())
    }

    fn delete(&self, path: &str) -> Result<(), String> {
        let (object_id, parts) = self.resolve_path(path)?;
        let parent_parts = &parts[..parts.len().saturating_sub(1)];
        let parent_id = self.resolve_parts(parent_parts)?;
        let name = parts.last().cloned().unwrap_or_default();

        let collection: IPortableDevicePropVariantCollection = unsafe {
            CoCreateInstance(
                &PortableDevicePropVariantCollection,
                None,
                CLSCTX_INPROC_SERVER,
            )
        }
        .map_err(|e| e.message())?;
        let id_w = wide_nul(&object_id);
        let mut pv = PROPVARIANT::default();
        unsafe {
            (*pv.Anonymous.Anonymous).vt = VT_LPWSTR;
            let bytes = id_w.len() * std::mem::size_of::<u16>();
            let mem = CoTaskMemAlloc(bytes) as *mut u16;
            if mem.is_null() {
                return Err("Out of memory while preparing the phone delete.".to_string());
            }
            std::ptr::copy_nonoverlapping(id_w.as_ptr(), mem, id_w.len());
            (*pv.Anonymous.Anonymous).Anonymous.pwszVal = PWSTR(mem);
        }
        let add_result = unsafe { collection.Add(&pv) };
        unsafe {
            let _ = PropVariantClear(&mut pv);
        }
        add_result.map_err(|e| e.message())?;

        let mut results: Option<IPortableDevicePropVariantCollection> = None;
        unsafe { self.content.Delete(0, &collection, &mut results) }
            .map_err(|e| e.message())?;

        // Verify the object is actually gone.
        if let Ok(Some(_)) = self.find_child(&parent_id, &name) {
            return Err(
                "The phone refused to delete it (it may be in use or read-only).".to_string(),
            );
        }
        Ok(())
    }
}

impl Drop for PhoneDevice {
    fn drop(&mut self) {
        let _ = unsafe { self.device.Close() };
    }
}

// ---------------------------------------------------------------- listing

fn collect_phones() -> Vec<PhoneInfo> {
    let _com = ComGuard::new();
    let mgr: IPortableDeviceManager =
        match unsafe { CoCreateInstance(&PortableDeviceManager, None, CLSCTX_INPROC_SERVER) } {
            Ok(m) => m,
            Err(_) => return Vec::new(),
        };
    let ids = match device_ids(&mgr) {
        Ok(ids) => ids,
        Err(_) => return Vec::new(),
    };
    let spot_names = [
        "DCIM",
        "Download",
        "Movies",
        "Pictures",
        "Music",
        "Recordings",
        "Documents",
    ];
    let mut out = Vec::new();
    for pnp in ids {
        let friendly = device_friendly_name(&mgr, &pnp);
        let dev = match PhoneDevice::open(&pnp) {
            Ok(d) => d,
            Err(_) => continue,
        };
        let root_children = match dev.children("DEVICE") {
            Ok(c) => c,
            Err(_) => continue,
        };
        let mut storages = Vec::new();
        for obj in root_children {
            let Some((st_name, cap, free)) = dev.storage_info(&obj) else {
                continue;
            };
            let dev_path = format!("mtp:{friendly}");
            let st_path = format!("{dev_path}\\{st_name}");
            let mut spots = Vec::new();
            if let Ok(kids) = dev.children(&obj) {
                let tops: HashSet<String> = kids
                    .iter()
                    .filter_map(|id| dev.info(id).ok())
                    .filter(|i| i.is_dir)
                    .map(|i| i.name)
                    .collect();
                for label in spot_names {
                    if tops.contains(label) {
                        spots.push(PhoneSpot {
                            label: label.to_string(),
                            path: format!("{st_path}\\{label}"),
                        });
                    }
                }
            }
            storages.push(StorageInfo {
                name: st_name,
                path: st_path,
                total: cap,
                free,
                used: cap.saturating_sub(free),
                spots,
            });
        }
        if !storages.is_empty() {
            out.push(PhoneInfo {
                name: friendly.clone(),
                path: format!("mtp:{friendly}"),
                storages,
            });
        }
    }
    out
}

/// Cached phone listing (so a busy phone never stalls the start page).
pub fn list_phones(cache: &Mutex<PhoneCache>, max_age: Duration) -> Vec<PhoneInfo> {
    {
        let guard = cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ts) = guard.ts {
            if ts.elapsed() < max_age {
                return guard.data.clone();
            }
        }
    }
    let data = collect_phones();
    let mut guard = cache.lock().unwrap_or_else(|e| e.into_inner());
    guard.ts = Some(Instant::now());
    guard.data = data.clone();
    data
}

// ---------------------------------------------------------------- scanning

fn norm_key(path: &str) -> String {
    path.trim_end_matches(['\\', '/']).to_lowercase()
}

pub struct PhoneScanJob {
    root: String,
    cancelled: AtomicBool,
    done: AtomicBool,
    error: Mutex<Option<String>>,
    files: AtomicU64,
    bytes: AtomicU64,
    current: Mutex<String>,
    started: Instant,
    inner: Mutex<PhoneInner>,
}

#[derive(Default)]
struct PhoneInner {
    children: Option<Vec<FileRec>>,
    top: TopFiles,
    gone: HashSet<String>,
    errors: u64,
}

impl PhoneScanJob {
    pub fn new(root: &str) -> Self {
        let parts = phone_parts(root);
        let normalized = if parts.is_empty() {
            root.to_string()
        } else {
            format!("mtp:{}", parts.join("\\"))
        };
        Self {
            root: normalized,
            cancelled: AtomicBool::new(false),
            done: AtomicBool::new(false),
            error: Mutex::new(None),
            files: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            current: Mutex::new(String::new()),
            started: Instant::now(),
            inner: Mutex::new(PhoneInner::default()),
        }
    }

    pub fn run(&self) {
        let _com = ComGuard::new();
        let outcome = self.scan();
        if self.cancelled.load(Ordering::Acquire) {
            *self.error.lock().unwrap_or_else(|e| e.into_inner()) =
                Some("Scan cancelled".to_string());
        } else if let Err(e) = outcome {
            *self.error.lock().unwrap_or_else(|e| e.into_inner()) = Some(e);
        }
        self.done.store(true, Ordering::Release);
    }

    fn set_current(&self, path: &str) {
        if let Ok(mut current) = self.current.try_lock() {
            *current = path.get(4..).unwrap_or(path).to_string();
        }
    }

    fn scan(&self) -> Result<(), String> {
        let (dev, parts, _pnp) = PhoneDevice::open_for_path(&self.root)?;
        let root_id = dev.resolve_parts(&parts)?;
        let base = self.root.trim_end_matches('\\').to_string();
        let top_ids = dev.children(&root_id)?;

        let mut children: Vec<FileRec> = Vec::new();
        let mut dir_work: Vec<(String, String)> = Vec::new();
        let mut index: HashMap<String, usize> = HashMap::new();

        for obj in top_ids {
            if self.cancelled.load(Ordering::Acquire) {
                return Ok(());
            }
            let info = match dev.info(&obj) {
                Ok(i) => i,
                Err(_) => {
                    self.inner.lock().unwrap_or_else(|e| e.into_inner()).errors += 1;
                    continue;
                }
            };
            let path = format!("{}\\{}", base, info.name);
            if info.is_dir {
                let idx = children.len();
                let mut rec = FileRec::dir(
                    info.name,
                    path.clone(),
                    0,
                    0,
                    0,
                    0.0,
                    false,
                    0,
                    Some(true),
                );
                apply_phone_annotations(&mut rec);
                children.push(rec);
                index.insert(norm_key(&path), idx);
                dir_work.push((obj, path));
            } else {
                let mut rec =
                    FileRec::file(info.name, path, info.size, info.size, 0.0, false, false);
                apply_phone_annotations(&mut rec);
                self.files.fetch_add(1, Ordering::Relaxed);
                self.bytes.fetch_add(info.size, Ordering::Relaxed);
                self.inner.lock().unwrap_or_else(|e| e.into_inner()).top.push(rec.clone());
                children.push(rec);
            }
        }

        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .children = Some(children);

        // Weigh Android last: app storage is slow and rarely the best target.
        dir_work.sort_by_key(|(_, path)| {
            path.rsplit('\\')
                .next()
                .is_some_and(|name| name.eq_ignore_ascii_case("android"))
        });

        for (folder_id, folder_path) in dir_work {
            if self.cancelled.load(Ordering::Acquire) {
                return Ok(());
            }
            self.set_current(&folder_path);
            let mut stack = vec![(folder_id, folder_path.clone())];
            while let Some((oid, path)) = stack.pop() {
                if self.cancelled.load(Ordering::Acquire) {
                    return Ok(());
                }
                self.set_current(&path);
                let sub_ids = match dev.children(&oid) {
                    Ok(ids) => ids,
                    Err(_) => {
                        self.inner.lock().unwrap_or_else(|e| e.into_inner()).errors += 1;
                        continue;
                    }
                };
                for cid in sub_ids {
                    if self.cancelled.load(Ordering::Acquire) {
                        return Ok(());
                    }
                    let info = match dev.info(&cid) {
                        Ok(i) => i,
                        Err(_) => {
                            self.inner.lock().unwrap_or_else(|e| e.into_inner()).errors += 1;
                            continue;
                        }
                    };
                    let sub_path = format!("{}\\{}", path, info.name);
                    if info.is_dir {
                        stack.push((cid, sub_path));
                        continue;
                    }
                    self.files.fetch_add(1, Ordering::Relaxed);
                    self.bytes.fetch_add(info.size, Ordering::Relaxed);
                    let mut rec = FileRec::file(
                        info.name.clone(),
                        sub_path,
                        info.size,
                        info.size,
                        0.0,
                        false,
                        false,
                    );
                    apply_phone_annotations(&mut rec);
                    {
                        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                        inner.top.push(rec);
                        if let Some(&idx) = index.get(&norm_key(&folder_path)) {
                            if let Some(ch) = inner
                                .children
                                .as_mut()
                                .and_then(|children| children.get_mut(idx))
                            {
                                ch.size = ch.size.saturating_add(info.size);
                                if let Some(files) = ch.files.as_mut() {
                                    *files = files.saturating_add(1);
                                }
                                ch.logical = Some(ch.size);
                            }
                        }
                    }
                }
            }
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(&idx) = index.get(&norm_key(&folder_path)) {
                if let Some(ch) = inner
                    .children
                    .as_mut()
                    .and_then(|children| children.get_mut(idx))
                {
                    ch.pending = Some(false);
                }
            }
        }
        Ok(())
    }

    fn is_gone(inner: &PhoneInner, path: &str) -> bool {
        let p = norm_key(path);
        inner
            .gone
            .iter()
            .any(|g| p == *g || p.starts_with(&format!("{g}\\")))
    }
}

impl ScanJob for PhoneScanJob {
    fn progress(&self) -> Progress {
        Progress {
            root: self.root.clone(),
            done: self.done.load(Ordering::Acquire),
            error: self.error.lock().unwrap_or_else(|e| e.into_inner()).clone(),
            files: self.files.load(Ordering::Relaxed),
            bytes: self.bytes.load(Ordering::Relaxed),
            current: self
                .current
                .try_lock()
                .map(|c| c.clone())
                .unwrap_or_default(),
            elapsed: self.started.elapsed().as_secs_f64(),
        }
    }

    fn result(&self) -> Option<ScanResult> {
        let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let children_src = inner.children.as_ref()?;
        let mut kids: Vec<FileRec> = children_src
            .iter()
            .filter(|c| !Self::is_gone(&inner, &c.path))
            .cloned()
            .collect();
        kids.sort_by(|a, b| b.size.cmp(&a.size));
        let total: u64 = kids.iter().map(|c| c.size).sum();
        let top: Vec<FileRec> = inner
            .top
            .sorted()
            .into_iter()
            .filter(|r| !Self::is_gone(&inner, &r.path))
            .collect();
        Some(ScanResult {
            root: self.root.clone(),
            total,
            cloud: 0,
            errors: inner.errors,
            children: kids,
            top_files: top,
            elapsed: self.started.elapsed().as_secs_f64(),
            partial: Some(!self.done.load(Ordering::Acquire)),
            phone: Some(true),
        })
    }

    fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    fn is_done(&self) -> bool {
        self.done.load(Ordering::Acquire)
    }

    fn forget(&self, path: &str) {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.gone.insert(norm_key(path));
    }
}

// ---------------------------------------------------------------- previews & actions

fn read_head(stream: &IStream, max: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(max);
    let mut buf = vec![0u8; max.min(64 * 1024)];
    while out.len() < max {
        let want = (max - out.len()).min(buf.len()) as u32;
        let mut got = 0u32;
        let hr = unsafe {
            stream.Read(
                buf.as_mut_ptr() as *mut c_void,
                want,
                Some(&mut got),
            )
        };
        if hr.is_err() || got == 0 {
            break;
        }
        out.extend_from_slice(&buf[..got as usize]);
    }
    Ok(out)
}

fn file_ext(name: &str) -> String {
    std::path::Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_lowercase()))
        .unwrap_or_default()
}

pub fn peek(vpath: &str) -> Value {
    let _com = ComGuard::new();
    let result = (|| -> Result<Value, String> {
        let (dev, parts, _) = PhoneDevice::open_for_path(vpath)?;
        let object_id = dev.resolve_parts(&parts)?;
        let info = dev.info(&object_id)?;
        let base = vpath.trim_end_matches(['\\', '/']).to_string();
        if info.is_dir {
            let mut items: Vec<(String, bool, u64)> = Vec::new();
            let mut images = Vec::new();
            for cid in dev.children(&object_id)? {
                if items.len() >= 400 {
                    break;
                }
                let ci = match dev.info(&cid) {
                    Ok(i) => i,
                    Err(_) => continue,
                };
                if !ci.is_dir
                    && matches!(
                        file_ext(&ci.name).as_str(),
                        ".jpg" | ".jpeg" | ".png" | ".gif" | ".webp" | ".bmp"
                    )
                    && ci.size < 12 * 1024 * 1024
                    && images.len() < 6
                {
                    images.push(format!("{base}\\{}", ci.name));
                }
                items.push((ci.name, ci.is_dir, ci.size));
            }
            items.sort_by(|a, b| {
                b.1.cmp(&a.1)
                    .then_with(|| b.2.cmp(&a.2))
                    .then_with(|| a.0.cmp(&b.0))
            });
            let count = items.len();
            let out: Vec<Value> = items
                .into_iter()
                .take(40)
                .map(|(name, is_dir, size)| {
                    json!({"name": name, "isDir": is_dir, "size": size})
                })
                .collect();
            return Ok(json!({"kind": "dir", "items": out, "count": count, "images": images}));
        }
        let stream = dev.open_stream(&object_id)?;
        let raw = read_head(&stream, 6000)?;
        let head_len = raw.len().min(2000);
        if raw[..head_len].contains(&0) {
            return Ok(json!({"kind": "binary"}));
        }
        Ok(json!({"kind": "text", "text": String::from_utf8_lossy(&raw)}))
    })();
    match result {
        Ok(v) => v,
        Err(e) => json!({"kind": "error", "error": e}),
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PhoneStat {
    pub is_dir: bool,
    pub size: u64,
}

pub fn stat(vpath: &str) -> Result<PhoneStat, String> {
    let _com = ComGuard::new();
    let (dev, parts, _) = PhoneDevice::open_for_path(vpath)?;
    let id = dev.resolve_parts(&parts)?;
    let info = dev.info(&id)?;
    Ok(PhoneStat {
        is_dir: info.is_dir,
        size: info.size,
    })
}

/// Stream a byte range of a phone file into an async channel.
pub fn stream_range(
    vpath: &str,
    start: u64,
    length: u64,
    tx: mpsc::Sender<Result<axum::body::Bytes, io::Error>>,
) {
    let path = vpath.to_string();
    std::thread::spawn(move || {
        let _com = ComGuard::new();
        let result = (|| -> Result<(), String> {
            let (dev, parts, _) = PhoneDevice::open_for_path(&path)?;
            let id = dev.resolve_parts(&parts)?;
            let stream = dev.open_stream(&id)?;
            if start > 0 {
                unsafe { stream.Seek(start as i64, STREAM_SEEK_SET, None) }
                    .map_err(|e| e.message())?;
            }
            let mut buf = vec![0u8; 256 * 1024];
            let mut remaining = length;
            while remaining > 0 {
                let want = remaining.min(buf.len() as u64) as u32;
                let mut got = 0u32;
                let hr = unsafe {
                    stream.Read(
                        buf.as_mut_ptr() as *mut c_void,
                        want,
                        Some(&mut got),
                    )
                };
                if hr.is_err() || got == 0 {
                    break;
                }
                let chunk = axum::body::Bytes::copy_from_slice(&buf[..got as usize]);
                if tx.blocking_send(Ok(chunk)).is_err() {
                    break;
                }
                remaining = remaining.saturating_sub(got as u64);
            }
            Ok(())
        })();
        if let Err(e) = result {
            let _ = tx.blocking_send(Err(io::Error::other(e)));
        }
    });
}

pub fn copy_local(vpath: &str) -> Result<PathBuf, String> {
    let _com = ComGuard::new();
    let (dev, parts, _) = PhoneDevice::open_for_path(vpath)?;
    let id = dev.resolve_parts(&parts)?;
    let stream = dev.open_stream(&id)?;
    let dir = crate::util::temp_dir().join("filetoss-preview");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let name = parts.last().cloned().unwrap_or_else(|| "phone-file".to_string());
    let dest = dir.join(name);
    let mut file = std::fs::File::create(&dest).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let mut got = 0u32;
        let hr = unsafe {
            stream.Read(
                buf.as_mut_ptr() as *mut c_void,
                buf.len() as u32,
                Some(&mut got),
            )
        };
        if hr.is_err() || got == 0 {
            break;
        }
        file.write_all(&buf[..got as usize])
            .map_err(|e| e.to_string())?;
    }
    let _ = file.flush();
    Ok(dest)
}

pub fn delete(vpath: &str) -> Result<(), String> {
    let _com = ComGuard::new();
    let (dev, _, _) = PhoneDevice::open_for_path(vpath)?;
    dev.delete(vpath)
}

pub fn reveal_target(vpath: &str) -> Result<String, String> {
    let _com = ComGuard::new();
    let (dev, parts, pnp) = PhoneDevice::open_for_path(vpath)?;
    let parent_parts = if parts.len() > 2 {
        &parts[..parts.len() - 1]
    } else {
        &parts[..]
    };
    // Resolve first so a disconnected phone yields a clear error.
    dev.resolve_parts(parent_parts)?;
    let tail = parent_parts.iter().skip(1).cloned().collect::<Vec<_>>().join("\\");
    let base = "::{20D04FE0-3AEA-1069-A2D8-08002B30309D}";
    if tail.is_empty() {
        Ok(format!("{base}\\{pnp}"))
    } else {
        Ok(format!("{base}\\{pnp}\\{tail}"))
    }
}

pub fn protection_reason(vpath: &str) -> Option<String> {
    phone_protection_reason(vpath)
}

pub fn clear_preview_cache() {
    let dir = crate::util::temp_dir().join("filetoss-preview");
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for entry in rd.flatten() {
            if entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}


