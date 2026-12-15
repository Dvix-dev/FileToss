use std::env;
use std::path::{Component, Path, PathBuf};

pub fn home_dir() -> PathBuf {
    #[cfg(windows)]
    {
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
    #[cfg(not(windows))]
    {
        if let Some(v) = env::var_os("HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(v);
        }
        PathBuf::from("/")
    }
}

pub fn temp_dir() -> PathBuf {
    #[cfg(windows)]
    {
        env::var_os("TEMP")
            .or_else(|| env::var_os("TMP"))
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("C:\\Windows\\Temp"))
    }
    #[cfg(not(windows))]
    {
        env::var_os("TMPDIR")
            .or_else(|| env::var_os("TEMP"))
            .or_else(|| env::var_os("TMP"))
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/tmp"))
    }
}

/// Make a path absolute and resolve `.`/`..` without touching the filesystem.
pub fn absolute_clean(path: &Path) -> PathBuf {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .unwrap_or_else(|_| {
                if cfg!(windows) {
                    PathBuf::from("C:\\")
                } else {
                    PathBuf::from("/")
                }
            })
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

/// Normalized key used for safety checks and path comparisons.
pub fn norm_key(path: &Path) -> String {
    let abs = absolute_clean(path);
    let mut key = abs.to_string_lossy().into_owned();
    #[cfg(windows)]
    {
        key = key.replace('/', "\\");
        while key.len() > 3 && key.ends_with('\\') {
            key.pop();
        }
        if key.len() == 2 && key.as_bytes().get(1) == Some(&b':') {
            key.push('\\');
        }
        key.make_ascii_lowercase();
    }
    #[cfg(not(windows))]
    {
        while key.len() > 1 && key.ends_with('/') {
            key.pop();
        }
        if cfg!(target_os = "macos") {
            key = key.to_lowercase();
        }
    }
    key
}

pub fn is_under_key(child: &str, parent: &str) -> bool {
    if parent.is_empty() {
        return false;
    }
    let sep = if cfg!(windows) { '\\' } else { '/' };
    child == parent
        || (child.len() > parent.len()
            && child.starts_with(parent)
            && child.as_bytes().get(parent.len()) == Some(&(sep as u8)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(windows)]
    fn cleans_parent_segments() {
        let p = absolute_clean(Path::new("C:\\Users\\me\\Downloads\\..\\..\\..\\Windows\\System32"));
        assert_eq!(norm_key(&p), "c:\\windows\\system32");
    }

    #[test]
    #[cfg(not(windows))]
    fn cleans_parent_segments() {
        let p = absolute_clean(Path::new("/home/me/Downloads/../../../etc"));
        assert_eq!(norm_key(&p), "/etc");
    }

    #[test]
    fn under_check_respects_separator() {
        #[cfg(windows)]
        {
            assert!(is_under_key("c:\\windows\\system32", "c:\\windows"));
            assert!(!is_under_key("c:\\windowsold", "c:\\windows"));
            assert!(is_under_key("c:\\windows", "c:\\windows"));
        }
        #[cfg(not(windows))]
        {
            assert!(is_under_key("/etc/systemd", "/etc"));
            assert!(!is_under_key("/etcetera", "/etc"));
            assert!(is_under_key("/etc", "/etc"));
        }
    }
}
