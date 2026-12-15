//! Static UI assets embedded into the executable at compile time.
//!
//! The asset set is tiny and fixed, so an explicit `include_bytes!` table is
//! faster and lighter than scanning a directory at runtime.

use axum::body::Body;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::mime;

macro_rules! asset {
    ($route:literal, $path:literal, $mime:expr) => {
        ($route, include_bytes!(concat!("../static/", $path)), $mime)
    };
}

const ASSETS: &[(&str, &[u8], &str)] = &[
    ("/", include_bytes!("../static/index.html"), mime::HTML),
    ("/index.html", include_bytes!("../static/index.html"), mime::HTML),
    ("/app.css", include_bytes!("../static/app.css"), mime::CSS),
    ("/app.js", include_bytes!("../static/app.js"), mime::JS),
    ("/favicon.ico", include_bytes!("../static/favicon.ico"), mime::ICO),
    ("/fonts/fonts.css", include_bytes!("../static/fonts/fonts.css"), mime::CSS),
    asset!("/fonts/BigShouldersDisplay-latin.woff2", "fonts/BigShouldersDisplay-latin.woff2", mime::WOFF2),
    asset!("/fonts/IBMPlexMono-400-latin.woff2", "fonts/IBMPlexMono-400-latin.woff2", mime::WOFF2),
    asset!("/fonts/IBMPlexMono-500-latin.woff2", "fonts/IBMPlexMono-500-latin.woff2", mime::WOFF2),
    asset!("/fonts/IBMPlexMono-600-latin.woff2", "fonts/IBMPlexMono-600-latin.woff2", mime::WOFF2),
    asset!("/fonts/IBMPlexSansCondensed-400-latin.woff2", "fonts/IBMPlexSansCondensed-400-latin.woff2", mime::WOFF2),
    asset!("/fonts/IBMPlexSansCondensed-500-latin.woff2", "fonts/IBMPlexSansCondensed-500-latin.woff2", mime::WOFF2),
    asset!("/fonts/IBMPlexSansCondensed-600-latin.woff2", "fonts/IBMPlexSansCondensed-600-latin.woff2", mime::WOFF2),
];

pub fn serve(route: &str) -> Response {
    for &(path, bytes, content_type) in ASSETS {
        if path == route {
            return (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, content_type),
                    (header::CACHE_CONTROL, "no-store"),
                ],
                Body::from(axum::body::Bytes::from_static(bytes)),
            )
                .into_response();
        }
    }
    // No SPA-style fallback: unknown paths and unsupported `/api/...` GETs
    // must stay 404.
    not_found()
}

fn not_found() -> Response {
    (
        StatusCode::NOT_FOUND,
        axum::Json(json!({"error": "not found"})),
    )
        .into_response()
}
