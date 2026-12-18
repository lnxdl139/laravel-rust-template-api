use laravel::time::Timestamp;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct TokenPairData {
    pub access_token: String,
    pub access_token_expires_at: Timestamp,
    pub refresh_token: String,
    pub refresh_token_expires_at: Timestamp,
}
