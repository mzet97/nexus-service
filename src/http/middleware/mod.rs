mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

/// Example middleware.
#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

/// Baseline security headers (SPEC-025 slice). The framework already
/// sends X-Frame-Options and X-Content-Type-Options; this adds CSP,
/// Referrer-Policy and Permissions-Policy without breaking Inertia/Vite.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;

    let headers = response.headers_mut();
    headers.insert(
        "content-security-policy",
        "default-src 'self'; img-src 'self' data: blob:; style-src 'self' 'unsafe-inline' https://fonts.bunny.net; font-src 'self' https://fonts.bunny.net; script-src 'self'; connect-src 'self'; worker-src 'self'; manifest-src 'self'"
            .parse()
            .unwrap(),
    );
    if !headers.contains_key("referrer-policy") {
        headers.insert("referrer-policy", "strict-origin-when-cross-origin".parse().unwrap());
    }
    headers.insert(
        "permissions-policy",
        "camera=(), microphone=(), geolocation=()".parse().unwrap(),
    );

    response
}
