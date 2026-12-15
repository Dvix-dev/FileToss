//! Daily free-delete allowance and license persistence.
//!
//! State lives in `%LOCALAPPDATA%\FileToss\state.json` (or `FILETOSS_STATE`).

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::license::verify_key;
use crate::model::FREE_BYTES;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PersistedState {
    #[serde(default)]
    pub freed: u64,
    #[serde(default)]
    pub day: String,
    #[serde(default)]
    pub license: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenseInfo {
    pub licensed: bool,
    pub email: String,
    pub freed: u64,
    pub allowance: u64,
}

struct Inner {
    state: PersistedState,
    licensed: bool,
    email: String,
}

pub struct StateStore {
    path: PathBuf,
    inner: Mutex<Inner>,
}

#[repr(C)]
#[derive(Default)]
struct SystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(out: *mut SystemTime);
}

/// Local calendar day in `YYYY-MM-DD`. Using the Win32 call avoids the chrono crate.
fn today() -> String {
    let mut st = SystemTime::default();
    unsafe { GetLocalTime(&mut st) };
    format!("{:04}-{:02}-{:02}", st.year, st.month, st.day)
}

fn load_state(path: &PathBuf) -> PersistedState {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice::<PersistedState>(&bytes).unwrap_or_default(),
        Err(_) => PersistedState::default(),
    }
}

fn license_fields(key: &str) -> (bool, String) {
    match verify_key(key) {
        Some(payload) => {
            let email = payload
                .get("email")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            (true, email)
        }
        None => (false, String::new()),
    }
}

impl StateStore {
    pub fn new(path: PathBuf) -> Self {
        let state = load_state(&path);
        let (licensed, email) = if state.license.is_empty() {
            (false, String::new())
        } else {
            license_fields(&state.license)
        };
        Self {
            path,
            inner: Mutex::new(Inner {
                state,
                licensed,
                email,
            }),
        }
    }

    fn refresh_day(inner: &mut Inner) {
        let day = today();
        if inner.state.day != day {
            inner.state.day = day;
            inner.state.freed = 0;
        }
    }

    fn info_locked(inner: &mut Inner) -> LicenseInfo {
        if inner.state.day != today() {
            inner.state.day = today();
            inner.state.freed = 0;
        }
        LicenseInfo {
            licensed: inner.licensed,
            email: inner.email.clone(),
            freed: inner.state.freed,
            allowance: FREE_BYTES,
        }
    }

    pub fn info(&self) -> LicenseInfo {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        Self::info_locked(&mut inner)
    }

    pub fn allowed_to_delete(&self, size: u64) -> bool {
        let info = self.info();
        info.licensed || info.freed.saturating_add(size) <= FREE_BYTES
    }

    fn save_locked(&self, inner: &Inner) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
        }
        let tmp = {
            let mut p = self.path.clone().into_os_string();
            p.push(".tmp");
            PathBuf::from(p)
        };
        let bytes = serde_json::to_vec(&inner.state).map_err(|e| e.to_string())?;
        {
            let mut file = fs::File::create(&tmp).map_err(|e| e.to_string())?;
            file.write_all(&bytes).map_err(|e| e.to_string())?;
            let _ = file.sync_all();
        }
        // Another process (antivirus/indexer) can briefly hold the target.
        for attempt in 0..3 {
            match fs::rename(&tmp, &self.path) {
                Ok(()) => return Ok(()),
                Err(e) if attempt < 2 => {
                    let _ = e;
                    std::thread::sleep(std::time::Duration::from_millis(40));
                }
                Err(e) => return Err(e.to_string()),
            }
        }
        unreachable!()
    }

    pub fn count_freed(&self, size: u64) -> Result<LicenseInfo, String> {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        Self::refresh_day(&mut inner);
        inner.state.freed = inner.state.freed.saturating_add(size);
        self.save_locked(&inner)?;
        Ok(Self::info_locked(&mut inner))
    }

    /// Set or clear the license key. Returns `Err` if a non-empty key is invalid.
    pub fn set_license(&self, key: &str) -> Result<LicenseInfo, String> {
        let key = key.trim();
        let (licensed, email) = if key.is_empty() {
            (false, String::new())
        } else if verify_key(key).is_none() {
            return Err(
                "That key isn't valid. Paste the whole line, starting with FILETOSS-."
                    .to_string(),
            );
        } else {
            license_fields(key)
        };
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        Self::refresh_day(&mut inner);
        inner.state.license = key.to_string();
        inner.licensed = licensed;
        inner.email = email;
        self.save_locked(&inner)
            .map_err(|e| format!("Couldn't save your key: {e}"))?;
        Ok(Self::info_locked(&mut inner))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowance_counts_only_today() {
        let dir = std::env::temp_dir().join(format!("filetoss-state-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("state.json");
        let _ = fs::remove_file(&path);
        let store = StateStore::new(path.clone());
        assert!(store.allowed_to_delete(FREE_BYTES));
        assert!(!store.allowed_to_delete(FREE_BYTES + 1));
        store.count_freed(500).unwrap();
        assert_eq!(store.info().freed, 500);
        assert!(store.allowed_to_delete(FREE_BYTES - 500));
        assert!(!store.allowed_to_delete(FREE_BYTES - 499));
        // Corrupt state is ignored, not fatal.
        fs::write(&path, b"not json").unwrap();
        let store2 = StateStore::new(path.clone());
        assert_eq!(store2.info().freed, 0);
        let _ = fs::remove_dir_all(&dir);
    }
}
