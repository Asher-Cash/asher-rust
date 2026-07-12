use serde::Deserialize;

/// A single page returned by a `list()` call.
#[derive(Debug, Clone, Deserialize)]
pub struct ListResponse<T> {
    /// The items on this page.
    pub data: Vec<T>,
    /// The total number of items matching the query, across all pages
    /// (not just the current page).
    pub total: u64,
}
