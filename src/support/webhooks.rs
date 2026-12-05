//! Outgoing webhook safety and signing (SPEC-018, SPEC-033 / KIT-01).

use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Signs `payload` as `t={unix},v1={hex}` material: the HMAC covers
/// `{timestamp}.{payload}` so receivers can reject stale replays.
pub fn sign(secret: &str, timestamp: i64, payload: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length");
    mac.update(format!("{timestamp}.{payload}").as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

fn is_blocked_ipv4(v4: std::net::Ipv4Addr) -> bool {
    let octets = v4.octets();
    v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_broadcast()
        || v4.is_multicast()
        // Shared carrier-grade NAT space (100.64.0.0/10) and link-local metadata range
        || (octets[0] == 100 && (octets[1] & 0b1100_0000) == 64)
        || (octets[0] == 169 && octets[1] == 254)
}

fn is_blocked_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v4) => is_blocked_ipv4(v4),
        std::net::IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_blocked_ipv4(mapped);
            }
            let seg = v6.segments();
            let is_ula = (seg[0] & 0xfe00) == 0xfc00;
            let is_link_local = (seg[0] & 0xffc0) == 0xfe80;
            v6.is_loopback() || v6.is_unspecified() || v6.is_multicast() || is_ula || is_link_local
        }
    }
}

/// Rejects destinations that would let a tenant URL reach internal
/// infrastructure (SSRF): non-HTTP(S) schemes, loopback, link-local
/// (incl. cloud metadata 169.254.169.254), private RFC1918/ULA/CGNAT ranges,
/// IPv4-mapped IPv6 addresses, `localhost`, `.local`, `.internal` names.
/// DNS-rebinding after validation remains documented until resolution-pinning
/// is supported by the HTTP client transport.
pub fn validate_destination(url: &str) -> Result<(), String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or("Webhook URL must start with http:// or https://")?;

    let host_port = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = host_port.rsplit('@').next().unwrap_or("");
    let host = if let Some(bracketed) = host_port.strip_prefix('[') {
        bracketed.split(']').next().unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    }
    .to_lowercase();

    if host.is_empty() {
        return Err("Webhook URL has no host".to_string());
    }
    if host == "localhost"
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host == "metadata.google.internal"
    {
        return Err("Webhook destination is not allowed".to_string());
    }

    if let Ok(ip) = host.parse::<std::net::IpAddr>()
        && is_blocked_ip(ip)
    {
        return Err("Webhook destination is not allowed".to_string());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_ipv6_ula_link_local_and_ipv4_mapped_ssrf() {
        assert!(validate_destination("http://[::1]/hook").is_err());
        assert!(validate_destination("http://[fc00::1]/hook").is_err());
        assert!(validate_destination("http://[fd12:3456::1]/hook").is_err());
        assert!(validate_destination("http://[fe80::1]/hook").is_err());
        assert!(validate_destination("http://[::ffff:127.0.0.1]/hook").is_err());
        assert!(validate_destination("http://[::ffff:169.254.169.254]/latest/meta-data").is_err());
        assert!(validate_destination("http://100.64.0.1/hook").is_err());
        assert!(validate_destination("https://hooks.example.com/nexus").is_ok());
    }
}
