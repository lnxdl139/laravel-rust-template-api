// use laravel::prelude::*;
use serde::{Deserialize, Serialize};

/// The two sites of the API and the guard/model behind each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AuthGuard {
    User,
    Manager,
}

impl AuthGuard {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Manager => "manager",
        }
    }

    pub const fn morph_type(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Manager => "manager",
        }
    }

    pub const fn broker(self) -> &'static str {
        match self {
            Self::User => "users",
            Self::Manager => "managers",
        }
    }

    pub const fn password_reset_table(self) -> &'static str {
        match self {
            Self::User => "password_reset_tokens",
            Self::Manager => "manager_password_reset_tokens",
        }
    }

    pub const fn frontend_prefix(self) -> &'static str {
        match self {
            Self::User => "",
            Self::Manager => "/manager",
        }
    }

    pub const fn values() -> [&'static str; 2] {
        ["user", "manager"]
    }
}
