use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::FeeBreakdown;

/// A verified webhook event, returned by
/// [`crate::webhook::construct_event`].
///
/// `event_type` is left as a plain `String` (mapped from the JSON `type`
/// field) rather than a closed enum, since Asher may add new event types
/// over time and a client pinned to an older SDK version should not fail
/// to parse them. `data` is left as a loosely-typed [`serde_json::Value`]
/// since its shape varies by `event_type`; use [`Event::payment_data`] to
/// deserialize it into [`PaymentEventData`] for the `payment.succeeded` /
/// `payment.failed` / `invoice.paid` event types.
#[derive(Debug, Clone, Deserialize)]
pub struct Event {
    pub id: String,
    #[serde(rename = "type")]
    pub event_type: String,
    /// Unix timestamp (seconds) of when the event was created.
    pub created: i64,
    /// `true` for real payments, `false` for test mode.
    pub livemode: Option<bool>,
    pub data: serde_json::Value,
}

impl Event {
    /// Deserialize `data` into [`PaymentEventData`]. Valid for the
    /// `payment.succeeded`, `payment.failed`, and `invoice.paid` event
    /// types; will fail for `ping` (whose `data` is just a `message`
    /// string field) or any future event type with a different shape.
    pub fn payment_data(&self) -> Result<PaymentEventData, serde_json::Error> {
        serde_json::from_value(self.data.clone())
    }
}

/// The `data` payload for `payment.succeeded`, `payment.failed`, and
/// `invoice.paid` events.
#[derive(Debug, Clone, Deserialize)]
pub struct PaymentEventData {
    pub transaction_id: i64,
    pub status: String,
    pub amount: f64,
    pub amount_usd: Option<f64>,
    pub local_amount: Option<f64>,
    pub local_currency: Option<String>,
    pub asset_symbol: Option<String>,
    pub network: Option<String>,
    pub tx_hash: Option<String>,
    pub customer_email: Option<String>,
    pub payment_link_id: Option<i64>,
    pub invoice_id: Option<i64>,
    pub invoice_number: Option<String>,
    pub created_at: DateTime<Utc>,
    /// What actually arrived, in the crypto asset. Can differ from `amount`.
    pub received_amount: Option<f64>,
    /// How much more than `amount` arrived; `0` if none.
    pub surplus_amount: Option<f64>,
    /// Fee and VAT breakdown. `None` on older payments.
    pub fees: Option<FeeBreakdown>,
}
