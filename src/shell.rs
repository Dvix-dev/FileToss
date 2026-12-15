//! Native desktop integration: recycle bin/trash, drives, dialogs and default apps.

use serde::Serialize;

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

#[cfg(windows)]
mod platform {
    use std::env;
    use std::ffi::{c_void, OsStr};
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::process::CommandExt;
    use std::path::Path;
    use std::process::Command;

    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows::Win32::UI::Shell::{
        SHEmptyRecycleBinW, SHFileOperationW, SHQueryRecycleBinW, SHFILEOPSTRUCTW, SHQUERYRBINFO,
    };

    use super::{BinInfo, DriveInfo, Spot};
    use crate::util::{absolute_clean, home_dir};

    pub const FO_DELETE: u32 = 3;
    pub const FOF_SILENT: u16 = 0x4;
    pub const FOF_NOCONFIRMATION: u16 = 0x10;
    pub const FOF_ALLOWUNDO: u16 = 0x40;
    pub const FOF_NOERRORUI: u16 = 0x400;
    pub const FOF_WANTNUKEWARNING: u16 = 0x4000;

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
        let _ = Command::new("explorer.exe").raw_arg(arg).spawn();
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
            Err(format!(
                "Windows couldn't open it (code {}).",
                result as isize
            ))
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
}

#[cfg(unix)]
mod platform {
    use std::ffi::OsStr;
    use std::fs;
    use std::io;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    #[cfg(target_os = "linux")]
    use std::env;
    #[cfg(target_os = "linux")]
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{BinInfo, DriveInfo, Spot};
    use crate::util::{absolute_clean, home_dir, temp_dir};

    pub fn set_console_title(_title: &str) {}

