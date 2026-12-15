use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

use serde::Serialize;

pub const FREE_BYTES: u64 = 1024 * 1024 * 1024;
pub const TOP_FILES: usize = 500;

fn ext_of(name: &str) -> String {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_lowercase()))
        .unwrap_or_default()
}

/// A single item shown in the ledger or the card deck.
///
/// Serialized with the camelCase field names that the bundled UI expects.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileRec {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logical: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<u64>,
    pub mtime: f64,
    pub ext: String,
    pub cloud: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_bytes: Option<u64>,
    pub protected: Option<String>,
    pub caution: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending: Option<bool>,
}

impl FileRec {
    pub fn file(
        name: String,
        path: String,
        size: u64,
        logical: u64,
        mtime: f64,
        cloud: bool,
        with_logical: bool,
    ) -> Self {
        Self {
            ext: ext_of(&name),
            name,
            path,
            is_dir: false,
            size,
            logical: with_logical.then_some(logical),
            files: None,
            mtime,
            cloud,
            cloud_bytes: None,
            protected: None,
            caution: None,
            pending: None,
        }
    }

    pub fn dir(
        name: String,
        path: String,
        size: u64,
        logical: u64,
        files: u64,
        mtime: f64,
        cloud: bool,
        cloud_bytes: u64,
        pending: Option<bool>,
    ) -> Self {
        Self {
            name,
            path,
            is_dir: true,
            size,
            logical: Some(logical),
            files: Some(files),
            mtime,
            ext: String::new(),
            cloud,
            cloud_bytes: Some(cloud_bytes),
            protected: None,
            caution: None,
            pending,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub root: String,
    pub total: u64,
    pub cloud: u64,
    pub errors: u64,
    pub children: Vec<FileRec>,
    pub top_files: Vec<FileRec>,
    pub elapsed: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partial: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub root: String,
    pub done: bool,
    pub error: Option<String>,
    pub files: u64,
    pub bytes: u64,
    pub current: String,
    pub elapsed: f64,
}

pub trait ScanJob: Send + Sync {
    fn progress(&self) -> Progress;
    fn result(&self) -> Option<ScanResult>;
    fn cancel(&self);
    fn is_done(&self) -> bool;
    fn forget(&self, _path: &str) {}
}

#[derive(Clone)]
struct TopItem {
    seq: u64,
    rec: FileRec,
}

impl PartialEq for TopItem {
    fn eq(&self, other: &Self) -> bool {
        self.rec.size == other.rec.size && self.seq == other.seq
    }
}
impl Eq for TopItem {}
impl PartialOrd for TopItem {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for TopItem {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.rec
            .size
            .cmp(&other.rec.size)
            .then_with(|| self.seq.cmp(&other.seq))
    }
}

/// Bounded, thread-safe "biggest files" collector.
///
/// The first 500 files fill the heap. After that an atomic threshold filters
/// almost every file before it ever takes the lock, so scanning millions of
/// small files adds no lock contention.
pub struct TopFiles {
    heap: Mutex<BinaryHeap<Reverse<TopItem>>>,
    count: AtomicUsize,
    min_size: AtomicU64,
    seq: AtomicU64,
}

impl Default for TopFiles {
    fn default() -> Self {
        Self::new()
    }
}

impl TopFiles {
    pub fn new() -> Self {
        Self {
            heap: Mutex::new(BinaryHeap::new()),
            count: AtomicUsize::new(0),
            min_size: AtomicU64::new(0),
            seq: AtomicU64::new(0),
        }
    }

    /// Cheap lock-free filter: only build a `FileRec` (with its path strings)
    /// when the file can still enter the top 500. False positives are fine;
    /// `push` checks again under the lock.
    pub fn consider(&self, size: u64) -> bool {
        self.count.load(Ordering::Relaxed) < TOP_FILES
            || size > self.min_size.load(Ordering::Relaxed)
    }

    pub fn push(&self, rec: FileRec) {
        let size = rec.size;
        if !self.consider(size) {
            return;
        }
        let mut heap = self.heap.lock().unwrap_or_else(|e| e.into_inner());
        if heap.len() < TOP_FILES {
            let seq = self.seq.fetch_add(1, Ordering::Relaxed);
            heap.push(Reverse(TopItem { seq, rec }));
            self.count.store(heap.len(), Ordering::Relaxed);
            if heap.len() == TOP_FILES {
                if let Some(Reverse(item)) = heap.peek() {
                    self.min_size.store(item.rec.size, Ordering::Relaxed);
                }
            }
        } else if let Some(Reverse(min)) = heap.peek() {
            if size > min.rec.size {
                let seq = self.seq.fetch_add(1, Ordering::Relaxed);
                heap.pop();
                heap.push(Reverse(TopItem { seq, rec }));
                if let Some(Reverse(item)) = heap.peek() {
                    self.min_size.store(item.rec.size, Ordering::Relaxed);
                }
            }
        }
    }

    pub fn sorted(&self) -> Vec<FileRec> {
        let heap = self.heap.lock().unwrap_or_else(|e| e.into_inner());
        let mut items: Vec<TopItem> = heap.iter().map(|r| r.0.clone()).collect();
        items.sort_by(|a, b| {
            b.rec
                .size
                .cmp(&a.rec.size)
                .then_with(|| a.seq.cmp(&b.seq))
        });
        items.into_iter().map(|i| i.rec).collect()
    }
}
