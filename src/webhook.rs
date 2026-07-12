//! Webhook signature verification.
//!
//! This module is a standalone helper -- it does not need an
//! [`asher::Client`](crate::Client) instance. Use it to verify that an
//! inbound webhook POST really came from Asher before trusting its
//! contents.
//!
//! Asher signs webhook bodies with an `Asher-Signature` header shaped like
//! `t=1699999999,v1=<hex-hmac-sha256>`. Verification (Stripe's scheme):
//!
//! 1. Parse `t` and `v1` out of the header.
//! 2. Compute `HMAC-SHA256(secret, "{t}.{raw_body}")` over the *raw*
//!    request body bytes (not re-serialized JSON -- re-serialization can
//!    reorder/reformat fields and break the signature).
//! 3. Hex-decode `v1` and compare against the computed HMAC using a
//!    constant-time comparison.
//! 4. Reject the event if `t` is further than `tolerance` from the current
//!    time (replay protection).
//!
//! ```no_run
//! use std::time::Duration;
//!
//! # fn example(raw_body: &[u8], sig_header: &str, secret: &str) -> Result<(), asher::SignatureVerificationError> {
//! let event = asher::webhook::construct_event(
//!     raw_body,
//!     sig_header,
//!     secret,
//!     asher::webhook::DEFAULT_TOLERANCE,
//! )?;
//! println!("received event: {}", event.event_type);
//! # Ok(())
//! # }
//! ```

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::error::SignatureVerificationError;
use crate::types::Event;

type HmacSha256 = Hmac<Sha256>;

/// The default replay-protection window: 5 minutes.
pub const DEFAULT_TOLERANCE: Duration = Duration::from_secs(300);

/// Verify a webhook delivery's `Asher-Signature` header against the raw
/// request body, and return the parsed [`Event`] on success.
///
/// `payload` must be the *raw, unparsed* request body bytes -- if your web
/// framework's router deserializes JSON before your handler sees it (e.g.
/// axum's `Json<T>` extractor), switch to an extractor that gives you raw
/// bytes (`axum::body::Bytes`) for the webhook route specifically.
///
/// `tolerance` bounds how far `t` in the header may drift from the current
/// system time before the event is rejected as (possibly) replayed; pass
/// [`DEFAULT_TOLERANCE`] for Asher's default of 300 seconds.
pub fn construct_event(
    payload: &[u8],
    sig_header: &str,
    secret: &str,
    tolerance: Duration,
) -> Result<Event, SignatureVerificationError> {
    let (timestamp, signature_hex) = parse_signature_header(sig_header)?;

    let expected = hex::decode(&signature_hex).map_err(|_| {
        SignatureVerificationError::MalformedHeader(
            "'v1' component is not valid hex".to_string(),
        )
    })?;

    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .expect("HMAC-SHA256 accepts a key of any length");
    mac.update(timestamp.to_string().as_bytes());
    mac.update(b".");
    mac.update(payload);

    // `verify_slice` performs a constant-time comparison internally.
    mac.verify_slice(&expected)
        .map_err(|_| SignatureVerificationError::SignatureMismatch)?;

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    if (now - timestamp).unsigned_abs() > tolerance.as_secs() {
        return Err(SignatureVerificationError::TimestampOutsideTolerance {
            timestamp,
            now,
            tolerance,
        });
    }

    serde_json::from_slice(payload)
        .map_err(|e| SignatureVerificationError::InvalidPayload(e.to_string()))
}

/// Parse `t=<unix_ts>,v1=<hex>` (order-independent, extra keys ignored).
fn parse_signature_header(header: &str) -> Result<(i64, String), SignatureVerificationError> {
    let mut timestamp: Option<i64> = None;
    let mut signature: Option<String> = None;

    for part in header.split(',') {
        let mut kv = part.splitn(2, '=');
        let key = kv.next().unwrap_or("").trim();
        let value = kv.next().unwrap_or("").trim();
        match key {
            "t" => {
                timestamp = Some(value.parse::<i64>().map_err(|_| {
                    SignatureVerificationError::MalformedHeader(format!(
                        "'t' component is not a valid unix timestamp: '{value}'"
                    ))
                })?);
            }
            "v1" => signature = Some(value.to_string()),
            _ => {}
        }
    }

    let timestamp = timestamp.ok_or_else(|| {
        SignatureVerificationError::MalformedHeader("missing 't' component".to_string())
    })?;
    let signature = signature.ok_or_else(|| {
        SignatureVerificationError::MalformedHeader("missing 'v1' component".to_string())
    })?;

    Ok((timestamp, signature))
}
