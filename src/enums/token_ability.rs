use serde::{Deserialize, Serialize};

/// Sanctum-style abilities separating short-lived access tokens from refresh tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TokenAbility {
    #[serde(rename = "api")]
    AccessApi,
    #[serde(rename = "token.refresh")]
    RefreshToken,
}

impl TokenAbility {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AccessApi => "api",
            Self::RefreshToken => "token.refresh",
        }
    }

    pub fn json_array(self) -> String {
        format!("[\"{}\"]", self.as_str())
    }
}
