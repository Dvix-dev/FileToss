use std::env;
use std::path::{Component, Path, PathBuf};

pub fn home_dir() -> PathBuf {
    if let Some(v) = env::var_os("USERPROFILE").filter(|v| !v.is_empty()) {
        return PathBuf::from(v);
    }
    if let Some(v) = env::var_os("HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(v);
    }
    let drive = env::var("HOMEDRIVE").unwrap_or_default();
    let path = env::var("HOMEPATH").unwrap_or_default();
    if !drive.is_empty() || !path.is_empty() {
        return PathBuf::from(format!("{drive}{path}"));
    }
    PathBuf::from("C:\\Users")
}

pub fn local_app_data() -> PathBuf {
    env::var_os("LOCALAPPDATA")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join("AppData").join("Local"))
}

pub fn state_file() -> PathBuf {
    if let Some(v) = env::var_os("FILETOSS_STATE").filter(|v| !v.is_empty()) {
        return PathBuf::from(v);
    }
    local_app_data().join("FileToss").join("state.json")
}

pub fn temp_dir() -> PathBuf {
    env::var_os("TEMP")
        .or_else(|| env::var_os("TMP"))
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("C:\\Windows\\Temp"))
}

/// Make a path absolute and resolve `.`/`..` without touching the filesystem.
pub fn absolute_clean(path: &Path) -> PathBuf {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("C:\\"))
            .join(path)
    };

    let mut out = PathBuf::new();
    for comp in joined.components() {
        match comp {
            Component::Prefix(p) => out.push(p.as_os_str()),
            Component::RootDir => out.push(comp.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                // Never pop above the root/prefix.
                if out.parent().is_some() {
                    out.pop();
                }
            }
            Component::Normal(s) => out.push(s),
        }
    }
    if out.as_os_str().is_empty() {
        joined
    } else {
        out
    }
}

/// Case-folded, separator-normalized key used for safety checks.
pub fn norm_key(path: &Path) -> String {
    let abs = absolute_clean(path);
    let mut key = abs.to_string_lossy().replace('/', "\\");
    while key.len() > 3 && key.ends_with('\\') {
        key.pop();
    }
    if key.len() == 2 && key.as_bytes().get(1) == Some(&b':') {
        key.push('\\');
    }
    key.to_lowercase()
}

pub fn is_under_key(child: &str, parent: &str) -> bool {
    if parent.is_empty() {
        return false;
    }
    child == parent
        || (child.len() > parent.len()
            && child.starts_with(parent)
            && child.as_bytes().get(parent.len()) == Some(&b'\\'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_parent_segments() {
        let p = absolute_clean(Path::new("C:\\Users\\me\\Downloads\\..\\..\\..\\Windows\\System32"));
        assert_eq!(norm_key(&p), "c:\\windows\\system32");
    }

    #[test]
    fn under_check_respects_separator() {
        assert!(is_under_key("c:\\windows\\system32", "c:\\windows"));
        assert!(!is_under_key("c:\\windowsold", "c:\\windows"));
        assert!(is_under_key("c:\\windows", "c:\\windows"));
    }
}
