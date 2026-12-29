use chrono::{DateTime, Utc};
use serde::Deserialize;

/// An invoice sent to a customer for a fixed amount.
///
/// `status` is intentionally a plain `String` rather than a closed enum:
/// the API treats it as an open string enum (`DRAFT`, `SENT`, `PAID`, ...)
/// and may add new values over time.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Invoice {
    pub id: i64,
    pub notes: Option<String>,
    pub amount: f64,
    pub currency: String,
    pub status: String,
    pub due_date: Option<DateTime<Utc>>,
    pub asset_id: Option<String>,
    pub asset_symbol: Option<String>,
    pub network: Option<String>,
    pub deposit_address: Option<String>,
    pub customer_name: String,
    pub invoice_number: String,
    pub customer_email: Option<String>,
    pub business_name: String,
    pub created_at: DateTime<Utc>,
    /// The product shown at checkout. `None` means your account's default
    /// product.
    pub product_id: Option<i64>,
    pub product_name: Option<String>,
}
