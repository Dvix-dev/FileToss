//! Protected-path rules shared by the scanner and delete endpoints.

#[cfg(windows)]
use std::env;
use std::path::Path;

use crate::util::{absolute_clean, home_dir, is_under_key, norm_key};

#[cfg(windows)]
fn env_path(name: &str) -> Option<String> {
    env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn join_key(base: &str, rel: &str) -> String {
    #[cfg(windows)]
    let joined = format!(
        "{}\\{}",
        base.trim_end_matches(['\\', '/']),
        rel.trim_start_matches(['\\', '/'])
    );
    #[cfg(not(windows))]
    let joined = format!(
        "{}/{}",
        base.trim_end_matches('/'),
        rel.trim_start_matches('/')
    );
    norm_key(Path::new(&joined))
}

#[cfg(windows)]
fn system_drive() -> String {
    env_path("SystemDrive").unwrap_or_else(|| "C:".to_string())
}

#[cfg(windows)]
pub fn protection_reason(path: &str) -> Option<String> {
    let key = norm_key(Path::new(path));
    let abs = absolute_clean(Path::new(path));

    // Drive roots (C:\, mapped/UNC roots, ...). `C:\` keeps length 3.
    if key.len() <= 3 || abs.parent().is_none() {
        return Some("Drive roots can't be binned.".to_string());
    }

    let home = norm_key(&home_dir());
    let sys = system_drive();
    let sys_root = format!("{}\\", sys.trim_end_matches('\\'));

    let user_folders = [
        "AppData",
        "AppData\\Local",
        "AppData\\Roaming",
        "AppData\\LocalLow",
        "Desktop",
        "Documents",
        "Downloads",
        "Pictures",
        "Videos",
        "Music",
        "OneDrive",
    ];

    let mut exact: Vec<String> = vec![join_key(&sys_root, "Users"), home.clone()];
    for rel in user_folders {
        exact.push(join_key(&home, rel));
    }
    if exact.iter().any(|p| p == &key) {
        return Some(
            "This is a core user folder - open it and bin things inside instead.".to_string(),
        );
    }

    let mut trees: Vec<String> = Vec::new();
    if let Some(p) = env_path("WINDIR") {
        trees.push(norm_key(Path::new(&p)));
    } else {
        trees.push(join_key(&sys_root, "Windows"));
    }
    if let Some(p) = env_path("ProgramFiles") {
        trees.push(norm_key(Path::new(&p)));
    } else {
        trees.push(join_key(&sys_root, "Program Files"));
    }
    if let Some(p) = env_path("ProgramFiles(x86)") {
        trees.push(norm_key(Path::new(&p)));
    } else {
        trees.push(join_key(&sys_root, "Program Files (x86)"));
    }
    if let Some(p) = env_path("ProgramData") {
        trees.push(norm_key(Path::new(&p)));
    } else {
        trees.push(join_key(&sys_root, "ProgramData"));
    }
    for rel in ["$Recycle.Bin", "System Volume Information", "Recovery", "Boot"] {
        trees.push(join_key(&sys_root, rel));
    }

    if trees.iter().any(|t| is_under_key(&key, t)) {
        return Some(
            "System / installed-program files. Uninstall apps via Windows Settings instead."
                .to_string(),
        );
    }

    let name = key.rsplit('\\').next().unwrap_or("");
    if matches!(
        name,
        "pagefile.sys" | "hiberfil.sys" | "swapfile.sys" | "dumpstack.log.tmp" | "ntuser.dat"
    ) || name.starts_with("ntuser.dat")
    {
        return Some("Windows system file.".to_string());
    }

    None
}

#[cfg(not(windows))]
pub fn protection_reason(path: &str) -> Option<String> {
    let key = norm_key(Path::new(path));
    let abs = absolute_clean(Path::new(path));

    if key == "/" || abs.parent().is_none() {
        return Some("Drive roots can't be binned.".to_string());
    }

    let home = norm_key(&home_dir());
    let user_folders = [
        "Desktop",
        "Documents",
        "Downloads",
        "Pictures",
        "Videos",
        "Movies",
        "Music",
        "Public",
        "Templates",
    ];

    let mut exact: Vec<String> = vec![
        home.clone(),
        "/home".to_string(),
        "/Users".to_string(),
        "/tmp".to_string(),
        "/mnt".to_string(),
        "/media".to_string(),
        "/Volumes".to_string(),
    ];
    for rel in user_folders {
        exact.push(join_key(&home, rel));
    }
    if exact.iter().any(|p| p == &key) {
        return Some(
            "This is a core user folder - open it and bin things inside instead.".to_string(),
        );
    }

    let mut trees = vec![
        "/bin",
        "/boot",
        "/dev",
        "/etc",
        "/lib",
        "/lib32",
        "/lib64",
        "/proc",
        "/root",
        "/run",
        "/sbin",
        "/sys",
        "/usr",
        "/System",
        "/Library",
        "/Applications",
        "/cores",
        "/opt",
    ];
    #[cfg(target_os = "linux")]
    trees.push("/var");
    #[cfg(target_os = "macos")]
    trees.extend([
        "/private/etc",
        "/private/var/db",
        "/private/var/root",
        "/var/db",
        "/var/root",
    ]);
    if trees.iter().any(|t| is_under_key(&key, t))
        || is_under_key(&key, &join_key(&home, "Library"))
    {
        return Some(
            "System / installed-program files. Uninstall apps with your system's software manager instead."
                .to_string(),
        );
    }

    None
}

#[cfg(windows)]
pub fn caution(path: &str) -> Option<String> {
    let key = norm_key(Path::new(path));
    let appdata = join_key(&norm_key(&home_dir()), "AppData");
    if key.len() > appdata.len()
        && key.starts_with(&appdata)
        && key.as_bytes().get(appdata.len()) == Some(&b'\\')
    {
        return Some(
            "AppData: apps store settings here. Temp/cache folders are usually safe; others may break an app."
                .to_string(),
        );
    }
    None
}

#[cfg(not(windows))]
pub fn caution(path: &str) -> Option<String> {
    let key = norm_key(Path::new(path));
    let home = norm_key(&home_dir());
    if is_under_key(&key, &join_key(&home, ".cache")) {
        return Some(
            "Cache: apps can rebuild these files, but deleting them may slow apps down until they do."
                .to_string(),
        );
    }
    if is_under_key(&key, &join_key(&home, ".config")) {
        return Some(
            "App settings: apps store preferences here. Deleting can reset an app.".to_string(),
        );
    }
    None
}

pub fn apply_annotations(rec: &mut crate::model::FileRec) {
    rec.protected = protection_reason(&rec.path);
    rec.caution = caution(&rec.path);
}

// ---------------------------------------------------------------- phone paths

pub fn is_phone_path(path: &str) -> bool {
    path.len() >= 4 && path[..4].eq_ignore_ascii_case("mtp:")
}

pub fn phone_parts(path: &str) -> Vec<&str> {
    let rest = path.get(4..).unwrap_or("");
    rest.split('\\').filter(|p| !p.is_empty()).collect()
}

pub fn phone_protection_reason(path: &str) -> Option<String> {
    let parts = phone_parts(path);
    if parts.len() <= 2 {
        return Some(
            "That's the whole phone or a whole storage - open it and delete things inside."
                .to_string(),
        );
    }
    if parts.len() == 3 && parts[2].eq_ignore_ascii_case("android") {
        return Some(
            "The Android system folder holds every app's data. Open it to look, but it can't be deleted whole."
                .to_string(),
        );
    }
    None
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn phone_caution(path: &str) -> Option<String> {
    let parts = phone_parts(path);
    if parts.len() >= 3 && parts[2].eq_ignore_ascii_case("android") {
        return Some(
            "App data: deleting can reset or break that app (game downloads in 'obb' will re-download)."
                .to_string(),
        );
    }
    None
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn apply_phone_annotations(rec: &mut crate::model::FileRec) {
    rec.protected = phone_protection_reason(&rec.path);
    rec.caution = phone_caution(&rec.path);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_drive_roots_and_system_trees() {
        #[cfg(windows)]
        {
            assert!(protection_reason("C:\\").is_some());
            assert!(protection_reason("C:\\Windows\\System32").is_some());
            if let Some(windows) = env_path("WINDIR") {
                assert!(protection_reason(&format!("{}\\System32", windows)).is_some());
            }
        }
        #[cfg(not(windows))]
        {
            assert!(protection_reason("/").is_some());
            assert!(protection_reason("/etc/passwd").is_some());
            assert!(protection_reason("/usr/bin/tool").is_some());
            assert!(protection_reason("/tmp").is_some());
            let home = home_dir();
            assert!(protection_reason(&home.to_string_lossy()).is_some());
            assert!(protection_reason(&home.join("Downloads").to_string_lossy()).is_some());
        }
    }

    #[test]
    fn phone_rules_protect_system() {
        assert!(phone_protection_reason("mtp:Pixel\\Internal storage").is_some());
        assert!(phone_protection_reason("mtp:Pixel\\Internal storage\\Android").is_some());
        assert!(phone_protection_reason("mtp:Pixel\\Internal storage\\DCIM").is_none());
        assert!(phone_caution("mtp:Pixel\\Internal storage\\Android\\data").is_some());
        assert!(phone_caution("mtp:Pixel\\Internal storage\\DCIM").is_none());
    }
}
