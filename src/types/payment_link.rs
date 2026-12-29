use chrono::{DateTime, Utc};
use serde::Deserialize;

/// A payment link: a hosted checkout page merchants can share to accept a
/// one-off or recurring payment.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct PaymentLink {
    pub id: i64,
    pub slug: String,
    pub title: String,
    /// `None` when the merchant lets the payer set the amount at checkout.
    pub amount: Option<f64>,
    pub asset_id: Option<String>,
    pub currency: String,
    pub is_active: bool,
    pub expires_at: Option<DateTime<Utc>>,
    pub min_amount: Option<f64>,
    pub max_amount: Option<f64>,
    pub description: Option<String>,
    pub asset_symbol: Option<String>,
    pub redirect_url: Option<String>,
    pub payment_count: i64,
    pub is_fixed_amount: bool,
    pub is_single_use: bool,
    pub is_recurring: bool,
    pub source: PaymentLinkSource,
    pub total_collected: f64,
    pub created_at: DateTime<Utc>,
    /// The product shown at checkout. `None` means your account's default
    /// product.
    pub product_id: Option<i64>,
    pub product_name: Option<String>,
}

/// Where a payment link was created from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentLinkSource {
    Dashboard,
    Api,
}
