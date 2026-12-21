use laravel::validation::{Field, RuleError, ValidationRule};

pub struct ExactDigits(pub usize);

impl ValidationRule for ExactDigits {
    #[allow(clippy::unused_async_trait_impl)]
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(raw) = field.value.and_then(|v| v.as_str()) else {
            return Err(field.reject("The :attribute field must be :digits digits."));
        };

        if raw.len() == self.0 && raw.bytes().all(|b| b.is_ascii_digit()) {
            Ok(())
        } else {
            Err(RuleError::invalid(format!(
                "The {} field must be {} digits.",
                field.name, self.0
            )))
        }
    }
}
