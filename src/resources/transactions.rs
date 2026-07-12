use std::sync::Arc;

use async_stream::try_stream;
use futures_core::Stream;
use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::error::Error;
use crate::http::ClientInner;
use crate::pagination::ListResponse;
use crate::types::Transaction;

/// Query parameters shared by [`Transactions::list`] and
/// [`Transactions::export`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct TransactionFilters {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Free-text match against tx hash, customer, etc.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    /// ISO date string, e.g. `"2026-01-01"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    /// ISO date string, e.g. `"2026-01-31"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
}

impl TransactionFilters {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    pub fn search(mut self, search: impl Into<String>) -> Self {
        self.search = Some(search.into());
        self
    }

    pub fn date_from(mut self, date_from: impl Into<String>) -> Self {
        self.date_from = Some(date_from.into());
        self
    }

    pub fn date_to(mut self, date_to: impl Into<String>) -> Self {
        self.date_to = Some(date_to.into());
        self
    }
}

/// Query parameters for [`Transactions::list`] (filters plus pagination).
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListTransactionsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(flatten)]
    pub filters: TransactionFilters,
}

impl ListTransactionsParams {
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

    pub fn filters(mut self, filters: TransactionFilters) -> Self {
        self.filters = filters;
        self
    }
}

#[derive(Debug, Deserialize)]
struct ListEnvelope {
    total: u64,
    transactions: Vec<Transaction>,
}

/// Handle for the `/v1/transactions` resource (read-only). Obtain via
/// [`crate::Client::transactions`].
#[derive(Clone)]
pub struct Transactions {
    inner: Arc<ClientInner>,
}

impl Transactions {
    pub(crate) fn new(inner: Arc<ClientInner>) -> Self {
        Self { inner }
    }

    /// List transactions. Requires the `transactions:read` scope.
    pub async fn list(
        &self,
        params: ListTransactionsParams,
    ) -> Result<ListResponse<Transaction>, Error> {
        let envelope: ListEnvelope = self
            .inner
            .execute_json(
                Method::GET,
                "/v1/transactions",
                Some(&params),
                None::<&()>,
                None,
            )
            .await?;
        Ok(ListResponse {
            data: envelope.transactions,
            total: envelope.total,
        })
    }

    /// Export all transactions matching `filters` as a CSV file. Requires
    /// the `transactions:read` scope. Unlike every other endpoint, this
    /// does not return the standard JSON envelope -- the raw CSV bytes are
    /// returned as-is for the caller to write to a file, parse, etc.
    pub async fn export(&self, filters: TransactionFilters) -> Result<Vec<u8>, Error> {
        let bytes = self
            .inner
            .execute_raw(
                Method::GET,
                "/v1/transactions/export",
                Some(&filters),
                None::<&()>,
                None,
            )
            .await?;
        Ok(bytes.to_vec())
    }

    /// Auto-paginating stream over all transactions matching `params`,
    /// transparently walking pages until an empty page is returned.
    pub fn list_auto_paging(
        self,
        mut params: ListTransactionsParams,
    ) -> impl Stream<Item = Result<Transaction, Error>> {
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
