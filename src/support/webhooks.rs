//! Outgoing webhook safety and signing (SPEC-018).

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

/// Rejects destinations that would let a tenant URL reach internal
/// infrastructure (SSRF): non-HTTP(S) schemes, loopback, link-local
/// (incl. cloud metadata 169.254.169.254), private RFC1918 ranges,
/// `localhost` and `.local` names. DNS-rebinding after validation is a
/// documented residual risk until resolution-pinning exists.
pub fn validate_destination(url: &str) -> Result<(), String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or("Webhook URL must start with http:// or https://")?;

    let host_port = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host_port.rsplit('@').next().unwrap_or("");
    let host = host
        .trim_start_matches('[')
        .split(']')
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_lowercase();

    if host.is_empty() {
        return Err("Webhook URL has no host".to_string());
    }
    if host == "localhost" || host.ends_with(".local") || host == "metadata.google.internal" {
        return Err("Webhook destination is not allowed".to_string());
    }

    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        let blocked = match ip {
            std::net::IpAddr::V4(v4) => {
                v4.is_loopback()
                    || v4.is_private()
                    || v4.is_link_local()
                    || v4.is_unspecified()
                    || v4.octets()[0] == 169
            }
            std::net::IpAddr::V6(v6) => v6.is_loopback() || v6.is_unspecified(),
        };
        if blocked {
            return Err("Webhook destination is not allowed".to_string());
        }
    }

    Ok(())
}
