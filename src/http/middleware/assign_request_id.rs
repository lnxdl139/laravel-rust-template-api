use laravel::http::{HeaderValue, Next, middleware};
use laravel::prelude::*;
use uuid::Uuid;

pub const HEADER: &str = "X-Request-Id";

#[derive(Clone, Debug)]
pub struct RequestId(pub String);

pub fn new_request_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn is_valid_request_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

pub fn resolve_from_request(request: &Request) -> String {
    if let Some(existing) = request.extension::<RequestId>() {
        return existing.0.clone();
    }

    if let Some(incoming) = request.header("x-request-id")
        && is_valid_request_id(incoming)
    {
        return incoming.to_owned();
    }

    new_request_id()
}

#[middleware]
pub async fn assign_request_id(mut request: Request, next: Next) -> Response {
    let request_id = resolve_from_request(&request);
    request.extensions_mut().insert(RequestId(request_id.clone()));

    if let Ok(header_val) = HeaderValue::from_str(&request_id) {
        request.headers_mut().insert("x-request-id", header_val);
    }

    next.run(request).await.with_header(HEADER, request_id)
}
