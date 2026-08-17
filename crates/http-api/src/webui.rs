use std::borrow::Cow;

use axum::{
    body::Body,
    extract::Path,
    http::{
        HeaderMap, Method, StatusCode,
        header::{self, HeaderValue},
    },
    response::{IntoResponse, Response},
};
use rust_embed::RustEmbed;

const INDEX_CACHE_CONTROL: &str = "no-cache";
const ASSET_CACHE_CONTROL: &str = "public, max-age=31536000, immutable";

#[derive(RustEmbed)]
#[folder = "$CARGO_MANIFEST_DIR/../../web/dist"]
struct WebAssets;

/// Serve the SPA shell (`index.html`) at `/`.
pub async fn index() -> Response {
    spa_response()
}

/// Serve a static asset (`assets/*`) from the embedded build output.
pub async fn assets(Path(path): Path<String>) -> Response {
    let key = format!("assets/{path}");
    match WebAssets::get(&key) {
        Some(file) => embedded_response(&key, file.data, ASSET_CACHE_CONTROL),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Router fallback: HTML navigation requests get the SPA shell so client-side
/// routes survive a hard refresh; everything else keeps the 404 behaviour.
pub async fn spa_fallback(method: Method, headers: HeaderMap) -> Response {
    if (method == Method::GET || method == Method::HEAD) && accepts_html(&headers) {
        return spa_response();
    }
    StatusCode::NOT_FOUND.into_response()
}

/// True when the `Accept` header advertises HTML (browser navigation).
pub(crate) fn accepts_html(headers: &HeaderMap) -> bool {
    headers
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.contains("text/html"))
}

pub(crate) fn spa_response() -> Response {
    match WebAssets::get("index.html") {
        Some(file) => embedded_response("index.html", file.data, INDEX_CACHE_CONTROL),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

fn embedded_response(key: &str, data: Cow<'static, [u8]>, cache_control: &'static str) -> Response {
    let builder = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type_for(key))
        .header(
            header::CACHE_CONTROL,
            HeaderValue::from_static(cache_control),
        );
    builder
        .body(Body::from(data.into_owned()))
        .expect("valid static response")
}

fn content_type_for(path: &str) -> &'static str {
    let ext = path.rsplit('.').next().unwrap_or("");
    match ext {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "map" => "application/json",
        _ => "application/octet-stream",
    }
}
