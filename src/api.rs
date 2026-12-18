use std::collections::HashMap;
use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Query, Request, State};
use axum::http::header::{self, HeaderValue};
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio_stream::wrappers::ReceiverStream;

use crate::cleanup::CleanupJob;
use crate::dupes::DupJob;
use crate::mime;
use crate::model::ScanJob;
use crate::phone::{self, PhoneCache, PhoneScanJob};
use crate::scan::LocalScanJob;
use crate::shell;
use crate::safety;
use crate::static_files;
use crate::treemap::TreemapJob;
use crate::util::absolute_clean;
use crate::peek;

const MAX_BODY: usize = 64 * 1024;

#[derive(Clone)]
pub struct AppState {
    scan: Arc<Mutex<Option<Arc<dyn ScanJob>>>>,
    phones: Arc<Mutex<PhoneCache>>,
    dupes: Arc<Mutex<Option<Arc<DupJob>>>>,
    map: Arc<Mutex<Option<Arc<TreemapJob>>>>,
    cleanup: Arc<Mutex<Option<Arc<CleanupJob>>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            scan: Arc::new(Mutex::new(None)),
            phones: Arc::new(Mutex::new(PhoneCache::default())),
            dupes: Arc::new(Mutex::new(None)),
            map: Arc::new(Mutex::new(None)),
            cleanup: Arc::new(Mutex::new(None)),
        }
    }
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/info", get(api_info))
        .route("/api/phones", get(api_phones))
        .route("/api/scan/status", get(api_scan_status))
        .route("/api/peek", get(api_peek))
        .route("/api/file", get(api_file))
        .route("/api/scan", post(api_scan))
        .route("/api/scan/cancel", post(api_scan_cancel))
        .route("/api/dupes", post(api_dupes))
        .route("/api/dupes/status", get(api_dupes_status))
        .route("/api/dupes/cancel", post(api_dupes_cancel))
        .route("/api/treemap", post(api_treemap))
        .route("/api/treemap/status", get(api_treemap_status))
        .route("/api/treemap/cancel", post(api_treemap_cancel))
        .route("/api/cleanup", post(api_cleanup))
        .route("/api/cleanup/status", get(api_cleanup_status))
        .route("/api/cleanup/cancel", post(api_cleanup_cancel))
        .route("/api/trash", post(api_trash))
        .route("/api/restore", post(api_restore))
        .route("/api/reveal", post(api_reveal))
        .route("/api/open", post(api_open))
        .route("/api/empty-bin", post(api_empty_bin))
        .fallback(static_handler)
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .layer(middleware::from_fn(guard))
        .with_state(state)
}

async fn static_handler(uri: Uri) -> Response {
    static_files::serve(uri.path())
}

fn json_err(status: StatusCode, msg: impl Into<String>) -> Response {
    let msg = msg.into();
    (status, Json(json!({ "error": msg }))).into_response()
}

fn host_header(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_ascii_lowercase())
}

fn host_ok(headers: &HeaderMap) -> bool {
    let Some(host) = host_header(headers) else {
        return false;
    };
    let name = host.split(':').next().unwrap_or("");
    name == "127.0.0.1" || name == "localhost"
}

/// Hardened request gate:
/// - only localhost Host headers (DNS rebinding protection),
/// - only same-origin browser requests (Origin / Sec-Fetch-Site),
/// - every non-GET/HEAD call must carry `X-FileToss: 1`.
async fn guard(req: Request, next: Next) -> Response {
    let headers = req.headers();
    if !host_ok(headers) {
        return json_err(StatusCode::FORBIDDEN, "bad host");
    }

    if let Some(origin) = headers
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
    {
        let host = host_header(headers).unwrap_or_default();
        let expected = format!("http://{host}");
        if origin.to_ascii_lowercase() != expected {
            return json_err(StatusCode::FORBIDDEN, "forbidden");
        }
    }
    if let Some(site) = headers
        .get("sec-fetch-site")
        .and_then(|v| v.to_str().ok())
    {
        if site.eq_ignore_ascii_case("cross-site") {
            return json_err(StatusCode::FORBIDDEN, "forbidden");
        }
    }

    let method = req.method();
    if method != Method::GET && method != Method::HEAD {
        let token = headers
            .get("x-filetoss")
            .and_then(|v| v.to_str().ok());
        if token != Some("1") {
            return json_err(StatusCode::FORBIDDEN, "forbidden");
        }
    }

    let mut response = next.run(req).await;
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    response
}

