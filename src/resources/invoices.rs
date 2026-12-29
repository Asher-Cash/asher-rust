use std::sync::Arc;

use async_stream::try_stream;
use chrono::{DateTime, Utc};
use futures_core::Stream;
use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::error::Error;
use crate::http::ClientInner;
use crate::pagination::ListResponse;
use crate::types::Invoice;

/// Query parameters for [`Invoices::list`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListInvoicesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Exact-match status filter (e.g. `"DRAFT"`, `"SENT"`, `"PAID"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

impl ListInvoicesParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn page(mut self, page: u32) -> Self {
        self.page = Some(page);
        self
    }

    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }
}

/// Body parameters shared by [`Invoices::create`] and [`Invoices::update`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct InvoiceParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    pub amount: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_date: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,
    pub customer_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_email: Option<String>,
    /// Optional. Amounts are always in your account's currency (e.g. NGN);
    /// if sent, this must match it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Which of your products to show at checkout. Omit on create to use your
    /// default product, or on update to keep the current one; `0` on update
    /// goes back to the default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<i64>,
    /// Overrides the auto-generated `Idempotency-Key` header on
    /// [`Invoices::create`]. Not sent in the request body. Ignored by
    /// [`Invoices::update`], which is not idempotent (`PUT`).
    #[serde(skip)]
    pub idempotency_key: Option<String>,
}

impl InvoiceParams {
    /// `amount` and `customer_name` are required by the API.
    pub fn new(amount: f64, customer_name: impl Into<String>) -> Self {
        Self {
            notes: None,
            amount,
            due_date: None,
            asset_id: None,
            customer_name: customer_name.into(),
            customer_email: None,
            currency: None,
            product_id: None,
            idempotency_key: None,
        }
    }

    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }

    pub fn due_date(mut self, due_date: DateTime<Utc>) -> Self {
        self.due_date = Some(due_date);
        self
    }

    pub fn asset_id(mut self, asset_id: impl Into<String>) -> Self {
        self.asset_id = Some(asset_id.into());
        self
    }

    pub fn customer_email(mut self, customer_email: impl Into<String>) -> Self {
        self.customer_email = Some(customer_email.into());
        self
    }

    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(currency.into());
        self
    }

    pub fn product_id(mut self, product_id: i64) -> Self {
        self.product_id = Some(product_id);
        self
    }

    /// Override the auto-generated `Idempotency-Key` header (only relevant
    /// for [`Invoices::create`]).
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }
}

#[derive(Debug, Deserialize)]
struct ListEnvelope {
    total: u64,
    invoices: Vec<Invoice>,
}

#[derive(Debug, Deserialize)]
struct SingleEnvelope {
    invoice: Invoice,
}

/// Handle for the `/v1/invoices` resource. Obtain via
/// [`crate::Client::invoices`].
#[derive(Clone)]
pub struct Invoices {
    inner: Arc<ClientInner>,
}

impl Invoices {
    pub(crate) fn new(inner: Arc<ClientInner>) -> Self {
        Self { inner }
    }

    /// List invoices. Requires the `invoices:read` scope.
    pub async fn list(&self, params: ListInvoicesParams) -> Result<ListResponse<Invoice>, Error> {
        let envelope: ListEnvelope = self
            .inner
            .execute_json(
                Method::GET,
                "/v1/invoices",
                Some(&params),
                None::<&()>,
                None,
            )
            .await?;
        Ok(ListResponse {
            data: envelope.invoices,
            total: envelope.total,
        })
    }

    /// Create an invoice. Requires the `invoices:write` scope.
    ///
    /// Idempotent: auto-generates an `Idempotency-Key` header unless
    /// [`InvoiceParams::idempotency_key`] was set.
    pub async fn create(&self, params: InvoiceParams) -> Result<Invoice, Error> {
        let idempotency_key = params.idempotency_key.clone();
        let envelope: SingleEnvelope = self
            .inner
            .execute_json(
                Method::POST,
                "/v1/invoices",
                None::<&()>,
                Some(&params),
                idempotency_key,
            )
            .await?;
        Ok(envelope.invoice)
    }

    /// Update an invoice. Requires the `invoices:write` scope. Only
    /// invoices in `DRAFT` status can be edited -- the API returns `400`
    /// otherwise, surfaced as [`Error::InvalidRequest`].
    pub async fn update(&self, id: i64, params: InvoiceParams) -> Result<Invoice, Error> {
        let path = format!("/v1/invoices/{id}");
        let envelope: SingleEnvelope = self
            .inner
            .execute_json(Method::PUT, &path, None::<&()>, Some(&params), None)
            .await?;
        Ok(envelope.invoice)
    }

    /// Send an invoice to the customer's email. Requires the
    /// `invoices:write` scope. Idempotent: auto-generates an
    /// `Idempotency-Key` header unless `idempotency_key` is supplied.
    pub async fn send(&self, id: i64, idempotency_key: Option<String>) -> Result<(), Error> {
        let path = format!("/v1/invoices/{id}/send");
        self.inner
            .execute_raw(
                Method::POST,
                &path,
                None::<&()>,
                None::<&()>,
                idempotency_key,
            )
            .await?;
        Ok(())
    }

    /// Auto-paginating stream over all invoices matching `params`,
    /// transparently walking pages until an empty page is returned.
    pub fn list_auto_paging(
        self,
        mut params: ListInvoicesParams,
    ) -> impl Stream<Item = Result<Invoice, Error>> {
        try_stream! {
            let mut page = params.page.unwrap_or(1);
            loop {
                params.page = Some(page);
                let response = self.list(params.clone()).await?;
                if response.data.is_empty() {
                    break;
                }
                for item in response.data {
                    yield item;
                }
                page += 1;
            }
        }
    }
}
