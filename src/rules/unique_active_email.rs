// use laravel::prelude::*;
use laravel::validation::{Field, RuleError, ValidationRule};

use crate::enums::AuthGuard;
use crate::models::{Manager, User};

/// Ensures no active (non-soft-deleted) account in `guard` holds this email.
pub struct UniqueActiveEmail {
    pub guard: AuthGuard,
    pub ignore_id: Option<u64>,
}

impl UniqueActiveEmail {
    pub const fn for_users(ignore_id: Option<u64>) -> Self {
        Self {
            guard: AuthGuard::User,
            ignore_id,
        }
    }

    pub const fn for_managers(ignore_id: Option<u64>) -> Self {
        Self {
            guard: AuthGuard::Manager,
            ignore_id,
        }
    }
}

impl ValidationRule for UniqueActiveEmail {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(raw) = field.value.and_then(|v| v.as_str()) else {
            return Ok(());
        };

        let email = super::normalize_email(raw);
        if email.is_empty() {
            return Ok(());
        }

        let exists = match (self.guard, self.ignore_id) {
            (AuthGuard::User, Some(ignore)) => {
                User::query()
                    .filter(User::email.eq(&email) & User::deleted_at.is_null() & User::id.ne(ignore))
                    .exists()
                    .await?
            }
            (AuthGuard::User, None) => {
                User::query()
                    .filter(User::email.eq(&email) & User::deleted_at.is_null())
                    .exists()
                    .await?
            }
            (AuthGuard::Manager, Some(ignore)) => {
                Manager::query()
                    .filter(Manager::email.eq(&email) & Manager::deleted_at.is_null() & Manager::id.ne(ignore))
                    .exists()
                    .await?
            }
            (AuthGuard::Manager, None) => {
                Manager::query()
                    .filter(Manager::email.eq(&email) & Manager::deleted_at.is_null())
                    .exists()
                    .await?
            }
        };

        if exists {
            return Err(field.reject("The :attribute has already been taken."));
        }

        Ok(())
    }
}
