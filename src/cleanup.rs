//! Guided cleanup: finds common junk and groups it by category.
//!
//! Categories: temporary files, caches, old installers, crash dumps and
//! leftover update folders. The scan runs as its own background job. Every
//! item is checked against the protected-path rules, so nothing that the
//! trash endpoint would refuse is listed.

use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use rayon::prelude::*;
use serde::Serialize;

use crate::model::{ext_of, Progress};
use crate::safety::protection_reason;
use crate::scan::file_atomic_attrs;
use crate::util::{home_dir, norm_key};

pub const CAT_TEMP: &str = "temp";
pub const CAT_CACHE: &str = "cache";
pub const CAT_INSTALLERS: &str = "installers";
pub const CAT_DUMPS: &str = "dumps";
pub const CAT_UPDATES: &str = "updates";

const MAX_ITEMS: usize = 300;
const INSTALLER_AGE_SECS: u64 = 60 * 24 * 3600;
const INSTALLER_EXTS: &[&str] = &["exe", "msi", "msix", "msp", "appx", "dmg", "pkg"];
const CACHE_NAMES: &[&str] = &[
    "cache",
    "caches",
    "cache2",
    "code cache",
    "gpucache",
    "shadercache",
    "cachestorage",
    "inetcache",
    "dxcache",
    "glcache",
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanItem {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub dir: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanGroup {
    pub category: String,
    pub size: u64,
    pub count: u64,
    pub items: Vec<CleanItem>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupResult {
    pub groups: Vec<CleanGroup>,
    pub total: u64,
}

struct Locations {
    temp_roots: Vec<PathBuf>,
    cache_roots: Vec<(PathBuf, usize)>,
    user_dirs: Vec<PathBuf>,
    dump_roots: Vec<PathBuf>,
    update_roots: Vec<PathBuf>,
}

#[cfg(windows)]
fn discover() -> Locations {
    let home = home_dir();
    let local = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join("AppData").join("Local"));
    let roaming = env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join("AppData").join("Roaming"));

    let mut temp_roots: Vec<PathBuf> = Vec::new();
    if let Some(t) = env::var_os("TEMP") {
        temp_roots.push(PathBuf::from(t));
    }
    let local_temp = local.join("Temp");
    if !temp_roots.iter().any(|p| norm_key(p) == norm_key(&local_temp)) {
        temp_roots.push(local_temp);
    }

    let cache_roots = vec![
        (local.join("Microsoft").join("Windows").join("INetCache"), 0),
        (local.clone(), 2),
        (local.join("Microsoft").join("Edge").join("User Data"), 3),
        (local.join("Google").join("Chrome").join("User Data"), 3),
        (local.join("BraveSoftware").join("Brave-Browser").join("User Data"), 3),
        (local.join("Mozilla").join("Firefox").join("Profiles"), 2),
        (roaming.join("Mozilla").join("Firefox").join("Profiles"), 2),
        (local.join("NVIDIA"), 2),
        (local.join("Opera Software"), 2),
    ];

    let user_dirs = [
        home.join("Downloads"),
        home.join("Desktop"),
        home.join("Documents"),
        home.join("OneDrive").join("Downloads"),
    ]
    .into_iter()
    .filter(|p| p.is_dir())
    .collect();

    let wer = local.join("Microsoft").join("Windows").join("WER");
    let dump_roots = [
        local.join("CrashDumps"),
        wer.join("ReportArchive"),
        wer.join("ReportQueue"),
    ]
    .into_iter()
    .filter(|p| p.is_dir())
    .collect();

    let sys = env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
    let sys_root = format!("{}\\", sys.trim_end_matches('\\'));
    let update_roots = ["$WINDOWS.~BT", "$WINDOWS.~WS", "Windows.old"]
        .iter()
        .map(|name| Path::new(&sys_root).join(name))
        .filter(|p| p.is_dir())
        .collect();

    Locations {
        temp_roots,
        cache_roots,
        user_dirs,
        dump_roots,
        update_roots,
    }
}

#[cfg(not(windows))]
fn discover() -> Locations {
    let home = home_dir();
    let cache = home.join(".cache");
    let cache_roots = if cache.is_dir() {
        vec![(cache, 1)]
    } else {
        Vec::new()
    };
    let user_dirs = [home.join("Downloads"), home.join("Desktop"), home.join("Documents")]
        .into_iter()
        .filter(|p| p.is_dir())
        .collect();
    Locations {
        temp_roots: Vec::new(),
        cache_roots,
        user_dirs,
        dump_roots: Vec::new(),
        update_roots: Vec::new(),
    }
}

pub struct CleanupJob {
    cancelled: AtomicBool,
    done: AtomicBool,
    error: Mutex<Option<String>>,
    files: AtomicU64,
    current: Mutex<String>,
    result: Mutex<Option<CleanupResult>>,
    started: Instant,
}

impl Default for CleanupJob {
    fn default() -> Self {
        Self::new()
    }
}

impl CleanupJob {
    pub fn new() -> Self {
        Self {
            cancelled: AtomicBool::new(false),
            done: AtomicBool::new(false),
            error: Mutex::new(None),
            files: AtomicU64::new(0),
            current: Mutex::new(String::new()),
            result: Mutex::new(None),
            started: Instant::now(),
        }
    }

    pub fn run(&self) {
        let outcome = self.collect();
        if self.cancelled.load(Ordering::Acquire) {
            *self.error.lock().unwrap_or_else(|e| e.into_inner()) =
                Some("Scan cancelled".to_string());
        } else {
            match outcome {
                Ok(result) => {
                    *self.result.lock().unwrap_or_else(|e| e.into_inner()) = Some(result);
                }
                Err(e) => {
                    *self.error.lock().unwrap_or_else(|e| e.into_inner()) = Some(e);
                }
            }
        }
        self.done.store(true, Ordering::Release);
    }

    pub fn progress(&self) -> Progress {
        Progress {
            root: String::new(),
            done: self.done.load(Ordering::Acquire),
            error: self.error.lock().unwrap_or_else(|e| e.into_inner()).clone(),
            files: self.files.load(Ordering::Relaxed),
            bytes: 0,
            current: self
                .current
                .try_lock()
                .map(|c| c.clone())
                .unwrap_or_default(),
            elapsed: self.started.elapsed().as_secs_f64(),
        }
    }

    pub fn result(&self) -> Option<CleanupResult> {
        if !self.done.load(Ordering::Acquire) {
            return None;
        }
        self.result.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    pub fn is_done(&self) -> bool {
        self.done.load(Ordering::Acquire)
    }

    fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    fn set_current(&self, path: &Path) {
        if let Ok(mut current) = self.current.try_lock() {
            *current = path.to_string_lossy().into_owned();
        }
    }

    fn collect(&self) -> Result<CleanupResult, String> {
        let locs = discover();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let temp_items = self.flat_items(&locs.temp_roots);

        let cache_dirs = self.find_cache_dirs(&locs.cache_roots);
        let cache_items: Vec<CleanItem> = cache_dirs
            .par_iter()
            .filter_map(|dir| self.dir_item(dir))
            .collect();

        let (installer_items, mut dump_items) =
            self.user_files(&locs.user_dirs, now, INSTALLER_AGE_SECS);
        dump_items.extend(self.flat_items(&locs.dump_roots));

        let update_items: Vec<CleanItem> = locs
            .update_roots
            .iter()
            .filter_map(|dir| self.dir_item(dir))
            .collect();

        if self.cancelled() {
            return Err("Scan cancelled".to_string());
        }

        let mut groups = Vec::new();
        push_group(&mut groups, CAT_TEMP, temp_items);
        push_group(&mut groups, CAT_CACHE, cache_items);
        push_group(&mut groups, CAT_INSTALLERS, installer_items);
        push_group(&mut groups, CAT_DUMPS, dump_items);
        push_group(&mut groups, CAT_UPDATES, update_items);
        groups.sort_by(|a, b| b.size.cmp(&a.size));
        let total = groups.iter().map(|g| g.size).sum();
        Ok(CleanupResult { groups, total })
    }

    /// One item for every top-level entry in each folder.
    fn flat_items(&self, roots: &[PathBuf]) -> Vec<CleanItem> {
        let parts: Vec<Vec<CleanItem>> = roots
            .par_iter()
            .map(|root| {
                let mut out = Vec::new();
                self.set_current(root);
                let Ok(rd) = fs::read_dir(root) else {
                    return out;
                };
                for entry in rd.flatten() {
                    if self.cancelled() {
                        break;
                    }
                    let p = entry.path();
                    let Ok(md) = entry.metadata() else {
                        continue;
                    };
                    let (skip, cloud) = file_atomic_attrs(&md);
                    if skip {
                        continue;
                    }
                    let pstr = p.to_string_lossy().into_owned();
                    if protection_reason(&pstr).is_some() {
                        continue;
                    }
                    let size = if md.is_dir() {
                        self.dir_size(&p)
                    } else if cloud {
                        0
                    } else {
                        self.files.fetch_add(1, Ordering::Relaxed);
                        md.len()
                    };
                    if size == 0 {
                        continue;
                    }
                    out.push(CleanItem {
                        name: entry.file_name().to_string_lossy().into_owned(),
                        path: pstr,
                        size,
                        dir: md.is_dir(),
                    });
                }
                out
            })
            .collect();
        parts.into_iter().flatten().collect()
    }

    /// Whole folder as one item, if it exists, has data and is not protected.
    fn dir_item(&self, dir: &Path) -> Option<CleanItem> {
        if self.cancelled() || !dir.is_dir() {
            return None;
        }
        let pstr = dir.to_string_lossy().into_owned();
        if protection_reason(&pstr).is_some() {
            return None;
        }
        let size = self.dir_size(dir);
        if size == 0 {
            return None;
        }
        Some(CleanItem {
            name: dir.file_name()?.to_string_lossy().into_owned(),
            path: pstr,
            size,
            dir: true,
        })
    }

    fn dir_size(&self, dir: &Path) -> u64 {
        if self.cancelled() {
            return 0;
        }
        self.set_current(dir);
        let Ok(rd) = fs::read_dir(dir) else {
            return 0;
        };
        let mut total = 0u64;
        let mut subdirs: Vec<PathBuf> = Vec::new();
        for entry in rd.flatten() {
            let Ok(md) = entry.metadata() else {
                continue;
            };
            let (skip, cloud) = file_atomic_attrs(&md);
            if skip {
                continue;
            }
            if md.is_dir() {
                subdirs.push(entry.path());
                continue;
            }
            self.files.fetch_add(1, Ordering::Relaxed);
            if !cloud {
                total = total.saturating_add(md.len());
            }
        }
        let parts: Vec<u64> = if subdirs.len() > 1 {
            subdirs.par_iter().map(|s| self.dir_size(s)).collect()
        } else {
            subdirs.iter().map(|s| self.dir_size(s)).collect()
        };
        for p in parts {
            total = total.saturating_add(p);
        }
        total
    }

    fn find_cache_dirs(&self, roots: &[(PathBuf, usize)]) -> Vec<PathBuf> {
        let found: Vec<Vec<PathBuf>> = roots
            .par_iter()
            .map(|(root, depth)| {
                let mut out = Vec::new();
                self.walk_cache_dirs(root, *depth, &mut out);
                out
            })
            .collect();
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for path in found.into_iter().flatten() {
            if seen.insert(norm_key(&path)) {
                out.push(path);
            }
        }
        out
    }

    fn walk_cache_dirs(&self, dir: &Path, depth_left: usize, out: &mut Vec<PathBuf>) {
        if self.cancelled() {
            return;
        }
        let name = dir
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if CACHE_NAMES.contains(&name.as_str()) {
            out.push(dir.to_path_buf());
            return;
        }
        if depth_left == 0 {
            return;
        }
        let Ok(rd) = fs::read_dir(dir) else {
            return;
        };
        for entry in rd.flatten() {
            if self.cancelled() {
                return;
            }
            let Ok(md) = entry.metadata() else {
                continue;
            };
            let (skip, _) = file_atomic_attrs(&md);
            if skip || !md.is_dir() {
                continue;
            }
            self.walk_cache_dirs(&entry.path(), depth_left - 1, out);
        }
    }

    /// Top-level files in user folders: old installers and crash dumps.
    fn user_files(
        &self,
        dirs: &[PathBuf],
        now: u64,
        min_age: u64,
    ) -> (Vec<CleanItem>, Vec<CleanItem>) {
        let parts: Vec<(Vec<CleanItem>, Vec<CleanItem>)> = dirs
            .par_iter()
            .map(|dir| {
                let mut installers = Vec::new();
                let mut dumps = Vec::new();
                self.set_current(dir);
                let Ok(rd) = fs::read_dir(dir) else {
                    return (installers, dumps);
                };
                for entry in rd.flatten() {
                    if self.cancelled() {
                        break;
                    }
                    let Ok(md) = entry.metadata() else {
                        continue;
                    };
                    let (skip, cloud) = file_atomic_attrs(&md);
                    if skip || md.is_dir() || cloud || md.len() == 0 {
                        continue;
                    }
                    self.files.fetch_add(1, Ordering::Relaxed);
                    let p = entry.path();
                    let pstr = p.to_string_lossy().into_owned();
                    if protection_reason(&pstr).is_some() {
                        continue;
                    }
                    let name = entry.file_name().to_string_lossy().into_owned();
                    let ext = ext_of(&name);
                    let ext = ext.trim_start_matches('.');
                    let is_installer = INSTALLER_EXTS.contains(&ext);
                    if is_installer {
                        let mtime = md
                            .modified()
                            .ok()
                            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                            .map(|d| d.as_secs())
                            .unwrap_or(0);
                        if now.saturating_sub(mtime) < min_age {
                            continue;
                        }
                    } else if ext != "dmp" {
                        continue;
                    }
                    let item = CleanItem {
                        name,
                        path: pstr,
                        size: md.len(),
                        dir: false,
                    };
                    if is_installer {
                        installers.push(item);
                    } else {
                        dumps.push(item);
                    }
                }
                (installers, dumps)
            })
            .collect();
        let mut installers = Vec::new();
        let mut dumps = Vec::new();
        for (mut i, mut d) in parts {
            installers.append(&mut i);
            dumps.append(&mut d);
        }
        (installers, dumps)
    }
}

fn push_group(groups: &mut Vec<CleanGroup>, category: &str, mut items: Vec<CleanItem>) {
    if items.is_empty() {
        return;
    }
    items.sort_by(|a, b| b.size.cmp(&a.size));
    items.truncate(MAX_ITEMS);
    let size = items.iter().map(|i| i.size).sum();
    let count = items.len() as u64;
    groups.push(CleanGroup {
        category: category.to_string(),
        size,
        count,
        items,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_tree() -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "filetoss-clean-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(root.join("App").join("Cache").join("sub")).unwrap();
        fs::create_dir_all(root.join("TempDir")).unwrap();
        fs::create_dir_all(root.join("Downloads")).unwrap();
        fs::write(root.join("App").join("Cache").join("sub").join("blob.bin"), vec![1u8; 10_000]).unwrap();
        fs::write(root.join("TempDir").join("a.tmp"), vec![2u8; 4_000]).unwrap();
        fs::write(root.join("Downloads").join("setup.exe"), vec![3u8; 8_000]).unwrap();
        fs::write(root.join("Downloads").join("crash.dmp"), vec![4u8; 6_000]).unwrap();
        fs::write(root.join("Downloads").join("photo.jpg"), vec![5u8; 1_000]).unwrap();
        root
    }

    #[test]
    fn finds_caches_installers_and_dumps() {
        let root = temp_tree();
        let job = CleanupJob::new();
        let cache_roots = vec![(root.join("App"), 3usize)];
        let caches = job.find_cache_dirs(&cache_roots);
        assert_eq!(caches.len(), 1);
        assert_eq!(caches[0].file_name().unwrap(), "Cache");

        let cache_items: Vec<CleanItem> = caches.iter().filter_map(|d| job.dir_item(d)).collect();
        assert_eq!(cache_items[0].size, 10_000);

        let temp_items = job.flat_items(&[root.join("TempDir")]);
        assert_eq!(temp_items.len(), 1);
        assert_eq!(temp_items[0].size, 4_000);

        let downloads = vec![root.join("Downloads")];
        let (installers, dumps) = job.user_files(&downloads, u64::MAX / 2, 0);
        assert_eq!(installers.len(), 1);
        assert_eq!(installers[0].name, "setup.exe");
        assert_eq!(dumps.len(), 1);
        assert_eq!(dumps[0].name, "crash.dmp");
        // An age threshold far in the future excludes the installer.
        let (old_installers, _) = job.user_files(&downloads, 100, 10_000);
        assert!(old_installers.is_empty());

        let mut groups = Vec::new();
        push_group(&mut groups, CAT_CACHE, cache_items);
        push_group(&mut groups, CAT_TEMP, temp_items);
        assert_eq!(groups[0].category, CAT_CACHE);
        assert_eq!(groups[1].size, 4_000);
        let _ = fs::remove_dir_all(root);
    }
}
