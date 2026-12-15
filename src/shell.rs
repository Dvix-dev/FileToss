//! Native Windows integration: recycle bin, drives, dialogs and default apps.

use std::env;
use std::ffi::{c_void, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

use serde::Serialize;
use windows::core::PCWSTR;
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::UI::Shell::{
    SHEmptyRecycleBinW, SHFileOperationW, SHQueryRecycleBinW, SHFILEOPSTRUCTW, SHQUERYRBINFO,
};

use crate::util::{absolute_clean, home_dir};

pub const FO_DELETE: u32 = 3;
pub const FOF_SILENT: u16 = 0x4;
pub const FOF_NOCONFIRMATION: u16 = 0x10;
pub const FOF_ALLOWUNDO: u16 = 0x40;
pub const FOF_NOERRORUI: u16 = 0x400;
pub const FOF_WANTNUKEWARNING: u16 = 0x4000;

#[derive(Debug, Clone, Serialize)]
pub struct DriveInfo {
    pub path: String,
    pub total: u64,
    pub used: u64,
    pub free: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Spot {
    pub label: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct BinInfo {
    pub size: i64,
    pub items: i64,
}

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

pub fn set_console_title(title: &str) {
    let w = wide(title);
    let _ = unsafe { windows::Win32::System::Console::SetConsoleTitleW(PCWSTR(w.as_ptr())) };
}

/// Send a local file or folder to the Windows Recycle Bin.
pub fn send_to_recycle_bin(path: &Path) -> Result<(), String> {
    let abs = absolute_clean(path);
    let abs_str = abs.to_string_lossy();
    let mut from: Vec<u16> = OsStr::new(abs_str.as_ref()).encode_wide().collect();
    from.push(0);
    from.push(0); // SHFILEOPSTRUCT pFrom requires a double NUL terminator.

    let mut op = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(from.as_ptr()),
        fFlags: FOF_ALLOWUNDO
            | FOF_NOCONFIRMATION
            | FOF_SILENT
            | FOF_NOERRORUI
            | FOF_WANTNUKEWARNING,
        ..Default::default()
    };
    let code = unsafe { SHFileOperationW(&mut op) };
    if code != 0 {
        return Err(format!(
            "Windows refused (code {:#x}). The file may be open in another program.",
            code as u32
        ));
    }
    if op.fAnyOperationsAborted.as_bool() || std::fs::symlink_metadata(&abs).is_ok() {
        return Err("Cancelled - item was not removed.".to_string());
    }
    Ok(())
}

pub fn recycle_bin_info() -> BinInfo {
    let mut info = SHQUERYRBINFO {
        cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
        ..Default::default()
    };
    match unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut info) } {
        Ok(()) => BinInfo {
            size: info.i64Size,
            items: info.i64NumItems,
        },
        Err(_) => BinInfo::default(),
    }
}

pub fn empty_recycle_bin() -> Result<(), String> {
    // Flags 0: Windows shows its own confirmation dialog and warnings.
    unsafe { SHEmptyRecycleBinW(None, PCWSTR::null(), 0) }.map_err(|e| e.message())
}

pub fn drives() -> Vec<DriveInfo> {
    let mut out = Vec::new();
    for letter in b'A'..=b'Z' {
        let root = format!("{}:\\", letter as char);
        // Avoid probing drives with no media (empty optical/card readers).
        if !Path::new(&root).exists() {
            continue;
        }
        let w = wide(&root);
        let mut available = 0u64;
        let mut total = 0u64;
        let mut free = 0u64;
        let ok = unsafe {
            GetDiskFreeSpaceExW(
                PCWSTR(w.as_ptr()),
                Some(&mut available),
                Some(&mut total),
                Some(&mut free),
            )
        }
        .is_ok();
        if ok && total > 0 {
            out.push(DriveInfo {
                path: root,
                total,
                used: total.saturating_sub(free),
                free,
            });
        }
    }
    out
}

pub fn quick_spots() -> Vec<Spot> {
    let home = home_dir();
    let rels = [
        ("Downloads", "Downloads"),
        ("Desktop", "Desktop"),
        ("Videos", "Videos"),
        ("Documents", "Documents"),
        ("Pictures", "Pictures"),
        ("Music", "Music"),
        ("AppData Local", "AppData\\Local"),
        ("Home", ""),
    ];
    let mut out = Vec::new();
    for (label, rel) in rels {
        let path = if rel.is_empty() {
            home.clone()
        } else {
            home.join(rel)
        };
        if path.is_dir() {
            out.push(Spot {
                label: label.to_string(),
                path: path.to_string_lossy().into_owned(),
            });
        }
    }
    let temp = env::var_os("TEMP")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| home.join("AppData").join("Local").join("Temp"));
    if temp.is_dir() {
        out.push(Spot {
            label: "Temp".to_string(),
            path: temp.to_string_lossy().into_owned(),
        });
    }
    out
}

pub fn home_string() -> String {
    home_dir().to_string_lossy().into_owned()
}

pub fn reveal_local(path: &Path) {
    let abs = absolute_clean(path);
    if !abs.exists() {
        return;
    }
    let arg = format!("/select,\"{}\"", abs.to_string_lossy());
    let _ = Command::new("explorer.exe")
        .raw_arg(arg)
        .spawn();
}

pub fn reveal_target(target: &str) {
    let _ = Command::new("explorer.exe").raw_arg(target).spawn();
}

const SW_SHOWNORMAL: i32 = 1;

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: *mut c_void,
        operation: *const u16,
        file: *const u16,
        parameters: *const u16,
        directory: *const u16,
        show_cmd: i32,
    ) -> *mut c_void;
}

/// Open a local file or URL with its default Windows handler through
/// `ShellExecuteW`.
fn shell_open(target: &str) -> Result<(), String> {
    let op = wide("open");
    let file = wide(target);
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if (result as isize) <= 32 {
        Err(format!("Windows couldn't open it (code {}).", result as isize))
    } else {
        Ok(())
    }
}

pub fn open_local(path: &Path) -> Result<(), String> {
    shell_open(&path.to_string_lossy())
}

pub fn open_url(url: &str) -> Result<(), String> {
    shell_open(url)
}
