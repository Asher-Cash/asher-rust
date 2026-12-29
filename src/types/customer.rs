use chrono::{DateTime, Utc};
use serde::Deserialize;

/// A customer who has paid (or been billed) at least once.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Customer {
    pub id: i64,
    pub email: String,
    pub name: Option<String>,
    pub phone: Option<String>,
    pub notes: Option<String>,
    pub total_spent: f64,
    pub transaction_count: i64,
    pub last_transaction_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    /// Total in your account's currency. `None` when no payment has a local
    /// value.
    pub total_spent_local: Option<f64>,
}
