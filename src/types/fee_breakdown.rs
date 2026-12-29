use serde::Deserialize;

/// How the fee on a payment was worked out, in the payment's local currency.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct FeeBreakdown {
    /// Who paid the fee: you (`"merchant"`) or your customer (`"customer"`).
    pub fee_bearer: String,
    pub base_amount: f64,
    pub platform_fee: f64,
    /// VAT, charged on the platform fee only.
    pub vat_amount: f64,
    pub vat_percent: f64,
    /// What the customer paid on top of `base_amount`, VAT included, when
    /// they bore the fee.
    pub processing_fee: f64,
    pub total_charged: f64,
    /// What you receive after fees.
    pub merchant_settlement: f64,
}
