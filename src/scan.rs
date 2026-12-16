//! Parallel local-disk scanner.
//!
//! Design notes:
//! - Every directory level is walked in parallel through Rayon.
//! - Progress counters are lock-free atomics.
//! - The "biggest files" heap filters candidates with an atomic threshold
//!   before taking its lock, so tiny files never contend.
//! - Symlinks, junctions and other non-cloud reparse points are skipped.

use std::fs::{self, DirEntry, Metadata};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Instant, UNIX_EPOCH};

use rayon::prelude::*;

use crate::model::{FileRec, Progress, ScanJob, ScanResult, TopFiles};
use crate::safety::apply_annotations;

#[cfg(windows)]
use std::os::windows::fs::MetadataExt;

#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
#[cfg(windows)]
const CLOUD_ATTRS: u32 = 0x1000 | 0x40000 | 0x400000; // OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS

pub struct LocalScanJob {
    root: String,
    cancelled: AtomicBool,
    done: AtomicBool,
    error: Mutex<Option<String>>,
    files: AtomicU64,
    bytes: AtomicU64,
    current: Mutex<String>,
    result: Mutex<Option<ScanResult>>,
    started: Instant,
}

impl LocalScanJob {
    pub fn new(root: String) -> Self {
        Self {
            root,
            cancelled: AtomicBool::new(false),
            done: AtomicBool::new(false),
            error: Mutex::new(None),
            files: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            current: Mutex::new(String::new()),
            result: Mutex::new(None),
            started: Instant::now(),
        }
    }

    pub fn run(&self) {
        let outcome = self.scan_root();
        let was_cancelled = self.cancelled.load(Ordering::Acquire);
        if was_cancelled {
            *self.error.lock().unwrap_or_else(|e| e.into_inner()) = Some("Scan cancelled".to_string());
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

    fn scan_root(&self) -> Result<ScanResult, String> {
        let root = Path::new(&self.root);
        let mut top_errors = 0u64;
        let entries: Vec<DirEntry> = fs::read_dir(root)
            .map_err(|e| e.to_string())?
            .filter_map(|entry| match entry {
                Ok(e) => Some(e),
                Err(_) => {
                    top_errors += 1;
                    None
                }
            })
            .collect();

        let ctx = ScanContext {
            job: self,
            top: TopFiles::new(),
            errors: AtomicU64::new(top_errors),
        };

        let mut children: Vec<FileRec> = entries
            .into_par_iter()
            .filter_map(|entry| ctx.process_top(entry))
            .collect();

        children.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));

        let total: u64 = children.iter().map(|c| c.size).sum();
        let cloud: u64 = children
            .iter()
            .map(|c| {
                if c.is_dir {
                    c.cloud_bytes.unwrap_or(0)
                } else if c.cloud {
                    c.logical.unwrap_or(0)
                } else {
                    0
                }
            })
            .sum();

        Ok(ScanResult {
            root: self.root.clone(),
            total,
            cloud,
            errors: ctx.errors.load(Ordering::Relaxed),
            children,
            top_files: ctx.top.sorted(),
            elapsed: self.started.elapsed().as_secs_f64(),
            partial: None,
            phone: None,
        })
    }
}

impl ScanJob for LocalScanJob {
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
        if !self.done.load(Ordering::Acquire) {
            return None;
        }
        self.result.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    fn is_done(&self) -> bool {
        self.done.load(Ordering::Acquire)
    }
}

struct ScanContext<'a> {
    job: &'a LocalScanJob,
    top: TopFiles,
    errors: AtomicU64,
}

#[derive(Default, Clone, Copy)]
struct DirStats {
    size: u64,
    cloud: u64,
    files: u64,
    latest: f64,
}

impl DirStats {
    fn add(&mut self, other: &DirStats) {
        self.size = self.size.saturating_add(other.size);
        self.cloud = self.cloud.saturating_add(other.cloud);
        self.files = self.files.saturating_add(other.files);
        if other.latest > self.latest {
            self.latest = other.latest;
        }
    }
}

