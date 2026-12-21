use laravel::prelude::*;
use serde::{Deserialize, Serialize};

/// Roles seeded by `RoleSeeder` (guard `manager`). Users have no roles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ManagerRole {
    SuperManager,
    Manager,
}

impl ManagerRole {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SuperManager => "super_manager",
            Self::Manager => "manager",
        }
    }

    pub const fn values() -> [&'static str; 2] {
        ["super_manager", "manager"]
    }
}
