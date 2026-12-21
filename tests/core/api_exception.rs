use std::error::Error;

use app::exceptions::ApiException;
use http_body_util::BodyExt;
use laravel::http::{IntoResponse, Response, StatusCode, header};
use serde_json::{Value, json};

async fn decode(response: Response) -> (StatusCode, Option<String>, Value) {
    let status = response.status();
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let bytes = response
        .into_http()
        .into_body()
        .collect()
        .await
        .expect("error body")
        .to_bytes();
    let body = serde_json::from_slice(&bytes).expect("error body is json");

    (status, content_type, body)
}

fn assert_error(error: &ApiException, code: &str, status: u16, message: &str) {
    assert_eq!(error.code, code);
    assert_eq!(error.status, status);
    assert_eq!(error.message, message);
    assert_eq!(error.to_string(), message);
    assert!(error.source().is_none());
}
#[test]
fn constructors_keep_the_code_status_and_message() {
    assert_error(
        &ApiException::new("custom", 418, "short and stout".to_owned()),
        "custom",
        418,
        "short and stout",
    );
    assert_error(
        &ApiException::bad_request("invalid", "missing name"),
        "invalid",
        400,
        "missing name",
    );
    assert_error(
        &ApiException::unauthorized("signed_out", "sign in"),
        "signed_out",
        401,
        "sign in",
    );
    assert_error(
        &ApiException::forbidden("denied", "not allowed"),
        "denied",
        403,
        "not allowed",
    );
    assert_error(&ApiException::not_found("missing", "gone"), "missing", 404, "gone");
    assert_error(
        &ApiException::conflict("email_taken", "already used"),
        "email_taken",
        409,
        "already used",
    );
    assert_error(
        &ApiException::too_many_requests("slow_down", "try later"),
        "slow_down",
        429,
        "try later",
    );
    assert_error(
        &ApiException::service_unavailable("down", "try later"),
        "down",
        503,
        "try later",
    );
}

#[tokio::test]
async fn the_response_is_json_with_only_the_code_and_message() {
    let (status, content_type, body) =
        decode(ApiException::conflict("email_taken", "already used").into_response()).await;

    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(content_type.as_deref(), Some("application/json"));
    assert_eq!(body["code"], json!("email_taken"));
    assert_eq!(body["message"], json!("already used"));
}

#[tokio::test]
async fn an_unknown_status_becomes_500() {
    let (status, _, body) = decode(ApiException::new("broken", 0, "no such status".into()).into_response()).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body["code"], json!("broken"));
    assert_eq!(body["message"], json!("no such status"));
}
