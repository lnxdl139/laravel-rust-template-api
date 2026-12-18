use serde::{Deserialize, Serialize};

/// Value of `meta.pagination.type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PaginationType {
    Page,
    Cursor,
    Simple,
}