    #[cfg(target_os = "linux")]
    fn trash_dir() -> PathBuf {
        if let Some(xdg) = env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
            PathBuf::from(xdg).join("Trash")
        } else {
            home_dir().join(".local").join("share").join("Trash")
        }
    }

    #[cfg(target_os = "macos")]
    fn trash_dir() -> PathBuf {
        home_dir().join(".Trash")
    }

    fn copy_recursive(src: &Path, dst: &Path) -> io::Result<()> {
        let meta = fs::symlink_metadata(src)?;
        if meta.is_dir() {
            fs::create_dir_all(dst)?;
            for entry in fs::read_dir(src)? {
                let entry = entry?;
                copy_recursive(&entry.path(), &dst.join(entry.file_name()))?;
            }
        } else if meta.file_type().is_symlink() {
            let target = fs::read_link(src)?;
            std::os::unix::fs::symlink(target, dst)?;
        } else {
            fs::copy(src, dst)?;
        }
        Ok(())
    }

    fn move_item(src: &Path, dst: &Path) -> io::Result<()> {
        match fs::rename(src, dst) {
            Ok(()) => Ok(()),
            Err(e) if e.raw_os_error() == Some(18) => {
                // EXDEV: the trash lives on another filesystem.
                copy_recursive(src, dst)?;
                let meta = fs::symlink_metadata(src)?;
                if meta.is_dir() {
                    fs::remove_dir_all(src)
                } else {
                    fs::remove_file(src)
                }
            }
            Err(e) => Err(e),
        }
    }

    #[cfg(target_os = "macos")]
    fn unique_dest(dir: &Path, name: &str) -> PathBuf {
        let dest = dir.join(name);
        if !dest.exists() {
            return dest;
        }
        for n in 1..100_000u32 {
            let candidate = dir.join(format!("{name} ({n})"));
            if !candidate.exists() {
                return candidate;
            }
        }
        dir.join(format!("{name}.{}", std::process::id()))
    }

    #[cfg(target_os = "linux")]
    fn percent_encode(s: &str) -> String {
        let mut out = String::new();
        for &b in s.as_bytes() {
            let keep =
                b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b'/');
            if keep {
                out.push(b as char);
            } else {
                out.push_str(&format!("%{:02X}", b));
            }
        }
        out
    }

    #[cfg(target_os = "linux")]
    fn deletion_date() -> String {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let days = (secs / 86400) as i64;
        let rem = secs % 86400;
        let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
        // Convert days since the Unix epoch to a civil date (UTC).
        let z = days + 719468;
        let era = if z >= 0 { z } else { z - 146096 } / 146097;
        let doe = (z - era * 146097) as u64;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe as i64 + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let mth = if mp < 10 { mp + 3 } else { mp - 9 };
        let y = if mth <= 2 { y + 1 } else { y };
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
            y, mth, d, h, m, s
        )
    }

    #[cfg(target_os = "linux")]
    pub fn send_to_recycle_bin(path: &Path) -> Result<(), String> {
        let abs = absolute_clean(path);
        if fs::symlink_metadata(&abs).is_err() {
            return Err("Already gone.".to_string());
        }
        let base = trash_dir();
        let files_dir = base.join("files");
        let info_dir = base.join("info");
        fs::create_dir_all(&files_dir)
            .map_err(|e| format!("Couldn't create the Trash folder: {e}"))?;
        fs::create_dir_all(&info_dir)
            .map_err(|e| format!("Couldn't create the Trash folder: {e}"))?;

        let original = abs
            .file_name()
            .and_then(OsStr::to_str)
            .unwrap_or("item")
            .to_string();
        let mut name = original.clone();
        let mut dest = files_dir.join(&name);
        let mut info_path = info_dir.join(format!("{name}.trashinfo"));
        let mut n = 1u32;
        while dest.exists() || info_path.exists() {
            name = format!("{original} ({n})");
            dest = files_dir.join(&name);
            info_path = info_dir.join(format!("{name}.trashinfo"));
            n += 1;
            if n > 100_000 {
                return Err("The Trash folder has too many items with that name.".to_string());
            }
        }

        let info_body = format!(
            "[Trash Info]\nPath={}\nDeletionDate={}\n",
            percent_encode(&abs.to_string_lossy()),
            deletion_date()
        );
        fs::write(&info_path, info_body)
            .map_err(|e| format!("Couldn't write to the Trash folder: {e}"))?;
        if let Err(e) = move_item(&abs, &dest) {
            let _ = fs::remove_file(&info_path);
            return Err(format!("Couldn't move it to the Trash: {e}"));
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    pub fn send_to_recycle_bin(path: &Path) -> Result<(), String> {
        let abs = absolute_clean(path);
        if fs::symlink_metadata(&abs).is_err() {
            return Err("Already gone.".to_string());
        }
        let dir = trash_dir();
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Couldn't open the Trash folder: {e}"))?;
        let original = abs
            .file_name()
            .and_then(OsStr::to_str)
            .unwrap_or("item")
            .to_string();
        let dest = unique_dest(&dir, &original);
        move_item(&abs, &dest).map_err(|e| format!("Couldn't move it to the Trash: {e}"))
    }

    fn entry_size(path: &Path) -> u64 {
        let Ok(meta) = fs::symlink_metadata(path) else {
            return 0;
        };
        if meta.file_type().is_symlink() {
            return 0;
        }
        if meta.is_dir() {
            let mut total = 0u64;
            if let Ok(rd) = fs::read_dir(path) {
                for entry in rd.flatten() {
                    total = total.saturating_add(entry_size(&entry.path()));
                }
            }
            total
        } else {
            meta.len()
        }
    }

    fn dir_stats(path: &Path) -> (u64, u64) {
        let mut size = 0u64;
        let mut items = 0u64;
        let Ok(rd) = fs::read_dir(path) else {
            return (0, 0);
        };
        for entry in rd.flatten() {
            items += 1;
            size = size.saturating_add(entry_size(&entry.path()));
        }
        (size, items)
    }

    #[cfg(target_os = "linux")]
    pub fn recycle_bin_info() -> BinInfo {
        let base = trash_dir();
        let (size, _) = dir_stats(&base.join("files"));
        let items = fs::read_dir(base.join("info"))
            .map(|rd| rd.flatten().count() as u64)
            .unwrap_or(0);
        BinInfo {
            size: size as i64,
            items: items as i64,
        }
    }

    #[cfg(target_os = "macos")]
    pub fn recycle_bin_info() -> BinInfo {
        let (size, items) = dir_stats(&trash_dir());
        BinInfo {
            size: size as i64,
            items: items as i64,
        }
    }

    fn remove_dir_contents(dir: &Path) -> Result<(), String> {
        let rd = match fs::read_dir(dir) {
            Ok(rd) => rd,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(format!("Couldn't open the Trash: {e}")),
        };
        for entry in rd {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            let meta = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
            if meta.is_dir() && !meta.file_type().is_symlink() {
                fs::remove_dir_all(&path).map_err(|e| {
                    format!(
                        "Couldn't empty '{}': {e}",
                        entry.file_name().to_string_lossy()
                    )
                })?;
            } else {
                fs::remove_file(&path).map_err(|e| {
                    format!(
                        "Couldn't empty '{}': {e}",
                        entry.file_name().to_string_lossy()
                    )
                })?;
            }
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    pub fn empty_recycle_bin() -> Result<(), String> {
        let base = trash_dir();
        remove_dir_contents(&base.join("files"))?;
        remove_dir_contents(&base.join("info"))?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    pub fn empty_recycle_bin() -> Result<(), String> {
        remove_dir_contents(&trash_dir())
    }

    pub fn drives() -> Vec<DriveInfo> {
        let output = match Command::new("df").arg("-kP").output() {
            Ok(o) if o.status.success() => o,
            _ => return Vec::new(),
        };
        let text = String::from_utf8_lossy(&output.stdout);
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for line in text.lines().skip(1) {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 6 {
                continue;
            }
            let fs_name = fields[0];
            let mount = fields[5..].join(" ");
            if mount.is_empty() || !mount.starts_with('/') {
                continue;
            }
            if !(fs_name.starts_with("/dev/") || mount == "/") {
                continue;
            }
            let blocks: u64 = fields[1].parse().unwrap_or(0);
            let avail: u64 = fields[3].parse().unwrap_or(0);
            let total = blocks.saturating_mul(1024);
            let free = avail.saturating_mul(1024);
            if total == 0 || !seen.insert(mount.clone()) {
                continue;
            }
            out.push(DriveInfo {
                path: mount,
                total,
                used: total.saturating_sub(free),
                free,
            });
        }
        out.sort_by(|a, b| a.path.cmp(&b.path));
        out
    }

    pub fn quick_spots() -> Vec<Spot> {
        let home = home_dir();
        let rels = [
            "Downloads",
            "Desktop",
            "Videos",
            "Movies",
            "Documents",
            "Pictures",
            "Music",
        ];
        let mut out = Vec::new();
        for rel in rels {
            let path = home.join(rel);
            if path.is_dir() {
                out.push(Spot {
                    label: rel.to_string(),
                    path: path.to_string_lossy().into_owned(),
                });
            }
        }
        let cache = home.join(".cache");
        if cache.is_dir() {
            out.push(Spot {
                label: "Cache".to_string(),
                path: cache.to_string_lossy().into_owned(),
            });
        }
        if home.is_dir() {
            out.push(Spot {
                label: "Home".to_string(),
                path: home.to_string_lossy().into_owned(),
            });
        }
        let temp = temp_dir();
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
        #[cfg(target_os = "macos")]
        {
            let _ = Command::new("open").arg("-R").arg(&abs).spawn();
        }
        #[cfg(target_os = "linux")]
        {
            let dir = abs.parent().map(Path::to_path_buf).unwrap_or(abs);
            let _ = Command::new("xdg-open").arg(dir).spawn();
        }
    }

    pub fn reveal_target(target: &str) {
        let path = Path::new(target);
        let dir = if path.is_dir() {
            path.parent().map(Path::to_path_buf).unwrap_or_else(|| path.to_path_buf())
        } else {
            path.parent().map(Path::to_path_buf).unwrap_or_else(|| path.to_path_buf())
        };
        let _ = Command::new(if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        })
        .arg(dir)
        .spawn();
    }

    fn open_with_default(target: &str) -> Result<(), String> {
        let program = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        Command::new(program)
            .arg(target)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Couldn't open it with the system handler: {e}"))
    }

    pub fn open_local(path: &Path) -> Result<(), String> {
        let abs = absolute_clean(path);
        open_with_default(&abs.to_string_lossy())
    }

    pub fn open_url(url: &str) -> Result<(), String> {
        open_with_default(url)
    }
}

pub use platform::*;