fn parse_body<T: DeserializeOwned>(body: &[u8]) -> Result<T, String> {
    let slice = if body.iter().all(|b| b.is_ascii_whitespace()) {
        b"{}".as_slice()
    } else {
        body
    };
    serde_json::from_slice(slice).map_err(|_| "Invalid JSON body.".to_string())
}

#[derive(Deserialize)]
struct PathReq {
    #[serde(default)]
    path: String,
}

#[derive(Deserialize)]
struct TrashReq {
    #[serde(default)]
    path: String,
}

#[derive(Deserialize)]
struct DupReq {
    #[serde(default)]
    path: String,
    #[serde(default, rename = "minSize")]
    min_size: u64,
}

// ---------------------------------------------------------------- GET handlers

async fn api_info(State(_state): State<AppState>) -> Response {
    match tokio::task::spawn_blocking(move || {
        let drives = shell::drives();
        let spots = shell::quick_spots();
        let bin = shell::recycle_bin_info();
        let home = shell::home_string();
        json!({
            "drives": drives,
            "spots": spots,
            "bin": bin,
            "home": home,
            "platform": std::env::consts::OS,
            "version": env!("CARGO_PKG_VERSION"),
        })
    })
    .await
    {
        Ok(v) => Json(v).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, format!("Info failed: {e}")),
    }
}

async fn api_phones(
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let fresh = q
        .get("fresh")
        .is_some_and(|v| !v.is_empty() && v != "0");
    let max_age = if fresh {
        Duration::ZERO
    } else {
        Duration::from_secs(20)
    };
    let cache = state.phones.clone();
    match tokio::task::spawn_blocking(move || phone::list_phones(&cache, max_age)).await {
        Ok(phones) => Json(json!({ "phones": phones })).into_response(),
        Err(e) => json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Phone lookup failed: {e}"),
        ),
    }
}

async fn api_scan_status(State(state): State<AppState>) -> Response {
    let job = {
        let guard = state.scan.lock().unwrap_or_else(|e| e.into_inner());
        guard.clone()
    };
    let Some(job) = job else {
        return Json(json!({ "idle": true })).into_response();
    };
    let progress = job.progress();
    let mut value = serde_json::to_value(progress).unwrap_or_else(|_| json!({}));
    if let Some(result) = job.result() {
        if let Ok(rv) = serde_json::to_value(result) {
            value["result"] = rv;
        }
    }
    Json(value).into_response()
}

async fn api_peek(
    State(_state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = q.get("path").cloned().unwrap_or_default();
    if safety::is_phone_path(&path) {
        let result = tokio::task::spawn_blocking(move || phone::peek(&path)).await;
        return match result {
            Ok(v) => Json(v).into_response(),
            Err(e) => Json(json!({"kind": "error", "error": e.to_string()})).into_response(),
        };
    }
    match tokio::task::spawn_blocking(move || peek::peek(&path)).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => Json(json!({"kind": "error", "error": e.to_string()})).into_response(),
    }
}

enum ByteRange {
    Full,
    Partial { start: u64, end: u64 },
    Unsatisfiable,
}

fn parse_range(header_value: &str, size: u64) -> ByteRange {
    let Some(spec) = header_value
        .trim()
        .strip_prefix("bytes=")
        .or_else(|| header_value.trim().strip_prefix("BYTES="))
    else {
        return ByteRange::Full;
    };
    let first = spec.split(',').next().unwrap_or("").trim();
    let Some((left, right)) = first.split_once('-') else {
        return ByteRange::Full;
    };
    let left = left.trim();
    let right = right.trim();

    if left.is_empty() {
        let Ok(suffix) = right.parse::<u64>() else {
            return ByteRange::Full;
        };
        if suffix == 0 || size == 0 {
            return ByteRange::Unsatisfiable;
        }
        let start = size.saturating_sub(suffix);
        return ByteRange::Partial {
            start,
            end: size - 1,
        };
    }

    let Ok(start) = left.parse::<u64>() else {
        return ByteRange::Full;
    };
    if size == 0 || start >= size {
        return ByteRange::Unsatisfiable;
    }
    let end = if right.is_empty() {
        size - 1
    } else {
        match right.parse::<u64>() {
            Ok(v) => v.min(size - 1),
            Err(_) => return ByteRange::Full,
        }
    };
    if start > end {
        return ByteRange::Unsatisfiable;
    }
    ByteRange::Partial { start, end }
}

