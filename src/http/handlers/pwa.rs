//! Progressive Web App (PWA) static shell handlers (SPEC-017 / FIND-008).
//!
//! Serves the Web App Manifest, Service Worker, and PNG icons with strict
//! MIME types and caching headers (`Cache-Control: no-cache` on `/sw.js` so
//! updates roll out promptly; immutable public caching on icons).

use laravel::prelude::*;

const MANIFEST_JSON: &str = include_str!("../../../public/manifest.webmanifest");
const SERVICE_WORKER_JS: &str = include_str!("../../../public/sw.js");
const ICON_192_PNG: &[u8] = include_bytes!("../../../public/icons/icon-192.png");
const ICON_512_PNG: &[u8] = include_bytes!("../../../public/icons/icon-512.png");

/// Serves `/manifest.webmanifest` with `application/manifest+json`.
pub async fn manifest() -> Response {
    let mut response = Response::new(MANIFEST_JSON.as_bytes().to_vec());
    response.headers_mut().insert(
        "content-type",
        "application/manifest+json; charset=utf-8"
            .parse()
            .expect("valid header"),
    );
    response
        .headers_mut()
        .insert("cache-control", "public, max-age=3600".parse().expect("valid header"));
    response
}

/// Serves `/sw.js` with `no-cache` so browsers always revalidate the worker.
pub async fn service_worker() -> Response {
    let mut response = Response::new(SERVICE_WORKER_JS.as_bytes().to_vec());
    response.headers_mut().insert(
        "content-type",
        "application/javascript; charset=utf-8".parse().expect("valid header"),
    );
    response
        .headers_mut()
        .insert("cache-control", "no-cache".parse().expect("valid header"));
    response
        .headers_mut()
        .insert("service-worker-allowed", "/".parse().expect("valid header"));
    response
}

/// Serves the 192x192 PNG installable app icon.
pub async fn icon_192() -> Response {
    png_response(ICON_192_PNG)
}

/// Serves the 512x512 PNG installable app icon.
pub async fn icon_512() -> Response {
    png_response(ICON_512_PNG)
}

fn png_response(bytes: &'static [u8]) -> Response {
    let mut response = Response::new(bytes.to_vec());
    response
        .headers_mut()
        .insert("content-type", "image/png".parse().expect("valid header"));
    response
        .headers_mut()
        .insert("cache-control", "public, max-age=86400".parse().expect("valid header"));
    response
}
