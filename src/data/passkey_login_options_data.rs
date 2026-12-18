use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasskeyLoginOptionsData {
    pub options_token: String,
    pub options: Value,
}