fn range_headers(
    size: u64,
    range_header: Option<&str>,
) -> Result<(StatusCode, Option<String>, u64, u64), ()> {
    let parsed = range_header
        .map(|h| parse_range(h, size))
        .unwrap_or(ByteRange::Full);
    match parsed {
        ByteRange::Full => Ok((StatusCode::OK, None, 0, size)),
        ByteRange::Partial { start, end } => Ok((
            StatusCode::PARTIAL_CONTENT,
            Some(format!("bytes {start}-{end}/{size}")),
            start,
            end - start + 1,
        )),
        ByteRange::Unsatisfiable => Err(()),
    }
}

fn range_not_satisfiable(size: u64) -> Response {
    Response::builder()
        .status(StatusCode::RANGE_NOT_SATISFIABLE)
        .header(header::CONTENT_RANGE, format!("bytes */{size}"))
        .header(header::CONTENT_LENGTH, "0")
        .body(Body::empty())
        .unwrap_or_else(|_| StatusCode::RANGE_NOT_SATISFIABLE.into_response())
}

fn stream_response(
    status: StatusCode,
    content_range: Option<String>,
    content_type: &'static str,
    length: u64,
    body: Body,
) -> Response {
    let mut builder = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, length.to_string());
    if let Some(cr) = content_range {
        builder = builder.header(header::CONTENT_RANGE, cr);
    }
    builder.body(body).unwrap_or_else(|_| {
        json_err(StatusCode::INTERNAL_SERVER_ERROR, "Couldn't stream the file.")
    })
}

async fn api_file(
    State(_state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    let path = q.get("path").cloned().unwrap_or_default();
    if path.trim().is_empty() {
        return json_err(StatusCode::NOT_FOUND, "not found");
    }
    let range_header = headers
        .get(header::RANGE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);

    if safety::is_phone_path(&path) {
        return phone_file(path, range_header).await;
    }

    let abs = absolute_clean(Path::new(&path));
    let meta = match tokio::fs::metadata(&abs).await {
        Ok(m) => m,
        Err(_) => return json_err(StatusCode::NOT_FOUND, "not found"),
    };
    if !meta.is_file() {
        return json_err(StatusCode::NOT_FOUND, "not found");
    }
    let size = meta.len();
    let ctype = mime::from_path(&abs);

    let (status, content_range, start, length) =
        match range_headers(size, range_header.as_deref()) {
            Ok(v) => v,
            Err(()) => return range_not_satisfiable(size),
        };

    let mut file = match tokio::fs::File::open(&abs).await {
        Ok(f) => f,
        Err(_) => return json_err(StatusCode::NOT_FOUND, "not found"),
    };
    if start > 0 {
        if file.seek(io::SeekFrom::Start(start)).await.is_err() {
            return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Couldn't read the file.");
        }
    }
    let stream = tokio_util::io::ReaderStream::with_capacity(file.take(length), 128 * 1024);
    stream_response(status, content_range, ctype, length, Body::from_stream(stream))
}

async fn phone_file(path: String, range_header: Option<String>) -> Response {
    let p = path.clone();
    let stat = match tokio::task::spawn_blocking(move || phone::stat(&p)).await {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => return json_err(StatusCode::NOT_FOUND, e),
        Err(e) => {
            return json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Phone task failed: {e}"),
            )
        }
    };
    if stat.is_dir {
        return json_err(StatusCode::NOT_FOUND, "not found");
    }
    let size = stat.size;
    let ctype = mime::from_path(Path::new(&path));
    let (status, content_range, start, length) =
        match range_headers(size, range_header.as_deref()) {
            Ok(v) => v,
            Err(()) => return range_not_satisfiable(size),
        };

    let (tx, rx) = tokio::sync::mpsc::channel::<Result<axum::body::Bytes, io::Error>>(8);
    if length > 0 {
        phone::stream_range(&path, start, length, tx);
    }
    stream_response(
        status,
        content_range,
        ctype,
        length,
        Body::from_stream(ReceiverStream::new(rx)),
    )
}

