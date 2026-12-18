use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RecoveryCodeStatusData {
    pub remaining: usize,
}
