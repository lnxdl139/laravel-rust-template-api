use laravel::prelude::*;
use serde::{Deserialize, Serialize};

/// Whether an account may sign in. Suspended accounts keep their data but get no tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum UserStatus {
    #[default]
    Active,
    Suspended,
}

impl UserStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Suspended => "suspended",
        }
    }

    pub const fn values() -> [&'static str; 2] {
        ["active", "suspended"]
    }
}
