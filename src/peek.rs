//! Lightweight previews: folder listing, zip index and text head.
//!
//! ZIP previews only need names and uncompressed sizes, not file contents, so
//! this module reads the central directory with a small parser.

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

use serde_json::{json, Value};

#[cfg(windows)]
use std::os::windows::fs::MetadataExt;

const IMAGE_EXT: &[&str] = &[
    ".jpg", ".jpeg", ".png", ".gif", ".webp", ".bmp", ".avif", ".svg", ".ico",
];
const ZIP_EXT: &[&str] = &[".zip", ".jar", ".apk", ".docx", ".xlsx", ".pptx", ".nupkg", ".whl"];

#[cfg(windows)]
const CLOUD_ATTRS: u32 = 0x1000 | 0x40000 | 0x400000;

fn file_ext(path: &str) -> String {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_lowercase()))
        .unwrap_or_default()
}

fn is_cloud_metadata(md: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        md.file_attributes() & CLOUD_ATTRS != 0
    }
    #[cfg(not(windows))]
    {
        let _ = md;
        false
    }
}

fn peek_dir(path: &str) -> Value {
    let rd = match fs::read_dir(path) {
        Ok(rd) => rd,
        Err(e) => {
            return json!({"kind": "dir", "error": e.to_string(), "items": [], "images": []});
        }
    };

    let mut sort_items: Vec<(String, bool, u64)> = Vec::new();
    let mut images: Vec<String> = Vec::new();

    for entry in rd {
        if sort_items.len() >= 400 {
            break;
        }
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        let md = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        let is_dir = md.is_dir();
        let size = if is_dir { 0 } else { md.len() };
        let name = entry.file_name().to_string_lossy().into_owned();
        let ext = file_ext(&name);
        if !is_dir
            && IMAGE_EXT.contains(&ext.as_str())
            && images.len() < 6
            && !is_cloud_metadata(&md)
        {
            images.push(entry.path().to_string_lossy().into_owned());
        }
        sort_items.push((name, is_dir, size));
    }

    sort_items.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| b.2.cmp(&a.2))
            .then_with(|| a.0.cmp(&b.0))
    });
    let count = sort_items.len();
    let items: Vec<Value> = sort_items
        .into_iter()
        .take(40)
        .map(|(name, is_dir, size)| json!({"name": name, "isDir": is_dir, "size": size}))
        .collect();

    json!({
        "kind": "dir",
        "items": items,
        "count": count,
        "images": images,
    })
}

// ---------------------------------------------------------------- zip index

fn u16_at(buf: &[u8], off: usize) -> Option<u16> {
    Some(u16::from_le_bytes(buf.get(off..off + 2)?.try_into().ok()?))
}

fn u32_at(buf: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_le_bytes(buf.get(off..off + 4)?.try_into().ok()?))
}

fn u64_at(buf: &[u8], off: usize) -> Option<u64> {
    Some(u64::from_le_bytes(buf.get(off..off + 8)?.try_into().ok()?))
}

fn read_at(file: &mut File, offset: u64, buf: &mut [u8]) -> io::Result<()> {
    file.seek(SeekFrom::Start(offset))?;
    file.read_exact(buf)
}

fn zip64_uncompressed_size(extra: &[u8]) -> Option<u64> {
    let mut pos = 0usize;
    while pos + 4 <= extra.len() {
        let id = u16_at(extra, pos)?;
        let len = u16_at(extra, pos + 2)? as usize;
        pos += 4;
        let data = extra.get(pos..pos + len)?;
        if id == 0x0001 {
            // Values appear in this order, only when the 32-bit field is 0xFFFFFFFF.
            return u64_at(data, 0);
        }
        pos += len;
    }
    None
}

fn decode_zip_name(bytes: &[u8]) -> String {
    // UTF-8 flag (bit 11) is common; other names fall back to a
    // lossy conversion rather than pulling a code-page table into the exe.
    String::from_utf8_lossy(bytes).into_owned()
}

