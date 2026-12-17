use laravel::http::{HeaderValue, Next, middleware};
use laravel::prelude::*;

#[middleware]
pub async fn force_json_response(mut request: Request, next: Next) -> Response {
    request
        .headers_mut()
        .insert("accept", HeaderValue::from_static("application/json"));

    next.run(request).await
}