// ---------------------------------------------------------------- POST handlers

async fn api_scan(State(state): State<AppState>, body: axum::body::Bytes) -> Response {
    let req: PathReq = match parse_body(&body) {
        Ok(r) => r,
        Err(e) => return json_err(StatusCode::BAD_REQUEST, e),
    };
    let path = req.path;

    if safety::is_phone_path(&path) {
        let phone_job = Arc::new(PhoneScanJob::new(&path));
        let runner = phone_job.clone();
        let job: Arc<dyn ScanJob> = phone_job;
        {
            let mut guard = state.scan.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(old) = guard.as_ref() {
                if !old.is_done() {
                    old.cancel();
                }
            }
            *guard = Some(job);
        }
        if let Err(e) = std::thread::Builder::new()
            .name("filetoss-phone-scan".to_string())
            .spawn(move || runner.run())
        {
            let mut guard = state.scan.lock().unwrap_or_else(|e| e.into_inner());
            *guard = None;
            return json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Couldn't start scan: {e}"),
            );
        }
        return Json(json!({"ok": true})).into_response();
    }

    if path.trim().is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "That folder doesn't exist.");
    }
    let abs = absolute_clean(Path::new(&path));
    let is_dir = std::fs::metadata(&abs).map(|m| m.is_dir()).unwrap_or(false);
    if !is_dir {
        return json_err(StatusCode::BAD_REQUEST, "That folder doesn't exist.");
    }
    let root = abs.to_string_lossy().into_owned();
    let local = Arc::new(LocalScanJob::new(root));
    let runner = local.clone();
    let job: Arc<dyn ScanJob> = local;
    {
        let mut guard = state.scan.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old) = guard.as_ref() {
            if !old.is_done() {
                old.cancel();
            }
        }
        *guard = Some(job);
    }
    if let Err(e) = std::thread::Builder::new()
        .name("filetoss-scan".to_string())
        .spawn(move || runner.run())
    {
        let mut guard = state.scan.lock().unwrap_or_else(|e| e.into_inner());
        *guard = None;
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Couldn't start scan: {e}"),
        );
    }
    Json(json!({"ok": true})).into_response()
}

async fn api_scan_cancel(State(state): State<AppState>) -> Response {
    let job = {
        let guard = state.scan.lock().unwrap_or_else(|e| e.into_inner());
        guard.clone()
    };
    if let Some(job) = job {
        job.cancel();
    }
    Json(json!({"ok": true})).into_response()
}

async fn api_dupes(State(state): State<AppState>, body: axum::body::Bytes) -> Response {
    let req: DupReq = match parse_body(&body) {
        Ok(r) => r,
        Err(e) => return json_err(StatusCode::BAD_REQUEST, e),
    };
    let path = req.path;
    if safety::is_phone_path(&path) {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Duplicate search works on folders on this PC.",
        );
    }
    if path.trim().is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "That folder doesn't exist.");
    }
    let abs = absolute_clean(Path::new(&path));
    let is_dir = std::fs::metadata(&abs).map(|m| m.is_dir()).unwrap_or(false);
    if !is_dir {
        return json_err(StatusCode::BAD_REQUEST, "That folder doesn't exist.");
    }
    let root = abs.to_string_lossy().into_owned();
    let min_size = if req.min_size == 0 {
        1024
    } else {
        req.min_size.min(100 * 1024 * 1024)
    };
    let job = Arc::new(DupJob::new(root, min_size));
    let runner = job.clone();
    {
        let mut guard = state.dupes.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old) = guard.as_ref() {
            if !old.is_done() {
                old.cancel();
            }
        }
        *guard = Some(job);
    }
    if let Err(e) = std::thread::Builder::new()
        .name("filetoss-dupes".to_string())
        .spawn(move || runner.run())
    {
        let mut guard = state.dupes.lock().unwrap_or_else(|e| e.into_inner());
        *guard = None;
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Couldn't start scan: {e}"),
        );
    }
    Json(json!({"ok": true})).into_response()
}

