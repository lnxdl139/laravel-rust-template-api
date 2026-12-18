use laravel::validation::{Field, RuleError, ValidationRule};
use serde_json::Value;

pub struct NonEmptyObjectJson;

impl ValidationRule for NonEmptyObjectJson {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(val) = field.value else {
            return Err(field.reject("The :attribute field is required."));
        };

        if let Some(obj) = val.as_object()
            && !obj.is_empty()
        {
            return Ok(());
        }

        if let Some(raw) = val.as_str()
            && let Ok(parsed) = serde_json::from_str::<Value>(raw)
            && parsed.as_object().is_some_and(|o| !o.is_empty())
        {
            return Ok(());
        }

        Err(field.reject("The :attribute field must be a valid credential payload."))
    }
}
