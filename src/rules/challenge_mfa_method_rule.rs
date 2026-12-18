use laravel::validation::{Field, RuleError, ValidationRule};
use crate::enums::MfaMethod;

pub struct ChallengeMfaMethodRule;

impl ValidationRule for ChallengeMfaMethodRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(raw) = field.value.and_then(|v| v.as_str()) else {
            return Err(field.reject("The selected :attribute is invalid."));
        };

        match MfaMethod::from_str_value(raw) {
            Some(MfaMethod::Totp | MfaMethod::Email | MfaMethod::RecoveryCode) => Ok(()),
            _ => Err(field.reject("The selected :attribute is invalid.")),
        }
    }
}