/// Read the ZIP central directory and keep only the 40 largest entries.
fn zip_entries(path: &str) -> Result<(usize, Vec<(u64, String, bool)>), String> {
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let file_len = file.metadata().map_err(|e| e.to_string())?.len();
    if file_len < 22 {
        return Err("Not a zip archive (too small).".to_string());
    }

    let tail_len = file_len.min(22 + 65535) as usize;
    let tail_start = file_len - tail_len as u64;
    let mut tail = vec![0u8; tail_len];
    read_at(&mut file, tail_start, &mut tail).map_err(|e| e.to_string())?;

    let eocd = (0..=tail_len - 22)
        .rev()
        .find(|&pos| {
            tail[pos..pos + 4] == [0x50, 0x4b, 0x05, 0x06]
                && pos + 22 + u16_at(&tail, pos + 20).unwrap_or(0) as usize <= tail_len
        })
        .ok_or_else(|| "Not a zip archive (no end record).".to_string())?;

    let mut total_entries = u16_at(&tail, eocd + 10).unwrap_or(0) as u64;
    let mut cd_size = u32_at(&tail, eocd + 12).unwrap_or(0) as u64;
    let mut cd_offset = u32_at(&tail, eocd + 16).unwrap_or(0) as u64;

    if total_entries == 0xFFFF || cd_size == 0xFFFF_FFFF || cd_offset == 0xFFFF_FFFF {
        // ZIP64 locator sits immediately before the classic end record.
        if eocd >= 20 {
            let loc = &tail[eocd - 20..eocd];
            if loc[..4] == [0x50, 0x4b, 0x06, 0x07] {
                if let Some(z64_off) = u64_at(loc, 8) {
                    if z64_off.checked_add(56).is_some_and(|end| end <= file_len) {
                        let mut z = [0u8; 56];
                        if read_at(&mut file, z64_off, &mut z).is_ok()
                            && z[..4] == [0x50, 0x4b, 0x06, 0x06]
                        {
                            if let Some(v) = u64_at(&z, 32) {
                                total_entries = v;
                            }
                            if let Some(v) = u64_at(&z, 40) {
                                cd_size = v;
                            }
                            if let Some(v) = u64_at(&z, 48) {
                                cd_offset = v;
                            }
                        }
                    }
                }
            }
        }
    }
    let _ = total_entries;

    let cd_end = cd_offset
        .checked_add(cd_size)
        .filter(|&end| end <= file_len)
        .ok_or_else(|| "Invalid ZIP central directory.".to_string())?;
    if cd_end == cd_offset {
        return Ok((0, Vec::new()));
    }

    let mut offset = cd_offset;
    let mut count = 0usize;
    // Keep the 40 largest entries instead of loading every name in huge archives.
    let mut top: Vec<(u64, String, bool)> = Vec::with_capacity(40);
    let mut header = [0u8; 46];

    while offset < cd_end {
        if offset + 46 > cd_end {
            return Err("Invalid ZIP central directory entry.".to_string());
        }
        read_at(&mut file, offset, &mut header).map_err(|e| e.to_string())?;
        if header[..4] != [0x50, 0x4b, 0x01, 0x02] {
            return Err("Invalid ZIP central directory entry.".to_string());
        }
        let mut size = u32_at(&header, 24).unwrap_or(0) as u64;
        let name_len = u16_at(&header, 28).unwrap_or(0) as usize;
        let extra_len = u16_at(&header, 30).unwrap_or(0) as usize;
        let comment_len = u16_at(&header, 32).unwrap_or(0) as usize;
        let var_len = name_len
            .checked_add(extra_len)
            .and_then(|v| v.checked_add(comment_len))
            .ok_or_else(|| "Invalid ZIP central directory entry.".to_string())?;
        if offset + 46 + var_len as u64 > cd_end {
            return Err("Invalid ZIP central directory entry.".to_string());
        }
        let mut var = vec![0u8; var_len];
        read_at(&mut file, offset + 46, &mut var).map_err(|e| e.to_string())?;

        if size == 0xFFFF_FFFF {
            if let Some(real) =
                zip64_uncompressed_size(&var[name_len..name_len + extra_len])
            {
                size = real;
            }
        }
        let name = decode_zip_name(&var[..name_len]);
        let is_dir = name.ends_with('/');
        count += 1;

        if top.len() < 40 {
            top.push((size, name, is_dir));
        } else if let Some((min_idx, min_entry)) =
            top.iter().enumerate().min_by_key(|(_, entry)| entry.0)
        {
            if size > min_entry.0 {
                top[min_idx] = (size, name, is_dir);
            }
        }
        offset += 46 + var_len as u64;
    }

    top.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    Ok((count, top))
}

fn peek_zip(path: &str) -> Value {
    match zip_entries(path) {
        Ok((count, entries)) => {
            let items: Vec<Value> = entries
                .into_iter()
                .map(|(size, name, is_dir)| {
                    json!({"name": name, "size": size, "isDir": is_dir})
                })
                .collect();
            json!({"kind": "zip", "count": count, "items": items})
        }
        Err(e) => json!({"kind": "zip", "error": e, "items": []}),
    }
}

