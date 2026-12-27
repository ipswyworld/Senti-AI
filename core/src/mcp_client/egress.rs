// core/src/mcp_client/egress.rs
//
// Every request to a customer-supplied MCP address goes through `client_for`. The address is the customer's choice, so
// without this the gateway would fetch internal services or the cloud metadata address on their behalf (SSRF).
//   * https only, no credentials in the URL;
//   * the name is resolved here, refused if ANY address is not public, and the request is pinned to those addresses,
//     so a second DNS answer cannot redirect it;
//   * redirects and proxies are off, since both would choose a new destination after the check.
// MCP_INTERNAL_HOSTS (comma-separated host names) lists our own MCP servers, which may be private and plain http.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

fn public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_multicast()
        || ip.is_broadcast()
        || ip.is_documentation()
        || a == 0
        || a >= 240
        || (a == 100 && (64..128).contains(&b))      // carrier NAT
        || (a == 192 && b == 0 && c == 0)            // protocol assignments
        || (a == 198 && (b == 18 || b == 19)))       // benchmarking
}

fn public_v6(ip: Ipv6Addr) -> bool {
    let s = ip.segments();
    // Forms that carry an IPv4 address are judged by that address.
    if let Some(v4) = ip.to_ipv4_mapped() {
        return public_v4(v4);
    }
    if s[0] == 0x0064 && s[1] == 0xff9b {
        return s[2..6] == [0, 0, 0, 0] && public_v4(Ipv4Addr::from(((s[6] as u32) << 16) | s[7] as u32));
    }
    if s[0] == 0x2002 {
        return public_v4(Ipv4Addr::from(((s[1] as u32) << 16) | s[2] as u32));
    }
    // Only global unicast (2000::/3) is public; that leaves out loopback, link-local, unique-local and multicast.
    s[0] & 0xe000 == 0x2000 && !(s[0] == 0x2001 && (s[1] == 0 || s[1] == 0x0db8))
}

pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => public_v4(v4),
        IpAddr::V6(v6) => public_v6(v6),
    }
}

fn is_internal_host(host: &str) -> bool {
    std::env::var("MCP_INTERNAL_HOSTS")
        .map(|v| v.split(',').any(|h| h.trim().eq_ignore_ascii_case(host)))
        .unwrap_or(false)
}

/// The host and port, or why this address may not be used. Does not touch the network.
fn check_url(raw: &str) -> Result<(String, u16, bool), String> {
    let url = reqwest::Url::parse(raw).map_err(|_| "the server address is not a valid URL".to_string())?;
    let host = url.host_str().ok_or("the server address has no host")?
        .trim_start_matches('[').trim_end_matches(']').to_string();
    let internal = is_internal_host(&host);
    if url.scheme() != "https" && !(internal && url.scheme() == "http") {
        return Err("the server address must use https".to_string());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("the server address must not contain a username or password".to_string());
    }
    let port = url.port_or_known_default().ok_or("the server address has no port")?;
    Ok((host, port, internal))
}

/// A client that can only reach the public addresses `raw` resolves to right now.
pub async fn client_for(raw: &str, timeout: Duration) -> Result<reqwest::Client, String> {
    let (host, port, internal) = check_url(raw)?;
    let addrs: Vec<SocketAddr> = tokio::time::timeout(Duration::from_secs(5), tokio::net::lookup_host((host.as_str(), port)))
        .await
        .map_err(|_| format!("{host} could not be resolved in time"))?
        .map_err(|_| format!("{host} could not be resolved"))?
        .collect();
    if addrs.is_empty() {
        return Err(format!("{host} could not be resolved"));
    }
    if !internal && addrs.iter().any(|a| !is_public(a.ip())) {
        return Err(format!("{host} is not a public address"));
    }
    reqwest::Client::builder()
        .timeout(timeout)
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .resolve_to_addrs(&host, &addrs)
        .build()
        .map_err(|e| format!("failed to build HTTP client: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_addresses_are_not_public_in_any_spelling() {
        for ip in [
            "127.0.0.1", "10.1.2.3", "172.16.0.1", "192.168.1.1", "169.254.169.254", "100.64.0.1", "0.0.0.0",
            "::1", "::", "fe80::1", "fd00::1", "ff02::1", "::ffff:169.254.169.254", "64:ff9b::a9fe:a9fe", "2002:7f00:1::",
        ] {
            assert!(!is_public(ip.parse().expect("ip")), "{ip} must be refused");
        }
        for ip in ["8.8.8.8", "1.1.1.1", "2606:4700:4700::1111"] {
            assert!(is_public(ip.parse().expect("ip")), "{ip} is public");
        }
    }

    #[tokio::test]
    async fn unsafe_addresses_are_refused_before_any_request() {
        let t = Duration::from_secs(1);
        for url in [
            "http://example.com/mcp", "file:///etc/passwd", "https://user:pw@example.com/", "not a url",
            "https://127.0.0.1/", "https://169.254.169.254/latest/meta-data", "https://[::1]/", "https://2130706433/",
        ] {
            assert!(client_for(url, t).await.is_err(), "{url} must be refused");
        }
    }
}
