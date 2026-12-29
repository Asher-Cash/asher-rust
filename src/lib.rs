//! Official Rust SDK for the [Asher](https://asher.cash) API.
//!
//! Asher is a crypto-to-fiat payment processor for African businesses:
//! merchants get paid in stablecoins and settle to local currency. This
//! crate is an async, [`reqwest`]-based client for Asher's public `/v1`
//! REST API.
//!
//! # Quickstart
//!
//! ```no_run
//! use asher::resources::CreatePaymentLinkParams;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), asher::Error> {
//!     let client = asher::Client::new("sk_test_123");
//!
//!     let link = client
//!         .payment_links()
//!         .create(CreatePaymentLinkParams::new("Consulting invoice").amount(150.0))
//!         .await?;
//!
//!     println!("created payment link: {}", link.slug);
//!     Ok(())
//! }
//! ```
//!
//! # Resources
//!
//! Every resource is reached off [`Client`]:
//!
//! - [`Client::payment_links`] -- list, create, deactivate payment links.
//! - [`Client::invoices`] -- list, create, update, send invoices.
//! - [`Client::transactions`] -- list, export transactions (read-only).
//! - [`Client::customers`] -- list, create customers.
//!
//! Every `list()` method also has a `list_auto_paging()` counterpart that
//! returns a [`futures_core::Stream`], transparently walking every page.
//!
//! # Idempotency
//!
//! Every mutating (`POST`) method auto-generates a UUID v4 `Idempotency-Key`
//! header unless the caller supplies one explicitly through the
//! corresponding params' `idempotency_key` field/builder method. This makes
//! it safe for the SDK to retry POSTs on transient failures without risking
//! double-creation.
//!
//! # Retries
//!
//! The client automatically retries network errors, `429`, and `5xx`
//! responses with exponential backoff and jitter (see [`Client::builder`]
//! for configuring `max_retries`). On `429`, the server's `retry_after`
//! value is preferred over the computed backoff when present.
//!
//! # Webhook verification
//!
//! See the [`webhook`] module -- it does not require a [`Client`].

mod client;
mod error;
mod http;
mod pagination;
pub mod resources;
pub mod types;
pub mod webhook;

pub use client::{Client, ClientBuilder};
pub use error::{Error, SignatureVerificationError};
pub use pagination::ListResponse;
pub use types::{
    Customer, Event, FeeBreakdown, Invoice, PaymentEventData, PaymentLink, Transaction,
};
