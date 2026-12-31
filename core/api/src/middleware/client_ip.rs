// core/api/src/middleware/client_ip.rs
//
// The caller's real network address (A-67).
//
// The rate limiter, the IP blocklist, sign-in velocity and the session log all read the first X-Forwarded-For entry,
// which the client writes itself: anyone could pick a fresh rate-limit bucket or get someone else's address blocked.
// This layer runs before all of them and replaces the header with one address that can be trusted.
//
// TRUSTED_PROXY_HOPS is how many proxies of ours sit in front of the gateway. Each appends the address it saw, so the
// client is that many entries from the right (nginx alone: 1; a Google load balancer adds two entries: 2). With 0,
// the default, the header is ignored and the TCP peer is used.

use std::net::{IpAddr, SocketAddr};
use std::sync::OnceLock;

use axum::{
    extract::{ConnectInfo, Request},
    http::{HeaderMap, HeaderValue},
    middleware::Next,
    response::Response,
};

const FORWARDED: &str = "x-forwarded-for";

fn trusted_hops() -> usize {
    static HOPS: OnceLock<usize> = OnceLock::new();
    *HOPS.get_or_init(|| std::env::var("TRUSTED_PROXY_HOPS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0))
}

/// The client's address: `hops` entries from the right of every X-Forwarded-For value taken together, else the peer.
fn resolve(headers: &HeaderMap, peer: Option<IpAddr>, hops: usize) -> Option<IpAddr> {
    if hops == 0 {
        return peer;
    }
    let entries: Vec<&str> = headers
        .get_all(FORWARDED)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .map(str::trim)
        .collect();
    entries
        .len()
        .checked_sub(hops)
        .and_then(|i| entries.get(i))
        .and_then(|s| s.parse().ok())
        .or(peer)
}

pub async fn client_ip_middleware(mut req: Request, next: Next) -> Response {
    let peer = req.extensions().get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip());
    let ip = resolve(req.headers(), peer, trusted_hops());
    let headers = req.headers_mut();
    headers.remove(FORWARDED);
    if let Some(value) = ip.and_then(|ip| HeaderValue::from_str(&ip.to_canonical().to_string()).ok()) {
        headers.insert(FORWARDED, value);
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(values: &[&'static str]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for v in values {
            h.append(FORWARDED, HeaderValue::from_static(v));
        }
        h
    }

    fn ip(s: &str) -> Option<IpAddr> {
        s.parse().ok()
    }

    #[test]
    fn without_a_trusted_proxy_the_header_is_ignored() {
        assert_eq!(resolve(&headers(&["1.2.3.4"]), ip("10.0.0.9"), 0), ip("10.0.0.9"));
    }

    #[test]
    fn a_client_cannot_choose_its_address_behind_a_proxy() {
        let h = headers(&["6.6.6.6, 41.90.1.1"]);
        assert_eq!(resolve(&h, ip("10.0.0.9"), 1), ip("41.90.1.1"));
        let split = headers(&["6.6.6.6", "41.90.1.1"]);
        assert_eq!(resolve(&split, ip("10.0.0.9"), 1), ip("41.90.1.1"));
        let two = headers(&["6.6.6.6, 41.90.1.1, 35.0.0.1"]);
        assert_eq!(resolve(&two, ip("10.0.0.9"), 2), ip("41.90.1.1"));
    }

    #[test]
    fn a_missing_or_unreadable_entry_falls_back_to_the_peer() {
        assert_eq!(resolve(&headers(&[]), ip("10.0.0.9"), 1), ip("10.0.0.9"));
        assert_eq!(resolve(&headers(&["not-an-ip"]), ip("10.0.0.9"), 1), ip("10.0.0.9"));
    }
}