/// Preview a local path. Mirrors the JSON shapes used by `static/app.js`.
pub fn peek(path: &str) -> Value {
    let meta = fs::metadata(path).ok();
    if meta.as_ref().is_some_and(|m| m.is_dir()) {
        return peek_dir(path);
    }

    let ext = file_ext(path);
    if ZIP_EXT.contains(&ext.as_str()) {
        return peek_zip(path);
    }

    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(e) => return json!({"kind": "error", "error": e.to_string()}),
    };
    let mut raw = Vec::with_capacity(6000);
    if let Err(e) = file.by_ref().take(6000).read_to_end(&mut raw) {
        return json!({"kind": "error", "error": e.to_string()});
    }
    let head_len = raw.len().min(2000);
    if raw[..head_len].contains(&0) {
        return json!({"kind": "binary"});
    }
    json!({"kind": "text", "text": String::from_utf8_lossy(&raw)})
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn build_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut central = Vec::new();
        for (name, data) in entries {
            let offset = out.len() as u32;
            let name_bytes = name.as_bytes();
            let size = data.len() as u32;
            // Local header (stored, no CRC check needed for listing).
            out.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
            out.extend_from_slice(&20u16.to_le_bytes());
            out.extend_from_slice(&0x800u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u32.to_le_bytes());
            out.extend_from_slice(&size.to_le_bytes());
            out.extend_from_slice(&size.to_le_bytes());
            out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(name_bytes);
            out.extend_from_slice(data);

            central.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
            central.extend_from_slice(&20u16.to_le_bytes());
            central.extend_from_slice(&20u16.to_le_bytes());
            central.extend_from_slice(&0x800u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u32.to_le_bytes());
            central.extend_from_slice(&size.to_le_bytes());
            central.extend_from_slice(&size.to_le_bytes());
            central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u32.to_le_bytes());
            central.extend_from_slice(&offset.to_le_bytes());
            central.extend_from_slice(name_bytes);
        }
        let cd_offset = out.len() as u32;
        let cd_size = central.len() as u32;
        out.extend_from_slice(&central);
        out.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        out.extend_from_slice(&cd_size.to_le_bytes());
        out.extend_from_slice(&cd_offset.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out
    }

    #[test]
    fn peeks_text_binary_dir_and_zip() {
        let root = std::env::temp_dir().join(format!(
            "filetoss-peek-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(root.join("sub")).unwrap();
        fs::write(root.join("hello.txt"), b"hola mundo").unwrap();
        fs::write(root.join("blob.bin"), [0u8, 1, 2, 3]).unwrap();
        fs::write(root.join("big.dat"), vec![9u8; 100]).unwrap();

        let text = peek(root.join("hello.txt").to_str().unwrap());
        assert_eq!(text["kind"], "text");
        assert_eq!(text["text"], "hola mundo");

        let binary = peek(root.join("blob.bin").to_str().unwrap());
        assert_eq!(binary["kind"], "binary");

        let dir = peek(root.to_str().unwrap());
        assert_eq!(dir["kind"], "dir");
        assert_eq!(dir["count"], 4);
        assert_eq!(dir["items"][0]["name"], "sub");
        assert_eq!(dir["items"][0]["isDir"], true);
        assert_eq!(dir["items"][1]["name"], "big.dat");

        let zip_path = root.join("sample.zip");
        fs::write(
            &zip_path,
            build_zip(&[
                ("folder/", b""),
                ("small.txt", b"abc"),
                ("large.txt", &vec![b'x'; 50]),
            ]),
        )
        .unwrap();
        let z = peek(zip_path.to_str().unwrap());
        assert_eq!(z["kind"], "zip");
        assert_eq!(z["count"], 3);
        assert_eq!(z["items"][0]["name"], "large.txt");
        assert_eq!(z["items"][0]["size"], 50);
        assert_eq!(z["items"][2]["name"], "folder/");
        assert_eq!(z["items"][2]["isDir"], true);

        // A broken archive reports an error instead of panicking.
        let bad_zip = root.join("bad.zip");
        fs::write(&bad_zip, b"not a zip at all").unwrap();
        let bad = peek(bad_zip.to_str().unwrap());
        assert_eq!(bad["kind"], "zip");
        assert!(bad["error"].is_string());

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn reads_zip64_size_and_directory() {
        let root = std::env::temp_dir().join(format!(
            "filetoss-peek-zip64-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        let name = b"huge.bin";
        let mut b = Vec::new();
        // Local header stub, unused by the listing parser.
        b.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
        b.extend_from_slice(&[0u8; 26]);
        b.extend_from_slice(&(name.len() as u16).to_le_bytes());
        b.extend_from_slice(name);
        let cd_offset = b.len() as u64;
        // Central entry with 0xFFFFFFFF size and a ZIP64 extra field.
        b.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
        b.extend_from_slice(&20u16.to_le_bytes()); // version made by
        b.extend_from_slice(&20u16.to_le_bytes()); // version needed
        b.extend_from_slice(&0x800u16.to_le_bytes()); // UTF-8 flag
        b.extend_from_slice(&0u16.to_le_bytes()); // method
        b.extend_from_slice(&0u16.to_le_bytes()); // time
        b.extend_from_slice(&0u16.to_le_bytes()); // date
        b.extend_from_slice(&0u32.to_le_bytes()); // crc
        b.extend_from_slice(&0u32.to_le_bytes()); // compressed size
        b.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // ZIP64 uncompressed size
        b.extend_from_slice(&(name.len() as u16).to_le_bytes());
        b.extend_from_slice(&12u16.to_le_bytes()); // extra len
        b.extend_from_slice(&0u16.to_le_bytes()); // comment len
        b.extend_from_slice(&0u16.to_le_bytes()); // disk start
        b.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        b.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        b.extend_from_slice(&0u32.to_le_bytes()); // local header offset
        b.extend_from_slice(name);
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&8u16.to_le_bytes());
        b.extend_from_slice(&5_000_000_000u64.to_le_bytes());
        let cd_size = b.len() as u64 - cd_offset;
        let z64_offset = b.len() as u64;
        // ZIP64 end of central directory record.
        let mut z = vec![0u8; 56];
        z[..4].copy_from_slice(&[0x50, 0x4b, 0x06, 0x06]);
        z[32..40].copy_from_slice(&1u64.to_le_bytes());
        z[40..48].copy_from_slice(&cd_size.to_le_bytes());
        z[48..56].copy_from_slice(&cd_offset.to_le_bytes());
        b.extend_from_slice(&z);
        // ZIP64 locator.
        let mut loc = vec![0u8; 20];
        loc[..4].copy_from_slice(&[0x50, 0x4b, 0x06, 0x07]);
        loc[8..16].copy_from_slice(&z64_offset.to_le_bytes());
        loc[16..20].copy_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&loc);
        // Classic end record with ZIP64 sentinel values.
        b.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
        b.extend_from_slice(&[0u8; 4]);
        b.extend_from_slice(&0xFFFFu16.to_le_bytes());
        b.extend_from_slice(&0xFFFFu16.to_le_bytes());
        b.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        b.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        b.extend_from_slice(&[0u8; 2]);

        let zip_path = root.join("zip64.zip");
        fs::write(&zip_path, b).unwrap();
        let z = peek(zip_path.to_str().unwrap());
        assert_eq!(z["kind"], "zip");
        assert_eq!(z["count"], 1);
        assert_eq!(z["items"][0]["name"], "huge.bin");
        assert_eq!(z["items"][0]["size"], 5_000_000_000u64);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn zip_keeps_only_top_40_but_counts_all() {
        let root = std::env::temp_dir().join(format!(
            "filetoss-peek-zip-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        let names: Vec<String> = (0..60).map(|i| format!("f{i:02}.txt")).collect();
        let mut entries: Vec<(&str, Vec<u8>)> = Vec::new();
        for (i, name) in names.iter().enumerate() {
            entries.push((name.as_str(), vec![0u8; i + 1]));
        }
        let refs: Vec<(&str, &[u8])> = entries
            .iter()
            .map(|(n, d)| (*n, d.as_slice()))
            .collect();
        let zip_path = root.join("many.zip");
        let mut file = File::create(&zip_path).unwrap();
        file.write_all(&build_zip(&refs)).unwrap();
        drop(file);
        let z = peek(zip_path.to_str().unwrap());
        assert_eq!(z["kind"], "zip");
        assert_eq!(z["count"], 60);
        assert_eq!(z["items"].as_array().unwrap().len(), 40);
        assert_eq!(z["items"][0]["name"], "f59.txt");
        let _ = fs::remove_dir_all(root);
    }
}
