//! Stripe webhook signature verification (SPEC-018): HMAC-SHA256 over
//! `{timestamp}.{payload}` with a 5-minute tolerance, exactly as Stripe
//! signs. Verification happens before any state change.

use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Verify signature.
pub fn verify_signature(payload: &str, signature_header: &str, secret: &str, now_unix: i64) -> Result<(), String> {
    let mut timestamp: Option<i64> = None;
    let mut signatures = Vec::new();

    for part in signature_header.split(',') {
        let (key, value) = part.trim().split_once('=').ok_or("Malformed Stripe-Signature header")?;
        match key {
            "t" => timestamp = value.parse().ok(),
            "v1" => signatures.push(value.to_string()),
            _ => {}
        }
    }

    let timestamp = timestamp.ok_or("Missing timestamp in Stripe-Signature")?;
    if (now_unix - timestamp).abs() > 300 {
        return Err("Webhook timestamp outside tolerance (possible replay)".to_string());
    }

    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).map_err(|_| "Invalid webhook secret".to_string())?;
    mac.update(format!("{timestamp}.{payload}").as_bytes());
    let expected = hex::encode(mac.finalize().into_bytes());

    // Constant-shape comparison over the hex encodings.
    let matched = signatures.iter().any(|candidate| {
        candidate.len() == expected.len()
            && candidate
                .bytes()
                .zip(expected.bytes())
                .fold(0u8, |acc, (a, b)| acc | (a ^ b))
                == 0
    });

    if matched {
        Ok(())
    } else {
        Err("Invalid webhook signature".to_string())
    }
}
