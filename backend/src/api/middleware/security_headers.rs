// backend/src/api/middleware/security_headers.rs
// OWASP ASVS V14.4 — HTTP security headers on every response

use axum::{
    extract::Request,
    middleware::Next,
    response::Response,
};
use axum::http::HeaderValue;

pub async fn security_headers_middleware(req: Request, next: Next) -> Response {
    let mut response = next.run(req).await;
    let headers = response.headers_mut();

    headers.insert("X-Content-Type-Options",    HeaderValue::from_static("nosniff"));
    headers.insert("X-Frame-Options",           HeaderValue::from_static("DENY"));
    headers.insert("X-XSS-Protection",          HeaderValue::from_static("1; mode=block"));
    headers.insert("Referrer-Policy",           HeaderValue::from_static("strict-origin-when-cross-origin"));
    headers.insert("Permissions-Policy",        HeaderValue::from_static("geolocation=(), microphone=(), camera=()"));
    headers.insert(
        "Content-Security-Policy",
        HeaderValue::from_static(
            "default-src 'self'; \
             script-src 'self' 'unsafe-inline'; \
             style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; \
             font-src 'self' https://fonts.gstatic.com; \
             img-src 'self' data: https:; \
             connect-src 'self' wss:; \
             frame-ancestors 'none';"
        ),
    );
    headers.insert(
        "Strict-Transport-Security",
        HeaderValue::from_static("max-age=31536000; includeSubDomains; preload"),
    );
    headers.insert("Cache-Control",             HeaderValue::from_static("no-store"));
    headers.insert("Pragma",                    HeaderValue::from_static("no-cache"));

    // Remove server fingerprinting headers
    headers.remove("Server");
    headers.remove("X-Powered-By");

    response
}
