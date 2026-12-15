//! Android/MTP support is only available on Windows.
//!
//! This non-Windows module keeps the same API as `phone.rs` so the rest of the
//! server compiles and runs on Linux and macOS without phone support.

use std::io;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use serde_json::{json, Value};
use tokio::sync::mpsc;

use crate::model::{Progress, ScanJob, ScanResult};

const PHONE_UNSUPPORTED: &str =
    "Android phones over USB are only supported on Windows.";

#[derive(Debug, Clone, Serialize)]
pub struct PhoneInfo;

#[derive(Default)]
pub struct PhoneCache;

pub fn list_phones(_cache: &Mutex<PhoneCache>, _max_age: Duration) -> Vec<PhoneInfo> {
    Vec::new()
}

pub struct PhoneScanJob {
    root: String,
}

impl PhoneScanJob {
    pub fn new(root: &str) -> Self {
        Self {
            root: root.to_string(),
        }
    }

    pub fn run(&self) {}
}

impl ScanJob for PhoneScanJob {
    fn progress(&self) -> Progress {
        Progress {
            root: self.root.clone(),
            done: true,
            error: Some(PHONE_UNSUPPORTED.to_string()),
            files: 0,
            bytes: 0,
            current: String::new(),
            elapsed: 0.0,
        }
    }

    fn result(&self) -> Option<ScanResult> {
        None
    }

    fn cancel(&self) {}

    fn is_done(&self) -> bool {
        true
    }
}

pub fn peek(_vpath: &str) -> Value {
    json!({ "kind": "error", "error": PHONE_UNSUPPORTED })
}

#[derive(Debug, Clone, Copy)]
pub struct PhoneStat {
    pub is_dir: bool,
    pub size: u64,
}

pub fn stat(_vpath: &str) -> Result<PhoneStat, String> {
    Err(PHONE_UNSUPPORTED.to_string())
}

pub fn stream_range(
    _vpath: &str,
    _start: u64,
    _length: u64,
    tx: mpsc::Sender<Result<axum::body::Bytes, io::Error>>,
) {
    let _ = tx.try_send(Err(io::Error::other(PHONE_UNSUPPORTED)));
}

pub fn copy_local(_vpath: &str) -> Result<PathBuf, String> {
    Err(PHONE_UNSUPPORTED.to_string())
}

pub fn delete(_vpath: &str) -> Result<(), String> {
    Err(PHONE_UNSUPPORTED.to_string())
}

pub fn reveal_target(_vpath: &str) -> Result<String, String> {
    Err(PHONE_UNSUPPORTED.to_string())
}

pub fn protection_reason(vpath: &str) -> Option<String> {
    crate::safety::phone_protection_reason(vpath)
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
