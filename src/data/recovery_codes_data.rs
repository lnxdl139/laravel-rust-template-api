use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct RecoveryCodesData {
    pub codes: Vec<String>,
}