async fn api_dupes_status(State(state): State<AppState>) -> Response {
    let job = {
        let guard = state.dupes.lock().unwrap_or_else(|e| e.into_inner());
        guard.clone()
    };
    let Some(job) = job else {
        return Json(json!({"idle": true})).into_response();
    };
    let progress = job.progress();
    let mut value = serde_json::to_value(progress).unwrap_or_else(|_| json!({}));
    if let Some(result) = job.result() {
        if let Ok(rv) = serde_json::to_value(result) {
            value["result"] = rv;
        }
    }
    Json(value).into_response()
}

async fn api_dupes_cancel(State(state): State<AppState>) -> Response {
    let job = {
        let guard = state.dupes.lock().unwrap_or_else(|e| e.into_inner());
        guard.clone()
    };
    if let Some(job) = job {
        job.cancel();
    }
    Json(json!({"ok": true})).into_response()
}

async fn api_treemap(State(state): State<AppState>, body: axum::body::Bytes) -> Response {
    let req: PathReq = match parse_body(&body) {
        Ok(r) => r,
        Err(e) => return json_err(StatusCode::BAD_REQUEST, e),
    };
    let path = req.path;
    if safety::is_phone_path(&path) {
        return json_err(
            StatusCode::BAD_REQUEST,
            "The storage map works on folders on this PC.",
        );
    }
    if path.trim().is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "That folder doesn't exist.");
    }
    let abs = absolute_clean(Path::new(&path));
    let is_dir = std::fs::metadata(&abs).map(|m| m.is_dir()).unwrap_or(false);
    if !is_dir {
        return json_err(StatusCode::BAD_REQUEST, "That folder doesn't exist.");
    }
    let root = abs.to_string_lossy().into_owned();
    let job = Arc::new(TreemapJob::new(root));
    let runner = job.clone();
    {
        let mut guard = state.map.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old) = guard.as_ref() {
            if !old.is_done() {
                old.cancel();
            }
        }
        *guard = Some(job);
    }
    if let Err(e) = std::thread::Builder::new()
        .name("filetoss-treemap".to_string())
        .spawn(move || runner.run())
    {
        let mut guard = state.map.lock().unwrap_or_else(|e| e.into_inner());
        *guard = None;
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Couldn't start scan: {e}"),
        );
    }
    Json(json!({"ok": true})).into_response()
}

async fn api_treemap_status(State(state): State<AppState>) -> Response {
    let job = {
        let guard = state.map.lock().unwrap_or_else(|e| e.into_inner());
        guard.clone()
    };
    let Some(job) = job else {
        return Json(json!({"idle": true})).into_response();
    };
    let progress = job.progress();
    let mut value = serde_json::to_value(progress).unwrap_or_else(|_| json!({}));
    if let Some(result) = job.result() {
        if let Ok(rv) = serde_json::to_value(result) {
            value["result"] = rv;
        }
    }
    Json(value).into_response()
}

async fn api_treemap_cancel(State(state): State<AppState>) -> Response {
    let job = {
        let guard = state.map.lock().unwrap_or_else(|e| e.into_inner());
        guard.clone()
    };
    if let Some(job) = job {
        job.cancel();
    }
    Json(json!({"ok": true})).into_response()
}

async fn api_cleanup(State(state): State<AppState>) -> Response {
    let job = Arc::new(CleanupJob::new());
    let runner = job.clone();
    {
        let mut guard = state.cleanup.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old) = guard.as_ref() {
            if !old.is_done() {
                old.cancel();
            }
        }
        *guard = Some(job);
    }
    if let Err(e) = std::thread::Builder::new()
        .name("filetoss-cleanup".to_string())
        .spawn(move || runner.run())
    {
        let mut guard = state.cleanup.lock().unwrap_or_else(|e| e.into_inner());
        *guard = None;
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Couldn't start scan: {e}"),
        );
    }
    Json(json!({"ok": true})).into_response()
}

