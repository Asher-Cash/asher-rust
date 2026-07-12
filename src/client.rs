use std::sync::Arc;
use std::time::Duration;

use crate::error::Error;
use crate::http::ClientInner;
use crate::resources::{Customers, Invoices, PaymentLinks, Transactions};

const DEFAULT_BASE_URL: &str = "https://api.asher.cash";
const DEFAULT_MAX_RETRIES: u32 = 2;
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// The Asher API client.
///
/// Cheap to clone: internally it is an [`Arc`] around the shared HTTP
/// client and configuration, so resource handles (returned by
/// [`Client::payment_links`], [`Client::invoices`], etc.) can be created
/// freely without extra allocation and moved across `tokio::spawn`
/// boundaries.
///
/// ```no_run
/// let client = asher::Client::new("sk_test_123");
/// ```
///
/// Or with custom options via the builder:
///
/// ```no_run
/// use std::time::Duration;
///
/// let client = asher::Client::builder()
///     .api_key("sk_test_123")
///     .base_url("https://api.asher.cash")
///     .max_retries(2)
///     .timeout(Duration::from_secs(30))
///     .build()
///     .expect("valid client configuration");
/// ```
#[derive(Clone)]
pub struct Client {
    pub(crate) inner: Arc<ClientInner>,
}

impl Client {
    /// Construct a client with default options (base URL
    /// `https://api.asher.cash`, 2 retries, 30s timeout).
    ///
    /// # Panics
    ///
    /// Panics if the underlying HTTP client fails to initialize (e.g. the
    /// TLS backend could not load system configuration). This is not
    /// expected to happen in practice; use [`Client::builder`] and handle
    /// the `Result` explicitly if you need to avoid the possibility.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self::builder()
            .api_key(api_key)
            .build()
            .expect("failed to build default Asher client")
    }

    /// Start building a [`Client`] with custom options.
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    /// Payment link resource: list, create, deactivate.
    pub fn payment_links(&self) -> PaymentLinks {
        PaymentLinks::new(self.inner.clone())
    }

    /// Invoice resource: list, create, update, send.
    pub fn invoices(&self) -> Invoices {
        Invoices::new(self.inner.clone())
    }

    /// Transaction resource: list, export (read-only).
    pub fn transactions(&self) -> Transactions {
        Transactions::new(self.inner.clone())
    }

    /// Customer resource: list, create.
    pub fn customers(&self) -> Customers {
        Customers::new(self.inner.clone())
    }
}

/// Builder for [`Client`].
#[derive(Default)]
pub struct ClientBuilder {
    api_key: Option<String>,
    base_url: Option<String>,
    max_retries: Option<u32>,
    timeout: Option<Duration>,
}

impl ClientBuilder {
    /// Set the secret API key (`sk_test_...` / `sk_live_...`). Required.
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// Override the API base URL. Defaults to `https://api.asher.cash`.
    /// Mainly useful for testing against a local/staging server.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Maximum number of retries for network errors, `429`, and `5xx`
    /// responses. Defaults to `2` (3 attempts total).
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = Some(max_retries);
        self
    }

    /// Per-request timeout. Defaults to 30 seconds.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Build the [`Client`].
    ///
    /// Returns [`Error::InvalidRequest`] if no `api_key` was set, or
    /// [`Error::Connection`] if the underlying HTTP client could not be
    /// initialized.
    pub fn build(self) -> Result<Client, Error> {
        let api_key = self.api_key.ok_or_else(|| Error::InvalidRequest {
            status: 0,
            message: "api_key is required to build an Asher client".to_string(),
            body: None,
        })?;

        let http = reqwest::Client::builder()
            .timeout(self.timeout.unwrap_or(DEFAULT_TIMEOUT))
            .build()
            .map_err(Error::Connection)?;

        Ok(Client {
            inner: Arc::new(ClientInner {
                http,
                api_key,
                base_url: self
                    .base_url
                    .unwrap_or_else(|| DEFAULT_BASE_URL.to_string()),
                max_retries: self.max_retries.unwrap_or(DEFAULT_MAX_RETRIES),
            }),
        })
    }
}
