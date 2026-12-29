use std::sync::Arc;

use async_stream::try_stream;
use chrono::{DateTime, Utc};
use futures_core::Stream;
use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::error::Error;
use crate::http::ClientInner;
use crate::pagination::ListResponse;
use crate::types::PaymentLink;

/// Query parameters for [`PaymentLinks::list`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListPaymentLinksParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

impl ListPaymentLinksParams {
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
}

/// Body parameters for [`PaymentLinks::create`].
#[derive(Debug, Clone, Serialize)]
pub struct CreatePaymentLinkParams {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_fixed_amount: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_single_use: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_recurring: Option<bool>,
    /// Which of your products to show at checkout. Omit to use your default
    /// product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<i64>,
    /// Overrides the auto-generated `Idempotency-Key` header for this
    /// request. Not sent in the request body.
    #[serde(skip)]
    pub idempotency_key: Option<String>,
}

impl CreatePaymentLinkParams {
    /// `title` is the only required field -- pass `None`/leave the rest
    /// unset to create a link where the payer sets the amount at checkout.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            amount: None,
            asset_id: None,
            currency: None,
            expires_at: None,
            min_amount: None,
            max_amount: None,
            description: None,
            redirect_url: None,
            is_fixed_amount: None,
            is_single_use: None,
            is_recurring: None,
            product_id: None,
            idempotency_key: None,
        }
    }

    pub fn amount(mut self, amount: f64) -> Self {
        self.amount = Some(amount);
        self
    }

    pub fn asset_id(mut self, asset_id: impl Into<String>) -> Self {
        self.asset_id = Some(asset_id.into());
        self
    }

    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(currency.into());
        self
    }

    pub fn expires_at(mut self, expires_at: DateTime<Utc>) -> Self {
        self.expires_at = Some(expires_at);
        self
    }

    pub fn min_amount(mut self, min_amount: f64) -> Self {
        self.min_amount = Some(min_amount);
        self
    }

    pub fn max_amount(mut self, max_amount: f64) -> Self {
        self.max_amount = Some(max_amount);
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn redirect_url(mut self, redirect_url: impl Into<String>) -> Self {
        self.redirect_url = Some(redirect_url.into());
        self
    }

    pub fn is_fixed_amount(mut self, is_fixed_amount: bool) -> Self {
        self.is_fixed_amount = Some(is_fixed_amount);
        self
    }

    pub fn is_single_use(mut self, is_single_use: bool) -> Self {
        self.is_single_use = Some(is_single_use);
        self
    }

    pub fn is_recurring(mut self, is_recurring: bool) -> Self {
        self.is_recurring = Some(is_recurring);
        self
    }

    pub fn product_id(mut self, product_id: i64) -> Self {
        self.product_id = Some(product_id);
        self
    }

    /// Override the auto-generated `Idempotency-Key` header.
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }
}

/// Body parameters for [`PaymentLinks::update`].
///
/// The update replaces the link: any field you leave unset is cleared, except
/// `product_id`, which keeps its value (`0` goes back to your default product).
#[derive(Debug, Clone, Serialize)]
pub struct UpdatePaymentLinkParams {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<i64>,
}

impl UpdatePaymentLinkParams {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            expires_at: None,
            min_amount: None,
            max_amount: None,
            description: None,
            redirect_url: None,
            product_id: None,
        }
    }

    pub fn expires_at(mut self, expires_at: DateTime<Utc>) -> Self {
        self.expires_at = Some(expires_at);
        self
    }

    pub fn min_amount(mut self, min_amount: f64) -> Self {
        self.min_amount = Some(min_amount);
        self
    }

    pub fn max_amount(mut self, max_amount: f64) -> Self {
        self.max_amount = Some(max_amount);
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn redirect_url(mut self, redirect_url: impl Into<String>) -> Self {
        self.redirect_url = Some(redirect_url.into());
        self
    }

    pub fn product_id(mut self, product_id: i64) -> Self {
        self.product_id = Some(product_id);
        self
    }
}

#[derive(Debug, Deserialize)]
struct ListEnvelope {
    total: u64,
    payment_links: Vec<PaymentLink>,
}

#[derive(Debug, Deserialize)]
struct SingleEnvelope {
    payment_link: PaymentLink,
}

/// Handle for the `/v1/payment-links` resource. Obtain via
/// [`crate::Client::payment_links`].
#[derive(Clone)]
pub struct PaymentLinks {
    inner: Arc<ClientInner>,
}

impl PaymentLinks {
    pub(crate) fn new(inner: Arc<ClientInner>) -> Self {
        Self { inner }
    }

    /// List payment links. Requires the `payment_links:read` scope.
    pub async fn list(
        &self,
        params: ListPaymentLinksParams,
    ) -> Result<ListResponse<PaymentLink>, Error> {
        let envelope: ListEnvelope = self
            .inner
            .execute_json(
                Method::GET,
                "/v1/payment-links",
                Some(&params),
                None::<&()>,
                None,
            )
            .await?;
        Ok(ListResponse {
            data: envelope.payment_links,
            total: envelope.total,
        })
    }

    /// Create a payment link. Requires the `payment_links:write` scope.
    ///
    /// Idempotent: auto-generates an `Idempotency-Key` header unless
    /// [`CreatePaymentLinkParams::idempotency_key`] was set.
    pub async fn create(&self, params: CreatePaymentLinkParams) -> Result<PaymentLink, Error> {
        let idempotency_key = params.idempotency_key.clone();
        let envelope: SingleEnvelope = self
            .inner
            .execute_json(
                Method::POST,
                "/v1/payment-links",
                None::<&()>,
                Some(&params),
                idempotency_key,
            )
            .await?;
        Ok(envelope.payment_link)
    }

    /// Replace a payment link's details. Any field left unset is cleared (no
    /// `expires_at` removes the expiry), so set the current value of everything
    /// you want to keep. The one exception is `product_id`: left unset, the link
    /// keeps its product. The amount, asset and currency can't be changed.
    pub async fn update(&self, id: i64, params: UpdatePaymentLinkParams) -> Result<PaymentLink, Error> {
        let path = format!("/v1/payment-links/{id}");
        let envelope: SingleEnvelope = self
            .inner
            .execute_json(Method::PUT, &path, None::<&()>, Some(&params), None)
            .await?;
        Ok(envelope.payment_link)
    }

    /// Deactivate a payment link. Requires the `payment_links:write` scope.
    pub async fn deactivate(&self, id: i64) -> Result<(), Error> {
        let path = format!("/v1/payment-links/{id}/deactivate");
        self.inner
            .execute_raw(Method::PUT, &path, None::<&()>, None::<&()>, None)
            .await?;
        Ok(())
    }

    /// Auto-paginating stream over all payment links matching `params`,
    /// transparently walking pages until an empty page is returned.
    ///
    /// ```no_run
    /// # use futures_util::StreamExt;
    /// # async fn example(client: asher::Client) -> Result<(), asher::Error> {
    /// let pages = client
    ///     .payment_links()
    ///     .list_auto_paging(Default::default());
    /// let mut pages = std::pin::pin!(pages);
    /// while let Some(link) = pages.next().await {
    ///     let link = link?;
    ///     println!("{}", link.slug);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_auto_paging(
        self,
        mut params: ListPaymentLinksParams,
    ) -> impl Stream<Item = Result<PaymentLink, Error>> {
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
