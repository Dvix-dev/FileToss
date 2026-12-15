//! Small MIME table for the file types FileToss serves.

use std::path::Path;

pub const HTML: &str = "text/html; charset=utf-8";
pub const CSS: &str = "text/css; charset=utf-8";
pub const JS: &str = "text/javascript; charset=utf-8";
pub const ICO: &str = "image/x-icon";
pub const WOFF2: &str = "font/woff2";

pub fn from_path(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase());
    from_ext(ext.as_deref().unwrap_or(""))
}

pub fn from_ext(ext: &str) -> &'static str {
    match ext {
        "html" | "htm" => HTML,
        "css" => CSS,
        "js" | "mjs" => JS,
        "json" => "application/json",
        "txt" | "log" | "md" | "csv" | "ini" | "cfg" | "toml" | "rs" | "py" | "jsx" | "ts"
        | "tsx" | "c" | "h" | "cpp" | "hpp" | "java" | "go" | "rb" | "php" | "sh" | "bat"
        | "ps1" | "xml" | "yaml" | "yml" | "sql" => "text/plain; charset=utf-8",
        "pdf" => "application/pdf",
        "png" => "image/png",
        "jpg" | "jpeg" | "jfif" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "avif" => "image/avif",
        "svg" => "image/svg+xml",
        "ico" => ICO,
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "mkv" => "video/x-matroska",
        "avi" => "video/x-msvideo",
        "ogv" => "video/ogg",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" | "oga" => "audio/ogg",
        "flac" => "audio/flac",
        "m4a" => "audio/mp4",
        "aac" => "audio/aac",
        "opus" => "audio/opus",
        "weba" => "audio/webm",
        "zip" | "jar" | "apk" | "docx" | "xlsx" | "pptx" | "nupkg" | "whl" => "application/zip",
        "woff2" => WOFF2,
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "exe" | "msi" => "application/vnd.microsoft.portable-executable",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_common_preview_types() {
        assert_eq!(from_path(Path::new("a.PNG")), "image/png");
        assert_eq!(from_path(Path::new("clip.webm")), "video/webm");
        assert_eq!(from_path(Path::new("doc.pdf")), "application/pdf");
        assert_eq!(from_path(Path::new("noext")), "application/octet-stream");
    }
}
