#![allow(dead_code)]

use laravel::testing::prelude::*;
use serde_json::json;

pub async fn send_as_token(app: &Application, method: &str, path: &str, token: &str) -> laravel::testing::TestResponse {
    let request = match method {
        "GET" => app.get(path),
        "POST" => app.post(path),
        "PUT" => app.put(path),
        "PATCH" => app.patch(path),
        "DELETE" => app.delete(path),
        other => panic!("unsupported HTTP method for token request: {other}"),
    };

    if method == "GET" {
        request.token(token).await
    } else {
        request
            .header("accept", "application/json")
            .json(json!({ "malformed": ["not", "valid", 123] }))
            .token(token)
            .await
    }
}

/// Sends a request as a guest with a malformed body to prove route authentication
/// rejects it before input validation runs.
pub async fn assert_guest_unauthorized(app: &Application, method: &str, path: &str) {
    let request = match method {
        "GET" => app.get(path),
        "POST" => app.post(path),
        "PUT" => app.put(path),
        "PATCH" => app.patch(path),
        "DELETE" => app.delete(path),
        other => panic!("unsupported HTTP method for guest check: {other}"),
    };

    let response = if method == "GET" {
        request.await
    } else {
        request
            .header("accept", "application/json")
            .json(json!({ "malformed": ["not", "valid", 123] }))
            .await
    };

    response.assert_unauthorized();
}
