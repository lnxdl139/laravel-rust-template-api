use laravel::http::{IntoResponse, Json, Response, StatusCode};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, Error)]
#[error("{message}")]
pub struct ApiException {
    pub code: &'static str,
    pub status: u16,
    pub message: String,
}

#[derive(Serialize)]
struct ErrorPayload {
    code: &'static str,
    message: String,
}

impl ApiException {
    pub const fn new(code: &'static str, status: u16, message: String) -> Self {
        Self {
            code,
            status,
            message,
        }
    }

    pub fn bad_request(code: &'static str, msg: impl Into<String>) -> Self {
        Self::new(code, 400, msg.into())
    }

    pub fn unauthorized(code: &'static str, msg: impl Into<String>) -> Self {
        Self::new(code, 401, msg.into())
    }

    pub fn forbidden(code: &'static str, msg: impl Into<String>) -> Self {
        Self::new(code, 403, msg.into())
    }

    pub fn not_found(code: &'static str, msg: impl Into<String>) -> Self {
        Self::new(code, 404, msg.into())
    }

    pub fn conflict(code: &'static str, msg: impl Into<String>) -> Self {
        Self::new(code, 409, msg.into())
    }

    pub fn too_many_requests(code: &'static str, msg: impl Into<String>) -> Self {
        Self::new(code, 429, msg.into())
    }

    pub fn service_unavailable(code: &'static str, msg: impl Into<String>) -> Self {
        Self::new(code, 503, msg.into())
    }
}

impl IntoResponse for ApiException {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let body = Json(ErrorPayload {
            code: self.code,
            message: self.message,
        });

        (status, body).into_response()
    }
}