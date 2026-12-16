//! Duplicate file finder.
//!
//! Files are first grouped by size. Only same-size groups are hashed (SHA-256)
//! and split into content-identical groups. Protected system paths and
//! cloud-only files are skipped so every result can safely go to the bin.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use rayon::prelude::*;
use serde::Serialize;

use crate::model::FileRec;
use crate::safety::{self, apply_annotations};
use crate::scan::{file_atomic_attrs, mtime_of};

const MAX_GROUPS: usize = 500;
const READ_BUF: usize = 64 * 1024;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DupProgress {
    pub root: String,
    pub done: bool,
    pub error: Option<String>,
    pub phase: String,
    pub files: u64,
    pub hashed: u64,
    pub bytes: u64,
    pub current: String,
    pub elapsed: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DupGroup {
    pub size: u64,
    pub wasted: u64,
    pub files: Vec<FileRec>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DupResult {
    pub root: String,
    pub groups: Vec<DupGroup>,
    pub total_groups: u64,
    pub total_files: u64,
    pub wasted: u64,
    pub scanned_files: u64,
    pub scanned_bytes: u64,
    pub hashed_files: u64,
    pub errors: u64,
    pub elapsed: f64,
    pub truncated: bool,
}

pub struct DupJob {
    root: String,
    min_size: u64,
    cancelled: AtomicBool,
    done: AtomicBool,
    error: Mutex<Option<String>>,
    phase: Mutex<String>,
    files: AtomicU64,
    hashed: AtomicU64,
    bytes: AtomicU64,
    errors: AtomicU64,
    current: Mutex<String>,
    result: Mutex<Option<DupResult>>,
    started: Instant,
}

struct Candidate {
    path: PathBuf,
    path_str: String,
    name: String,
    size: u64,
    mtime: f64,
}

impl DupJob {
    pub fn new(root: String, min_size: u64) -> Self {
        Self {
            root,
            min_size,
            cancelled: AtomicBool::new(false),
            done: AtomicBool::new(false),
            error: Mutex::new(None),
            phase: Mutex::new("index".to_string()),
            files: AtomicU64::new(0),
            hashed: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            errors: AtomicU64::new(0),
            current: Mutex::new(String::new()),
            result: Mutex::new(None),
            started: Instant::now(),
        }
    }

    pub fn run(&self) {
        let outcome = self.find();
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
        *self.phase.lock().unwrap_or_else(|e| e.into_inner()) = "done".to_string();
        self.done.store(true, Ordering::Release);
    }

    pub fn progress(&self) -> DupProgress {
        DupProgress {
            root: self.root.clone(),
            done: self.done.load(Ordering::Acquire),
            error: self.error.lock().unwrap_or_else(|e| e.into_inner()).clone(),
            phase: self
                .phase
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone(),
            files: self.files.load(Ordering::Relaxed),
            hashed: self.hashed.load(Ordering::Relaxed),
            bytes: self.bytes.load(Ordering::Relaxed),
            current: self
                .current
                .try_lock()
                .map(|c| c.clone())
                .unwrap_or_default(),
            elapsed: self.started.elapsed().as_secs_f64(),
        }
    }

    pub fn result(&self) -> Option<DupResult> {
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

    fn find(&self) -> Result<DupResult, String> {
        let root = Path::new(&self.root);
        let meta = fs::metadata(root).map_err(|e| e.to_string())?;
        if !meta.is_dir() {
            return Err("That folder doesn't exist.".to_string());
        }

        let candidates = self.collect_dir(root);
        if self.cancelled() {
            return Err("Scan cancelled".to_string());
        }

        let mut by_size: HashMap<u64, Vec<Candidate>> = HashMap::new();
        for c in candidates {
            by_size.entry(c.size).or_default().push(c);
        }
        let mut to_hash: Vec<Candidate> = Vec::new();
        for (_, mut group) in by_size {
            if group.len() >= 2 {
                to_hash.append(&mut group);
            }
        }

        *self.phase.lock().unwrap_or_else(|e| e.into_inner()) = "hash".to_string();
        let hashed: Vec<(Candidate, Option<String>)> = to_hash
            .into_par_iter()
            .map(|c| {
                if self.cancelled() {
                    return (c, None);
                }
                let h = self.hash_file(&c.path);
                self.hashed.fetch_add(1, Ordering::Relaxed);
                (c, h)
            })
            .collect();
        if self.cancelled() {
            return Err("Scan cancelled".to_string());
        }

        let mut by_content: HashMap<(u64, String), Vec<Candidate>> = HashMap::new();
        for (c, hash) in hashed {
            if let Some(h) = hash {
                by_content.entry((c.size, h)).or_default().push(c);
            }
        }

        let mut groups: Vec<DupGroup> = Vec::new();
        let mut total_groups = 0u64;
        let mut total_files = 0u64;
        let mut wasted = 0u64;
        for ((size, _), mut files) in by_content {
            if files.len() < 2 {
                continue;
            }
            files.sort_by(|a, b| {
                a.mtime
                    .partial_cmp(&b.mtime)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.path_str.cmp(&b.path_str))
            });
            let extra = files.len() as u64 - 1;
            let group_wasted = size.saturating_mul(extra);
            total_groups += 1;
            total_files += extra;
            wasted = wasted.saturating_add(group_wasted);
            let recs: Vec<FileRec> = files
                .into_iter()
                .map(|c| {
                    let mut rec = FileRec::file(
                        c.name, c.path_str, c.size, c.size, c.mtime, false, true,
                    );
                    apply_annotations(&mut rec);
                    rec
                })
                .collect();
            groups.push(DupGroup {
                size,
                wasted: group_wasted,
                files: recs,
            });
        }

        groups.sort_by(|a, b| {
            b.wasted
                .cmp(&a.wasted)
                .then_with(|| b.size.cmp(&a.size))
                .then_with(|| {
                    let an = a.files.first().map(|f| f.name.as_str()).unwrap_or("");
                    let bn = b.files.first().map(|f| f.name.as_str()).unwrap_or("");
                    an.cmp(bn)
                })
        });
        let truncated = groups.len() > MAX_GROUPS;
        if truncated {
            groups.truncate(MAX_GROUPS);
        }

        Ok(DupResult {
            root: self.root.clone(),
            groups,
            total_groups,
            total_files,
            wasted,
            scanned_files: self.files.load(Ordering::Relaxed),
            scanned_bytes: self.bytes.load(Ordering::Relaxed),
            hashed_files: self.hashed.load(Ordering::Relaxed),
            errors: self.errors.load(Ordering::Relaxed),
            elapsed: self.started.elapsed().as_secs_f64(),
            truncated,
        })
    }

    fn collect_dir(&self, dir: &Path) -> Vec<Candidate> {
        let mut out = Vec::new();
        if self.cancelled() {
            return out;
        }
        self.set_current(dir);
        let rd = match fs::read_dir(dir) {
            Ok(rd) => rd,
            Err(_) => {
                self.errors.fetch_add(1, Ordering::Relaxed);
                return out;
            }
        };

        let mut subdirs: Vec<PathBuf> = Vec::new();
        for entry in rd {
            if self.cancelled() {
                return out;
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
            if cloud {
                continue;
            }

            let size = md.len();
            self.files.fetch_add(1, Ordering::Relaxed);
            self.bytes.fetch_add(size, Ordering::Relaxed);
            if size < self.min_size || size == 0 {
                continue;
            }
            let path = entry.path();
            let path_str = path.to_string_lossy().into_owned();
            if safety::protection_reason(&path_str).is_some() {
                continue;
            }
            out.push(Candidate {
                path,
                path_str,
                name: entry.file_name().to_string_lossy().into_owned(),
                size,
                mtime: mtime_of(&md),
            });
        }

        if subdirs.len() > 1 {
            let parts: Vec<Vec<Candidate>> =
                subdirs.par_iter().map(|d| self.collect_dir(d)).collect();
            for mut part in parts {
                out.append(&mut part);
            }
        } else {
            for sub in &subdirs {
                out.extend(self.collect_dir(sub));
            }
        }
        out
    }

    fn hash_file(&self, path: &Path) -> Option<String> {
        self.set_current(path);
        let mut file = match File::open(path) {
            Ok(f) => f,
            Err(_) => {
                self.errors.fetch_add(1, Ordering::Relaxed);
                return None;
            }
        };
        match std::fs::metadata(path) {
            Ok(m) => {
                // The file can change between indexing and hashing; keep the
                // current size stable for grouping by ignoring mismatches later.
                if !m.is_file() {
                    return None;
                }
            }
            Err(_) => {
                self.errors.fetch_add(1, Ordering::Relaxed);
                return None;
            }
        }
        let mut sha = Sha256::new();
        let mut buf = [0u8; READ_BUF];
        loop {
            if self.cancelled() {
                return None;
            }
            match file.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => sha.update(&buf[..n]),
                Err(_) => {
                    self.errors.fetch_add(1, Ordering::Relaxed);
                    return None;
                }
            }
        }
        Some(sha.hex())
    }
}

// ---------------------------------------------------------------- SHA-256

struct Sha256 {
    h: [u32; 8],
    buf: [u8; 64],
    buf_len: usize,
    len: u64,
}

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
    0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
    0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
    0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
    0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
    0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
    0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
    0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
    0xc67178f2,
];

impl Sha256 {
    fn new() -> Self {
        Self {
            h: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c,
                0x1f83d9ab, 0x5be0cd19,
            ],
            buf: [0u8; 64],
            buf_len: 0,
            len: 0,
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.len = self.len.wrapping_add(data.len() as u64);
        if self.buf_len > 0 {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                self.compress(&block);
                self.buf_len = 0;
            }
        }
        while data.len() >= 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[..64]);
            self.compress(&block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for (i, word) in w.iter_mut().take(16).enumerate() {
            *word = u32::from_be_bytes([
                block[4 * i],
                block[4 * i + 1],
                block[4 * i + 2],
                block[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        self.h[0] = self.h[0].wrapping_add(a);
        self.h[1] = self.h[1].wrapping_add(b);
        self.h[2] = self.h[2].wrapping_add(c);
        self.h[3] = self.h[3].wrapping_add(d);
        self.h[4] = self.h[4].wrapping_add(e);
        self.h[5] = self.h[5].wrapping_add(f);
        self.h[6] = self.h[6].wrapping_add(g);
        self.h[7] = self.h[7].wrapping_add(h);
    }

    fn finalize(mut self) -> [u8; 32] {
        let bit_len = self.len.wrapping_mul(8);
        self.update(&[0x80]);
        while self.buf_len != 56 {
            self.update(&[0]);
        }
        self.update(&bit_len.to_be_bytes());
        let mut out = [0u8; 32];
        for (i, word) in self.h.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }

    fn hex(self) -> String {
        let digest = self.finalize();
        let mut s = String::with_capacity(64);
        for b in digest {
            s.push_str(&format!("{b:02x}"));
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash(data: &[u8]) -> String {
        let mut sha = Sha256::new();
        sha.update(data);
        sha.hex()
    }

    #[test]
    fn sha256_known_vectors() {
        assert_eq!(
            hash(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hash(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hash(b"The quick brown fox jumps over the lazy dog"),
            "d7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592"
        );
        // Multi-block input (56 bytes) with streaming updates.
        let data = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        let mut sha = Sha256::new();
        for chunk in data.chunks(13) {
            sha.update(chunk);
        }
        assert_eq!(
            sha.hex(),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    fn temp_tree() -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "filetoss-dupes-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(root.join("a")).unwrap();
        fs::create_dir_all(root.join("b")).unwrap();
        fs::write(root.join("a").join("x.txt"), b"same content here 1234567890").unwrap();
        fs::write(root.join("b").join("y.txt"), b"same content here 1234567890").unwrap();
        fs::write(root.join("a").join("one.bin"), vec![7u8; 4096]).unwrap();
        fs::write(root.join("b").join("two.bin"), vec![7u8; 4096]).unwrap();
        // Same size as one.bin/two.bin but different content: not a duplicate.
        fs::write(root.join("b").join("other.bin"), vec![8u8; 4096]).unwrap();
        fs::write(root.join("a").join("unique.txt"), b"only one of these").unwrap();
        root
    }

    #[test]
    fn finds_identical_files_only() {
        let root = temp_tree();
        let job = DupJob::new(root.to_string_lossy().into_owned(), 1024);
        job.run();
        let progress = job.progress();
        assert!(progress.done);
        assert!(progress.error.is_none(), "{:?}", progress.error);
        let result = job.result().expect("result");
        assert_eq!(result.groups.len(), 1);
        assert_eq!(result.total_groups, 1);
        assert_eq!(result.total_files, 1);
        assert_eq!(result.wasted, 4096);
        let group = &result.groups[0];
        assert_eq!(group.files.len(), 2);
        assert_eq!(group.size, 4096);
        assert_eq!(group.wasted, 4096);
        assert!(group.files.iter().all(|f| f.is_dir == false));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn min_size_filters_small_files() {
        let root = temp_tree();
        let job = DupJob::new(root.to_string_lossy().into_owned(), 0);
        job.run();
        let result = job.result().expect("result");
        assert_eq!(result.groups.len(), 2);
        assert_eq!(result.total_files, 2);
        assert_eq!(result.wasted, 4096 + 28);
        let _ = fs::remove_dir_all(root);
    }
}
