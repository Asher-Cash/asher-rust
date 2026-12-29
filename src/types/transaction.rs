use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::FeeBreakdown;

/// A completed (or in-flight) payment. Transactions are read-only -- they
/// are produced by payments against payment links / invoices, never
/// created directly through the API.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Transaction {
    pub id: i64,
    pub status: String,
    pub tx_hash: Option<String>,
    pub amount: f64,
    pub asset_id: Option<String>,
    pub network: Option<String>,
    pub invoice_id: Option<i64>,
    pub amount_usd: Option<f64>,
    pub fee_amount: f64,
    pub customer_id: Option<i64>,
    /// Amount in `local_currency`. `None` when no local value was recorded.
    pub local_amount: Option<f64>,
    pub fee_currency: String,
    pub asset_symbol: Option<String>,
    pub asset_network: Option<String>,
    pub customer_email: Option<String>,
    pub payment_link_id: Option<i64>,
    pub local_currency: String,
    pub sender_address: Option<String>,
    pub receiver_address: Option<String>,
    pub created_at: DateTime<Utc>,
    /// What actually arrived, in the crypto asset. Can differ from `amount`.
    pub received_amount: Option<f64>,
    /// Naira per coin when converted: the quoted rate until sold, then the
    /// sale rate. `None` if kept in crypto.
    pub conversion_rate: Option<f64>,
    /// Naira value the payment was converted to.
    pub conversion_ngn: Option<f64>,
    /// Fee and VAT breakdown. `None` on older payments.
    pub fees: Option<FeeBreakdown>,
}
