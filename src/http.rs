//! Internal HTTP transport: request execution, retry/backoff, and mapping
//! non-2xx responses onto [`Error`].

use std::time::Duration;

use bytes::Bytes;
use rand::Rng;
use reqwest::{Method, StatusCode};
use serde::{de::DeserializeOwned, Serialize};
use uuid::Uuid;

use crate::error::Error;

/// Base delay for the first retry, in seconds.
const BACKOFF_BASE_SECS: f64 = 0.5;
/// Maximum delay between retries, in seconds.
const BACKOFF_CAP_SECS: f64 = 8.0;

pub(crate) struct ClientInner {
    pub(crate) http: reqwest::Client,
    pub(crate) api_key: String,
    pub(crate) base_url: String,
    pub(crate) max_retries: u32,
}

impl ClientInner {
    /// Execute a request against the Asher API, retrying on network errors,
    /// `429`, and `5xx` responses, and deserialize a successful JSON
    /// response into `T`.
    pub(crate) async fn execute_json<Q, B, T>(
        &self,
        method: Method,
        path: &str,
        query: Option<&Q>,
        body: Option<&B>,
        idempotency_key: Option<String>,
    ) -> Result<T, Error>
    where
        Q: Serialize + ?Sized,
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        let bytes = self
            .execute_raw(method, path, query, body, idempotency_key)
            .await?;
        parse_json(&bytes)
    }

    /// Execute a request and return the raw successful response body,
    /// without attempting JSON deserialization (used for the CSV export
    /// endpoint).
    pub(crate) async fn execute_raw<Q, B>(
        &self,
        method: Method,
        path: &str,
        query: Option<&Q>,
        body: Option<&B>,
        idempotency_key: Option<String>,
    ) -> Result<Bytes, Error>
    where
        Q: Serialize + ?Sized,
        B: Serialize + ?Sized,
    {
        let url = format!("{}{}", self.base_url, path);

        // Every mutating (POST) call gets an auto-generated idempotency key
        // unless the caller supplied their own.
        let idem_key = if method == Method::POST {
            Some(idempotency_key.unwrap_or_else(|| Uuid::new_v4().to_string()))
        } else {
            None
        };

        let mut attempt: u32 = 0;
        loop {
            let mut req = self
                .http
                .request(method.clone(), &url)
                .bearer_auth(&self.api_key);

            if let Some(q) = query {
                req = req.query(q);
            }
            if let Some(b) = body {
                req = req.json(b);
            }
            if let Some(key) = idem_key.as_deref() {
                req = req.header("Idempotency-Key", key);
            }

            match req.send().await {
                Ok(resp) => {
                    let status = resp.status();
                    if status.is_success() {
                        return resp.bytes().await.map_err(Error::Connection);
                    }

                    let response_bytes = resp.bytes().await.unwrap_or_default();
                    let retryable = is_retryable_status(status);

                    if retryable && attempt < self.max_retries {
                        let delay = retry_after_from_body(&response_bytes)
                            .unwrap_or_else(|| backoff_delay(attempt));
                        tokio::time::sleep(delay).await;
                        attempt += 1;
                        continue;
                    }

                    return Err(error_from_response(status, &response_bytes));
                }
                Err(err) => {
                    if attempt < self.max_retries {
                        tokio::time::sleep(backoff_delay(attempt)).await;
                        attempt += 1;
                        continue;
                    }
                    return Err(Error::Connection(err));
                }
            }
        }
    }
}

fn is_retryable_status(status: StatusCode) -> bool {
    status.as_u16() == 429 || status.is_server_error()
}

/// Exponential backoff with full jitter: starts at ~0.5s, doubles each
/// attempt, capped at ~8s. The actual sleep is a random value in
/// `[0, computed_delay)` to avoid thundering-herd retries.
fn backoff_delay(attempt: u32) -> Duration {
    let computed = (BACKOFF_BASE_SECS * 2f64.powi(attempt as i32)).min(BACKOFF_CAP_SECS);
    let jittered = rand::thread_rng().gen_range(0.0..computed.max(f64::EPSILON));
    Duration::from_secs_f64(jittered.max(0.01))
}

/// Pull `retry_after` (seconds) out of a `429` response body, if present.
fn retry_after_from_body(bytes: &Bytes) -> Option<Duration> {
    let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let secs = value.get("retry_after")?.as_f64()?;
    Some(Duration::from_secs_f64(secs.max(0.0)))
}

fn error_from_response(status: StatusCode, bytes: &Bytes) -> Error {
    let body: Option<serde_json::Value> = serde_json::from_slice(bytes).ok();
    let message = body
        .as_ref()
        .and_then(|b| b.get("message"))
        .and_then(|m| m.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| {
            status
                .canonical_reason()
                .unwrap_or("request failed")
                .to_string()
        });
    let status_u16 = status.as_u16();

    match status_u16 {
        401 => Error::Authentication {
            status: status_u16,
            message,
            body,
        },
        403 => Error::Permission {
            status: status_u16,
            message,
            body,
        },
        404 => Error::NotFound {
            status: status_u16,
            message,
            body,
        },
        400 | 422 => Error::InvalidRequest {
            status: status_u16,
            message,
            body,
        },
        429 => {
            let retry_after = body
                .as_ref()
                .and_then(|b| b.get("retry_after"))
                .and_then(|v| v.as_f64());
            Error::RateLimit {
                status: status_u16,
                message,
                body,
                retry_after,
            }
        }
        _ => Error::Api {
            status: status_u16,
            message,
            body,
        },
    }
}

fn parse_json<T: DeserializeOwned>(bytes: &Bytes) -> Result<T, Error> {
    serde_json::from_slice(bytes).map_err(|e| Error::Api {
        status: 200,
        message: format!("failed to parse response body: {e}"),
        body: serde_json::from_slice(bytes).ok(),
    })
}
