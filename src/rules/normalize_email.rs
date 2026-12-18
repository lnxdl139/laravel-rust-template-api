use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde_json::Value;

pub fn normalize_email(email: &str) -> String {
    email.trim().to_ascii_lowercase()
}

#[middleware]
pub async fn normalize_email_input(mut request: Request, next: Next) -> Response {
    request.transform_input(|input| {
        if let Some(Value::String(email)) = input.get_mut("email") {
            let normalized = normalize_email(email);
            *email = normalized;
        }
    });

    next.run(request).await
}