async fn api_cleanup_status(State(state): State<AppState>) -> Response {
    let job = {
        let guard = state.cleanup.lock().unwrap_or_else(|e| e.into_inner());
        guard.clone()
    };
    let Some(job) = job else {
        return Json(json!({"idle": true})).into_response();
    };
    let progress = job.progress();
    let mut value = serde_json::to_value(progress).unwrap_or_else(|_| json!({}));
    if let Some(result) = job.result() {
        if let Ok(rv) = serde_json::to_value(result) {
            value["result"] = rv;
        }
    }
    Json(value).into_response()
}

async fn api_cleanup_cancel(State(state): State<AppState>) -> Response {
    let job = {
        let guard = state.cleanup.lock().unwrap_or_else(|e| e.into_inner());
        guard.clone()
    };
    if let Some(job) = job {
        job.cancel();
    }
    Json(json!({"ok": true})).into_response()
}

async fn api_trash(State(state): State<AppState>, body: axum::body::Bytes) -> Response {
    let req: TrashReq = match parse_body(&body) {
        Ok(r) => r,
        Err(e) => return json_err(StatusCode::BAD_REQUEST, e),
    };
    let path = req.path;

    if safety::is_phone_path(&path) {
        let Some(reason) = phone::protection_reason(&path) else {
            let cache = state.phones.clone();
            let scan = state.scan.clone();
            let p = path.clone();
            let outcome = tokio::task::spawn_blocking(move || -> Result<Value, (StatusCode, String)> {
                if let Err(e) = phone::delete(&p) {
                    let status = if e.contains("not found on the phone") {
                        StatusCode::NOT_FOUND
                    } else {
                        StatusCode::INTERNAL_SERVER_ERROR
                    };
                    let msg = if status == StatusCode::NOT_FOUND {
                        "Already gone.".to_string()
                    } else {
                        e
                    };
                    return Err((status, msg));
                }
                {
                    let guard = scan.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(job) = guard.as_ref() {
                        job.forget(&p);
                    }
                }
                let bin = shell::recycle_bin_info();
                let drives = shell::drives();
                let phones = phone::list_phones(&cache, Duration::ZERO);
                Ok(json!({
                    "ok": true,
                    "bin": bin,
                    "drives": drives,
                    "phones": phones,
                }))
            })
            .await;
            return match outcome {
                Ok(Ok(v)) => Json(v).into_response(),
                Ok(Err((status, msg))) => json_err(status, msg),
                Err(e) => json_err(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Phone delete failed: {e}"),
                ),
            };
        };
        return json_err(StatusCode::BAD_REQUEST, reason);
    }

    let abs = absolute_clean(Path::new(&path));
    let display = abs.to_string_lossy().into_owned();
    if let Some(reason) = safety::protection_reason(&display) {
        return json_err(StatusCode::BAD_REQUEST, reason);
    }
    if std::fs::symlink_metadata(&abs).is_err() {
        return json_err(StatusCode::NOT_FOUND, "Already gone.");
    }

    let outcome = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        let mut last_error = String::new();
        for attempt in 0..3 {
            match shell::send_to_recycle_bin(&abs) {
                Ok(()) => {
                    let bin = shell::recycle_bin_info();
                    let drives = shell::drives();
                    return Ok(json!({
                        "ok": true,
                        "bin": bin,
                        "drives": drives,
                    }));
                }
                Err(e) => {
                    let cancelled = e.contains("Cancelled");
                    last_error = e;
                    if attempt == 2 || cancelled {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(800));
                }
            }
        }
        Err(last_error)
    })
    .await;

    match outcome {
        Ok(Ok(v)) => Json(v).into_response(),
        Ok(Err(e)) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Delete failed: {e}"),
        ),
    }
}

