use laravel::validation::{Field, RuleError, ValidationRule};

use crate::enums::MfaMethod;

pub struct ChallengeMfaMethodRule;

impl ValidationRule for ChallengeMfaMethodRule {
    #[allow(clippy::unused_async_trait_impl)]
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(raw) = field.value.and_then(|v| v.as_str()) else {
            return Err(field.reject("The selected :attribute is invalid."));
        };

        match MfaMethod::from_str_value(raw) {
            Some(_) => Ok(()),
            None => Err(field.reject("The selected :attribute is invalid.")),
        }
    }
}