pub(crate) fn mtime_of(md: &Metadata) -> f64 {
    md.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

pub(crate) fn file_atomic_attrs(md: &Metadata) -> (bool, bool) {
    // Returns (skip, is_cloud).
    let ft = md.file_type();
    if ft.is_symlink() {
        return (true, false);
    }
    #[cfg(windows)]
    {
        let attrs = md.file_attributes();
        let cloud = attrs & CLOUD_ATTRS != 0;
        let reparse = attrs & FILE_ATTRIBUTE_REPARSE_POINT != 0;
        if reparse && !cloud && ft.is_dir() {
            // Junction or directory mount point: skip to prevent cycles.
            return (true, false);
        }
        (false, cloud)
    }
    #[cfg(not(windows))]
    {
        (false, false)
    }
}

impl<'a> ScanContext<'a> {
    fn cancelled(&self) -> bool {
        self.job.cancelled.load(Ordering::Relaxed)
    }

    fn set_current(&self, path: &Path) {
        // Progress is best effort: never stall a scan waiting for the status poller.
        if let Ok(mut current) = self.job.current.try_lock() {
            *current = path.to_string_lossy().into_owned();
        }
    }

    fn process_top(&self, entry: DirEntry) -> Option<FileRec> {
        if self.cancelled() {
            return None;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let md = match entry.metadata() {
            Ok(m) => m,
            Err(_) => {
                self.errors.fetch_add(1, Ordering::Relaxed);
                return None;
            }
        };
        let (skip, cloud) = file_atomic_attrs(&md);
        if skip {
            return None;
        }
        let mtime = mtime_of(&md);
        let path_str = path.to_string_lossy().into_owned();

        if md.is_dir() {
            let stats = self.scan_dir(&path);
            let mut rec = FileRec::dir(
                name,
                path_str,
                stats.size,
                stats.size.saturating_add(stats.cloud),
                stats.files,
                mtime.max(stats.latest),
                stats.cloud > 0 && stats.size == 0,
                stats.cloud,
                None,
            );
            apply_annotations(&mut rec);
            Some(rec)
        } else {
            let size = md.len();
            let physical = if cloud { 0 } else { size };
            self.job.files.fetch_add(1, Ordering::Relaxed);
            if !cloud {
                self.job.bytes.fetch_add(size, Ordering::Relaxed);
                if self.top.consider(size) {
                    let mut rec = FileRec::file(
                        name.clone(),
                        path_str.clone(),
                        size,
                        size,
                        mtime,
                        false,
                        true,
                    );
                    apply_annotations(&mut rec);
                    self.top.push(rec);
                }
            }
            let mut rec = FileRec::file(name, path_str, physical, size, mtime, cloud, true);
            apply_annotations(&mut rec);
            Some(rec)
        }
    }

    fn scan_dir(&self, dir: &Path) -> DirStats {
        let mut stats = DirStats::default();
        if self.cancelled() {
            return stats;
        }
        self.set_current(dir);

        let rd = match fs::read_dir(dir) {
            Ok(rd) => rd,
            Err(_) => {
                self.errors.fetch_add(1, Ordering::Relaxed);
                return stats;
            }
        };

        let mut subdirs: Vec<std::path::PathBuf> = Vec::new();
        for entry in rd {
            if self.cancelled() {
                return stats;
            }
            let entry = match entry {
                Ok(e) => e,
                Err(_) => {
                    self.errors.fetch_add(1, Ordering::Relaxed);
                    continue;
                }
            };
            let md = match entry.metadata() {
                Ok(m) => m,
                Err(_) => {
                    self.errors.fetch_add(1, Ordering::Relaxed);
                    continue;
                }
            };
            let (skip, cloud) = file_atomic_attrs(&md);
            if skip {
                continue;
            }
            if md.is_dir() {
                subdirs.push(entry.path());
                continue;
            }

            let size = md.len();
            let mtime = mtime_of(&md);
            self.job.files.fetch_add(1, Ordering::Relaxed);
            stats.files = stats.files.saturating_add(1);
            stats.latest = stats.latest.max(mtime);
            if cloud {
                stats.cloud = stats.cloud.saturating_add(size);
            } else {
                stats.size = stats.size.saturating_add(size);
                self.job.bytes.fetch_add(size, Ordering::Relaxed);
                if self.top.consider(size) {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    let path_str = entry.path().to_string_lossy().into_owned();
                    let mut rec =
                        FileRec::file(name, path_str, size, size, mtime, false, true);
                    apply_annotations(&mut rec);
                    self.top.push(rec);
                }
            }
        }

        if subdirs.len() > 1 {
            let parts: Vec<DirStats> = subdirs
                .par_iter()
                .map(|sub| self.scan_dir(sub))
                .collect();
            for part in &parts {
                stats.add(part);
            }
        } else {
            for sub in &subdirs {
                let part = self.scan_dir(sub);
                stats.add(&part);
            }
        }
        stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_tree() -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "filetoss-scan-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(root.join("big").join("nested")).unwrap();
        fs::create_dir_all(root.join("small")).unwrap();
        fs::write(root.join("big").join("nested").join("video.bin"), vec![1u8; 50_000]).unwrap();
        fs::write(root.join("big").join("photo.jpg"), vec![2u8; 10_000]).unwrap();
        fs::write(root.join("small").join("note.txt"), b"hello").unwrap();
        let mut f = fs::File::create(root.join("top.bin")).unwrap();
        f.write_all(&vec![3u8; 20_000]).unwrap();
        root
    }

    #[test]
    fn scans_sizes_and_top_files() {
        let root = temp_tree();
        let job = LocalScanJob::new(root.to_string_lossy().into_owned());
        job.run();
        let progress = job.progress();
        assert!(progress.done);
        assert!(progress.error.is_none(), "{:?}", progress.error);
        let result = job.result().expect("result");
        assert_eq!(result.total, 50_000 + 10_000 + 5 + 20_000);
        assert_eq!(result.children.len(), 3);
        assert_eq!(result.children[0].name, "big");
        assert_eq!(result.children[0].size, 60_000);
        assert_eq!(result.children[0].files, Some(2));
        let top: Vec<&str> = result.top_files.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(top, vec!["video.bin", "top.bin", "photo.jpg", "note.txt"]);
        assert_eq!(result.top_files[0].protected, None);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn reports_missing_root() {
        let job = LocalScanJob::new("C:\\definitely-does-not-exist-filetoss".into());
        job.run();
        let progress = job.progress();
        assert!(progress.done);
        assert!(progress.error.is_some());
        assert!(job.result().is_none());
    }
}
