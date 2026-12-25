use laravel::http::{IntoResponse, Json, Response, StatusCode};
use laravel::{cache, db, storage};
use serde_json::{Map, Value, json};

use crate::docs::HealthResponse;

/// Health check for database, cache, and storage.
#[utoipa::path(
    tag = "System",
    get,
    path = "/health",
    responses(
        (status = 200, description = "Service is healthy", body = HealthResponse),
        (status = 503, description = "Service unavailable", body = HealthResponse),
    ),
)]
pub async fn show() -> Response {
    let db_ok = db::query!("SELECT 1").select_one().await.is_ok();

    let cache_ok = cache::has(".health-check").await.is_ok();
    let storage_ok = storage::exists(".health-check").await.is_ok();

    let mut checks = Map::new();
    checks.insert(
        "database".to_owned(),
        Value::String(if db_ok { "ok" } else { "fail" }.to_owned()),
    );
    checks.insert(
        "cache".to_owned(),
        Value::String(if cache_ok { "ok" } else { "fail" }.to_owned()),
    );
    checks.insert(
        "storage".to_owned(),
        Value::String(if storage_ok { "ok" } else { "fail" }.to_owned()),
    );

    let healthy = db_ok && cache_ok && storage_ok;
    let status = if healthy {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    (
        status,
        Json(json!({
            "status": if healthy { "ok" } else { "fail" },
            "checks": checks,
        })),
    )
        .into_response()
}
