use std::sync::Arc;

use async_stream::try_stream;
use futures_core::Stream;
use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::error::Error;
use crate::http::ClientInner;
use crate::pagination::ListResponse;
use crate::types::Customer;

/// Query parameters for [`Customers::list`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListCustomersParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Free-text match against name/email/phone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
}

impl ListCustomersParams {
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

    pub fn search(mut self, search: impl Into<String>) -> Self {
        self.search = Some(search.into());
        self
    }
}

/// Body parameters for [`Customers::create`].
#[derive(Debug, Clone, Serialize)]
pub struct CreateCustomerParams {
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Overrides the auto-generated `Idempotency-Key` header for this
    /// request. Not sent in the request body.
    #[serde(skip)]
    pub idempotency_key: Option<String>,
}

impl CreateCustomerParams {
    /// `email` is the only required field.
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            name: None,
            phone: None,
            notes: None,
            idempotency_key: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn phone(mut self, phone: impl Into<String>) -> Self {
        self.phone = Some(phone.into());
        self
    }

    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }

    /// Override the auto-generated `Idempotency-Key` header.
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }
}

/// Body parameters for [`Customers::update`].
///
/// The update replaces the customer: any field you leave unset is cleared.
#[derive(Debug, Clone, Serialize)]
pub struct UpdateCustomerParams {
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

impl UpdateCustomerParams {
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            name: None,
            phone: None,
            notes: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn phone(mut self, phone: impl Into<String>) -> Self {
        self.phone = Some(phone.into());
        self
    }

    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }
}

#[derive(Debug, Deserialize)]
struct ListEnvelope {
    total: u64,
    customers: Vec<Customer>,
}

#[derive(Debug, Deserialize)]
struct SingleEnvelope {
    customer: Customer,
}

/// Handle for the `/v1/customers` resource. Obtain via
/// [`crate::Client::customers`].
#[derive(Clone)]
pub struct Customers {
    inner: Arc<ClientInner>,
}

impl Customers {
    pub(crate) fn new(inner: Arc<ClientInner>) -> Self {
        Self { inner }
    }

    /// List customers. Requires the `customers:read` scope.
    pub async fn list(
        &self,
        params: ListCustomersParams,
    ) -> Result<ListResponse<Customer>, Error> {
        let envelope: ListEnvelope = self
            .inner
            .execute_json(
                Method::GET,
                "/v1/customers",
                Some(&params),
                None::<&()>,
                None,
            )
            .await?;
        Ok(ListResponse {
            data: envelope.customers,
            total: envelope.total,
        })
    }

    /// Create a customer. Requires the `customers:write` scope.
    ///
    /// Idempotent: auto-generates an `Idempotency-Key` header unless
    /// [`CreateCustomerParams::idempotency_key`] was set.
    pub async fn create(&self, params: CreateCustomerParams) -> Result<Customer, Error> {
        let idempotency_key = params.idempotency_key.clone();
        let envelope: SingleEnvelope = self
            .inner
            .execute_json(
                Method::POST,
                "/v1/customers",
                None::<&()>,
                Some(&params),
                idempotency_key,
            )
            .await?;
        Ok(envelope.customer)
    }

    /// Replace a customer's details. Any field left unset is cleared, so set the
    /// current value of everything you want to keep.
    pub async fn update(&self, id: i64, params: UpdateCustomerParams) -> Result<Customer, Error> {
        let path = format!("/v1/customers/{id}");
        let envelope: SingleEnvelope = self
            .inner
            .execute_json(Method::PUT, &path, None::<&()>, Some(&params), None)
            .await?;
        Ok(envelope.customer)
    }

    /// Auto-paginating stream over all customers matching `params`,
    /// transparently walking pages until an empty page is returned.
    pub fn list_auto_paging(
        self,
        mut params: ListCustomersParams,
    ) -> impl Stream<Item = Result<Customer, Error>> {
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
