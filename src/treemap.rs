//! Background storage map (treemap) builder.
//!
//! Runs as its own job so it never blocks the normal scan flow. It walks the
//! folder tree in parallel and keeps a compact tree of directories plus files
//! of 256 KB or more. Smaller files in the same folder are summed into one
//! synthetic leaf so the result stays small enough for the browser.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use rayon::prelude::*;
use serde::Serialize;

use crate::model::{ext_of, Progress};
use crate::scan::file_atomic_attrs;

const SMALL_FILE: u64 = 256 * 1024;
const MAX_NODES: usize = 30_000;
const MAX_CHILDREN: usize = 200;
const MAX_DEPTH: usize = 14;

fn is_false(v: &bool) -> bool {
    !*v
}

#[derive(Debug, Clone, Serialize)]
pub struct TNode {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub dir: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<TNode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ext: Option<String>,
    #[serde(skip_serializing_if = "is_false")]
    pub small: bool,
}

impl TNode {
    fn leaf(name: String, path: String, size: u64, dir: bool, ext: Option<String>) -> Self {
        Self {
            name,
            path,
            size,
            dir,
            children: Vec::new(),
            ext,
            small: false,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreemapResult {
    pub root: String,
    pub total: u64,
    pub truncated: bool,
    pub tree: TNode,
}

pub struct TreemapJob {
    root: String,
    cancelled: AtomicBool,
    done: AtomicBool,
    error: Mutex<Option<String>>,
    files: AtomicU64,
    bytes: AtomicU64,
    errors: AtomicU64,
    nodes: AtomicU64,
    current: Mutex<String>,
    result: Mutex<Option<TreemapResult>>,
    started: Instant,
}

impl TreemapJob {
    pub fn new(root: String) -> Self {
        Self {
            root,
            cancelled: AtomicBool::new(false),
            done: AtomicBool::new(false),
            error: Mutex::new(None),
            files: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            errors: AtomicU64::new(0),
            nodes: AtomicU64::new(0),
            current: Mutex::new(String::new()),
            result: Mutex::new(None),
            started: Instant::now(),
        }
    }

    pub fn run(&self) {
        let outcome = self.build();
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

    pub fn result(&self) -> Option<TreemapResult> {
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

    fn build(&self) -> Result<TreemapResult, String> {
        let root_path = Path::new(&self.root);
        let meta = fs::metadata(root_path).map_err(|e| e.to_string())?;
        if !meta.is_dir() {
            return Err("That folder doesn't exist.".to_string());
        }
        let mut tree = self.walk(root_path, 0);
        if self.cancelled() {
            return Err("Scan cancelled".to_string());
        }
        let threshold = (tree.size / 5000).max(1);
        let mut budget = 25_000usize;
        let truncated = self.prune(&mut tree, threshold, &mut budget, 0);
        Ok(TreemapResult {
            root: self.root.clone(),
            total: tree.size,
            truncated,
            tree,
        })
    }

    fn walk(&self, dir: &Path, depth: usize) -> TNode {
        let path_str = dir.to_string_lossy().into_owned();
        let name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path_str.clone());
        self.set_current(dir);

        if self.cancelled() || depth >= MAX_DEPTH || self.nodes.load(Ordering::Relaxed) as usize >= MAX_NODES {
            let size = self.sum_dir(dir);
            return TNode::leaf(name, path_str, size, true, None);
        }

        let rd = match fs::read_dir(dir) {
            Ok(rd) => rd,
            Err(_) => {
                self.errors.fetch_add(1, Ordering::Relaxed);
                return TNode::leaf(name, path_str, 0, true, None);
            }
        };

        let mut files: Vec<TNode> = Vec::new();
        let mut subdirs: Vec<PathBuf> = Vec::new();
        let mut small_bytes = 0u64;
        let mut total = 0u64;

        for entry in rd {
            if self.cancelled() {
                break;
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
            self.files.fetch_add(1, Ordering::Relaxed);
            if cloud {
                continue;
            }
            let size = md.len();
            self.bytes.fetch_add(size, Ordering::Relaxed);
            total = total.saturating_add(size);
            if size < SMALL_FILE {
                small_bytes = small_bytes.saturating_add(size);
                continue;
            }
            let p = entry.path().to_string_lossy().into_owned();
            let fname = entry.file_name().to_string_lossy().into_owned();
            let ext = ext_of(&fname).trim_start_matches('.').to_string();
            self.nodes.fetch_add(1, Ordering::Relaxed);
            files.push(TNode::leaf(
                fname,
                p,
                size,
                false,
                Some(ext),
            ));
        }

        let mut children: Vec<TNode> = if subdirs.len() > 1 {
            subdirs
                .par_iter()
                .map(|sub| self.walk(sub, depth + 1))
                .collect()
        } else {
            subdirs.iter().map(|sub| self.walk(sub, depth + 1)).collect()
        };
        total = total.saturating_add(children.iter().map(|c| c.size).sum::<u64>());
        children.append(&mut files);
        if small_bytes > 0 {
            self.nodes.fetch_add(1, Ordering::Relaxed);
            children.push(TNode {
                name: String::new(),
                path: path_str.clone(),
                size: small_bytes,
                dir: false,
                children: Vec::new(),
                ext: None,
                small: true,
            });
        }
        children.retain(|c| c.size > 0);
        TNode {
            name,
            path: path_str,
            size: total,
            dir: true,
            children,
            ext: None,
            small: false,
        }
    }

    /// Size-only walk used when the tree hits its depth or node cap.
    fn sum_dir(&self, dir: &Path) -> u64 {
        if self.cancelled() {
            return 0;
        }
        let rd = match fs::read_dir(dir) {
            Ok(rd) => rd,
            Err(_) => {
                self.errors.fetch_add(1, Ordering::Relaxed);
                return 0;
            }
        };
        let mut total = 0u64;
        let mut subdirs: Vec<PathBuf> = Vec::new();
        for entry in rd {
            if self.cancelled() {
                break;
            }
            let Ok(entry) = entry else {
                self.errors.fetch_add(1, Ordering::Relaxed);
                continue;
            };
            let Ok(md) = entry.metadata() else {
                self.errors.fetch_add(1, Ordering::Relaxed);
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
                let size = md.len();
                self.bytes.fetch_add(size, Ordering::Relaxed);
                total = total.saturating_add(size);
            }
        }
        let parts: Vec<u64> = if subdirs.len() > 1 {
            subdirs.par_iter().map(|s| self.sum_dir(s)).collect()
        } else {
            subdirs.iter().map(|s| self.sum_dir(s)).collect()
        };
        for p in parts {
            total = total.saturating_add(p);
        }
        total
    }

    /// Drops tiny blocks and caps width/depth, merging dropped size into a
    /// synthetic "small" leaf per folder. Returns true when anything was cut.
    fn prune(&self, node: &mut TNode, threshold: u64, budget: &mut usize, depth: usize) -> bool {
        if !node.dir || node.children.is_empty() {
            return false;
        }
        let mut cut = false;
        let mut kept: Vec<TNode> = Vec::new();
        let mut other = 0u64;
        for mut child in std::mem::take(&mut node.children) {
            if *budget == 0 || depth >= MAX_DEPTH || child.size < threshold {
                other = other.saturating_add(child.size);
                cut = true;
                continue;
            }
            *budget -= 1;
            if self.prune(&mut child, threshold, budget, depth + 1) {
                cut = true;
            }
            kept.push(child);
        }
        kept.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
        if kept.len() > MAX_CHILDREN {
            for c in kept.drain(MAX_CHILDREN..) {
                other = other.saturating_add(c.size);
            }
            cut = true;
        }
        if other > 0 {
            kept.push(TNode {
                name: String::new(),
                path: node.path.clone(),
                size: other,
                dir: false,
                children: Vec::new(),
                ext: None,
                small: true,
            });
        }
        node.children = kept;
        cut
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_tree() -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "filetoss-map-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(root.join("big").join("nested")).unwrap();
        fs::create_dir_all(root.join("small")).unwrap();
        fs::write(root.join("big").join("nested").join("video.bin"), vec![1u8; 2_000_000]).unwrap();
        fs::write(root.join("big").join("photo.jpg"), vec![2u8; 10_000]).unwrap();
        fs::write(root.join("small").join("note.txt"), vec![4u8; 100_000]).unwrap();
        fs::write(root.join("top.bin"), vec![3u8; 1_500_000]).unwrap();
        root
    }

    #[test]
    fn builds_tree_with_sizes() {
        let root = temp_tree();
        let job = TreemapJob::new(root.to_string_lossy().into_owned());
        job.run();
        let progress = job.progress();
        assert!(progress.done);
        assert!(progress.error.is_none(), "{:?}", progress.error);
        let result = job.result().expect("result");
        assert_eq!(result.total, 2_000_000 + 10_000 + 100_000 + 1_500_000);
        let child_sum: u64 = result.tree.children.iter().map(|c| c.size).sum();
        assert_eq!(child_sum, result.total);
        assert!(result.tree.dir);
        let names: Vec<&str> = result.tree.children.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names[0], "big");
        assert_eq!(names[1], "top.bin");
        let big = &result.tree.children[0];
        let nested = big.children.iter().find(|c| c.name == "nested").expect("nested");
        assert_eq!(nested.size, 2_000_000);
        assert_eq!(nested.children[0].ext.as_deref(), Some("bin"));
        // Small files are merged into one synthetic leaf.
        let leaf_dir = result.tree.children.iter().find(|c| c.name == "small").expect("small");
        assert!(leaf_dir.children.iter().any(|c| c.small));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn reports_missing_root() {
        let job = TreemapJob::new("C:\\definitely-does-not-exist-filetoss".into());
        job.run();
        assert!(job.progress().error.is_some());
        assert!(job.result().is_none());
    }
}