async fn api_restore(State(_state): State<AppState>, body: axum::body::Bytes) -> Response {
    let req: TrashReq = match parse_body(&body) {
        Ok(r) => r,
        Err(e) => return json_err(StatusCode::BAD_REQUEST, e),
    };
    let path = req.path;
    if safety::is_phone_path(&path) {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Files deleted from a phone can't be restored.",
        );
    }
    if path.trim().is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "That folder doesn't exist.");
    }
    let abs = absolute_clean(Path::new(&path));
    let outcome = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        shell::restore_from_recycle_bin(&abs)?;
        let bin = shell::recycle_bin_info();
        let drives = shell::drives();
        Ok(json!({"ok": true, "bin": bin, "drives": drives}))
    })
    .await;
    match outcome {
        Ok(Ok(v)) => Json(v).into_response(),
        Ok(Err(e)) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Restore failed: {e}"),
        ),
    }
}

async fn api_reveal(State(_state): State<AppState>, body: axum::body::Bytes) -> Response {
    let req: PathReq = match parse_body(&body) {
        Ok(r) => r,
        Err(e) => return json_err(StatusCode::BAD_REQUEST, e),
    };
    let path = req.path;
    if safety::is_phone_path(&path) {
        let outcome = tokio::task::spawn_blocking(move || phone::reveal_target(&path)).await;
        return match outcome {
            Ok(Ok(target)) => {
                shell::reveal_target(&target);
                Json(json!({"ok": true})).into_response()
            }
            Ok(Err(e)) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e),
            Err(e) => json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Phone task failed: {e}"),
            ),
        };
    }
    let abs = absolute_clean(Path::new(&path));
    if abs.exists() {
        shell::reveal_local(&abs);
    }
    Json(json!({"ok": true})).into_response()
}

async fn api_open(State(_state): State<AppState>, body: axum::body::Bytes) -> Response {
    let req: PathReq = match parse_body(&body) {
        Ok(r) => r,
        Err(e) => return json_err(StatusCode::BAD_REQUEST, e),
    };
    let path = req.path;
    if safety::is_phone_path(&path) {
        let outcome = tokio::task::spawn_blocking(move || phone::copy_local(&path)).await;
        return match outcome {
            Ok(Ok(dest)) => match shell::open_local(&dest) {
                Ok(()) => Json(json!({"ok": true})).into_response(),
                Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e),
            },
            Ok(Err(e)) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e),
            Err(e) => json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Phone task failed: {e}"),
            ),
        };
    }
    let abs = absolute_clean(Path::new(&path));
    if abs.exists() {
        if let Err(e) = shell::open_local(&abs) {
            return json_err(StatusCode::INTERNAL_SERVER_ERROR, e);
        }
    }
    Json(json!({"ok": true})).into_response()
}

async fn api_empty_bin(State(_state): State<AppState>) -> Response {
    match tokio::task::spawn_blocking(|| -> Result<Value, String> {
        shell::empty_recycle_bin()?;
        let bin = shell::recycle_bin_info();
        let drives = shell::drives();
        Ok(json!({"ok": true, "bin": bin, "drives": drives}))
    })
    .await
    {
        Ok(Ok(v)) => Json(v).into_response(),
        Ok(Err(e)) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Empty bin failed: {e}"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_parsing() {
        let full = |s: u64, h: Option<&str>| match range_headers(s, h) {
            Ok((status, cr, start, len)) => (status.as_u16(), cr, start, len),
            Err(()) => (416, None, 0, 0),
        };
        assert_eq!(full(100, None), (200, None, 0, 100));
        assert_eq!(
            full(100, Some("bytes=10-19")),
            (206, Some("bytes 10-19/100".to_string()), 10, 10)
        );
        assert_eq!(
            full(100, Some("bytes=90-")),
            (206, Some("bytes 90-99/100".to_string()), 90, 10)
        );
        assert_eq!(
            full(100, Some("bytes=-10")),
            (206, Some("bytes 90-99/100".to_string()), 90, 10)
        );
        assert_eq!(
            full(100, Some("bytes=0-999")),
            (206, Some("bytes 0-99/100".to_string()), 0, 100)
        );
        assert_eq!(full(100, Some("bytes=100-200")).0, 416);
        assert_eq!(full(0, Some("bytes=0-")).0, 416);
        assert_eq!(full(0, None), (200, None, 0, 0));
        assert_eq!(full(100, Some("bytes=5-2")).0, 416);
        assert_eq!(full(100, Some("units=0-5")), (200, None, 0, 100));
    }
}
