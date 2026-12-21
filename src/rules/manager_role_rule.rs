use crate::enums::ManagerRole;
use laravel::validation::{Field, RuleError, ValidationRule};

pub struct ManagerRoleRule;

impl ValidationRule for ManagerRoleRule {
    #[allow(clippy::unused_async_trait_impl)]
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(raw) = field.value.and_then(|v| v.as_str()) else {
            return Err(field.reject("The selected :attribute is invalid."));
        };

        if ManagerRole::values().contains(&raw) {
            Ok(())
        } else {
            Err(field.reject("The selected :attribute is invalid."))
        }
    }
}
