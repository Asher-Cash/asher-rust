//! The SDK's error hierarchy.

use std::time::Duration;

/// The error type returned by every fallible operation in this crate.
///
/// Every HTTP-level variant carries the HTTP status code, the server's
/// `message` field, and (when the response body was valid JSON) the raw
/// parsed body so callers can inspect fields the SDK doesn't model yet.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// HTTP 401 — the API key is missing, malformed, or inactive.
    #[error("authentication failed ({status}): {message}")]
    Authentication {
        status: u16,
        message: String,
        body: Option<serde_json::Value>,
    },

    /// HTTP 403 — the API key doesn't carry the scope required for this route.
    #[error("permission denied ({status}): {message}")]
    Permission {
        status: u16,
        message: String,
        body: Option<serde_json::Value>,
    },

    /// HTTP 404 — the requested resource does not exist.
    #[error("not found ({status}): {message}")]
    NotFound {
        status: u16,
        message: String,
        body: Option<serde_json::Value>,
    },

    /// HTTP 400 / 422 — the request was rejected as invalid. Asher's
    /// validation messages are generic (e.g. `"Bad request."`), not
    /// field-level, so this variant does not attempt to parse per-field
    /// errors out of the body.
    #[error("invalid request ({status}): {message}")]
    InvalidRequest {
        status: u16,
        message: String,
        body: Option<serde_json::Value>,
    },

    /// HTTP 429 — too many requests. `retry_after`, when present in the
    /// response body, is the number of seconds the server asked the caller
    /// to wait before retrying.
    #[error("rate limited ({status}): {message}")]
    RateLimit {
        status: u16,
        message: String,
        body: Option<serde_json::Value>,
        retry_after: Option<f64>,
    },

    /// Any other non-2xx response not covered by a more specific variant.
    #[error("api error ({status}): {message}")]
    Api {
        status: u16,
        message: String,
        body: Option<serde_json::Value>,
    },

    /// A network-level failure (no HTTP response received), surfaced after
    /// the client's retry budget was exhausted.
    #[error("connection error: {0}")]
    Connection(#[from] reqwest::Error),
}

/// Failure modes for [`crate::webhook::construct_event`].
///
/// Modeled as distinct variants (rather than a single error carrying a
/// string) so callers can `match` on exactly why verification failed --
/// useful for logging/alerting differently on a malformed header versus a
/// replayed/expired delivery, for example.
#[derive(Debug, thiserror::Error)]
pub enum SignatureVerificationError {
    /// The `Asher-Signature` header was missing required parts, wasn't
    /// comma-separated `key=value` pairs, or a value could not be parsed.
    #[error("malformed signature header: {0}")]
    MalformedHeader(String),

    /// The computed HMAC did not match the `v1` value in the header.
    #[error("signature mismatch: payload does not match the provided signature")]
    SignatureMismatch,

    /// The `t` timestamp in the header is further from the current time
    /// than the allowed tolerance -- likely a replayed delivery.
    #[error(
        "timestamp outside tolerance: event timestamp {timestamp}, now {now}, tolerance {tolerance:?}"
    )]
    TimestampOutsideTolerance {
        timestamp: i64,
        now: i64,
        tolerance: Duration,
    },

    /// The payload was not valid UTF-8/JSON once signature verification
    /// succeeded.
    #[error("invalid payload: {0}")]
    InvalidPayload(String),
}
