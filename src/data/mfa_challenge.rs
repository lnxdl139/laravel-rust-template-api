use laravel::time::Timestamp;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct MfaChallenge {
    pub challenge_token: String,
    pub methods: Vec<String>,
    pub expires_at: Timestamp,
}
