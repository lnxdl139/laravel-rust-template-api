use std::collections::BTreeMap;
use std::fmt::Debug;

use laravel::errors::Errors;
use laravel::http::{IntoResponse, Json, Request, Response, StatusCode};
use laravel::rate_limit::TooManyAttempts;
use laravel::validation::InvalidInput;
use serde::Serialize;
use thiserror::Error;

use crate::http::middleware::{assign_request_id, set_locale};
use crate::lang::{self, Locale};

#[derive(Debug, Clone, Error)]
#[error("{message}")]
pub struct ApiException {
    pub code: &'static str,
    pub status: u16,
    pub message: String,
    pub(crate) localized: bool,
}

#[derive(Serialize)]
pub struct ErrorEnvelope {
    pub message: String,
    pub code: String,
    pub errors: BTreeMap<String, Vec<String>>,
    pub request_id: String,
}

impl ApiException {
    pub const fn new(code: &'static str, status: u16, message: String) -> Self {
        Self {
            code,
            status,
            message,
            localized: false,
        }
    }

    pub fn localized(code: &'static str, status: u16) -> Self {
        Self {
            code,
            status,
            message: lang::error_message(Locale::En, code, &[]),
            localized: true,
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

    pub fn message_for(&self, locale: Locale) -> String {
        if self.localized {
            lang::error_message(locale, self.code, &[])
        } else {
            self.message.clone()
        }
    }
}

impl IntoResponse for ApiException {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let request_id = assign_request_id::new_request_id();
        let body = Json(ErrorEnvelope {
            message: self.message,
            code: self.code.to_owned(),
            errors: BTreeMap::new(),
            request_id: request_id.clone(),
        });

        (status, body)
            .into_response()
            .with_header(assign_request_id::HEADER, request_id)
    }
}

/// Logs the underlying error and turns it into a generic 500 response.
pub trait OrServerError<T> {
    fn or_500(self) -> Result<T, ApiException>;
}

impl<T, E: Debug> OrServerError<T> for Result<T, E> {
    #[track_caller]
    fn or_500(self) -> Result<T, ApiException> {
        // A match instead of a closure keeps the caller location.
        match self {
            Ok(value) => Ok(value),
            Err(error) => {
                let location = std::panic::Location::caller();
                tracing::error!(?error, %location, "server error");
                Err(ApiException::localized("server.error", 500))
            }
        }
    }
}

/// Business errors raised by authentication flows.
pub struct AuthException;

impl AuthException {
    pub fn invalid_credentials() -> ApiException {
        ApiException::localized("auth.invalid_credentials", 401)
    }

    pub fn account_disabled() -> ApiException {
        ApiException::localized("auth.account_disabled", 403)
    }

    pub fn invalid_refresh_token() -> ApiException {
        ApiException::localized("auth.invalid_refresh_token", 401)
    }

    pub fn email_not_verified() -> ApiException {
        ApiException::localized("auth.email_not_verified", 403)
    }

    pub fn email_already_verified() -> ApiException {
        ApiException::localized("auth.email_already_verified", 409)
    }

    pub fn invalid_verification_link() -> ApiException {
        ApiException::localized("auth.invalid_verification_link", 400)
    }

    pub fn verification_link_expired() -> ApiException {
        ApiException::localized("auth.verification_link_expired", 400)
    }

    pub fn invalid_reset_token() -> ApiException {
        ApiException::localized("auth.invalid_reset_token", 400)
    }
}

/// Business errors raised by self-service account flows.
pub struct AccountException;

impl AccountException {
    pub fn email_change_link_invalid() -> ApiException {
        ApiException::localized("account.email_change_link_invalid", 400)
    }

    pub fn email_change_link_expired() -> ApiException {
        ApiException::localized("account.email_change_link_expired", 400)
    }

    pub fn email_taken() -> ApiException {
        ApiException::localized("account.email_taken", 409)
    }

    pub fn no_pending_email_change() -> ApiException {
        ApiException::localized("account.no_pending_email_change", 409)
    }
}

/// Business errors raised by manager management.
pub struct ManagerException;

impl ManagerException {
    pub fn last_active_super_manager() -> ApiException {
        ApiException::localized("manager.last_active_super_manager", 409)
    }
}

/// Business errors raised by multi-factor authentication flows.
pub struct MfaException;

impl MfaException {
    pub fn challenge_expired() -> ApiException {
        ApiException::localized("mfa.challenge_expired", 401)
    }

    pub fn invalid_code() -> ApiException {
        ApiException::localized("mfa.invalid_code", 400)
    }

    pub fn too_many_attempts() -> ApiException {
        ApiException::localized("mfa.too_many_attempts", 429)
    }

    pub fn method_not_available() -> ApiException {
        ApiException::localized("mfa.method_not_available", 400)
    }

    pub fn totp_already_enabled() -> ApiException {
        ApiException::localized("mfa.totp_already_enabled", 409)
    }

    pub fn totp_not_pending() -> ApiException {
        ApiException::localized("mfa.totp_not_pending", 409)
    }

    pub fn totp_not_enabled() -> ApiException {
        ApiException::localized("mfa.totp_not_enabled", 409)
    }

    pub fn email_otp_already_enabled() -> ApiException {
        ApiException::localized("mfa.email_otp_already_enabled", 409)
    }

    pub fn email_otp_not_enabled() -> ApiException {
        ApiException::localized("mfa.email_otp_not_enabled", 409)
    }

    pub fn email_otp_not_allowed_with_strong_factor() -> ApiException {
        ApiException::localized("mfa.email_otp_not_allowed_with_strong_factor", 409)
    }
}

fn should_render_api_envelope(request: &Request) -> bool {
    let path = request.path();
    path == "/api" || path.starts_with("/api/") || request.expects_json()
}

fn envelope_response(
    request: &Request,
    status: StatusCode,
    code: &str,
    message: String,
    errors: BTreeMap<String, Vec<String>>,
) -> Response {
    let request_id = assign_request_id::resolve_from_request(request);
    let body = Json(ErrorEnvelope {
        message,
        code: code.to_owned(),
        errors,
        request_id: request_id.clone(),
    });

    (status, body)
        .into_response()
        .with_header(assign_request_id::HEADER, request_id)
}

fn status_code_key(status: StatusCode) -> Option<&'static str> {
    match status.as_u16() {
        401 => Some("auth.unauthenticated"),
        403 => Some("auth.forbidden"),
        404 => Some("resource.not_found"),
        405 => Some("request.method_not_allowed"),
        429 => Some("request.too_many"),
        _ => None,
    }
}

pub fn register_error_handlers(errors: &mut Errors) {
    errors.dont_report::<ApiException>();
    errors.dont_report::<InvalidInput>();

    errors.render(|err: &ApiException, request, _status| {
        if !should_render_api_envelope(request) {
            return None;
        }
        let status = StatusCode::from_u16(err.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let locale = set_locale::resolve_from_request(request);
        let msg = err.message_for(locale);
        Some(envelope_response(request, status, err.code, msg, BTreeMap::new()))
    });

    errors.render(|err: &InvalidInput, request, _status| {
        if !should_render_api_envelope(request) {
            return None;
        }
        let locale = set_locale::resolve_from_request(request);
        let mut map = BTreeMap::new();
        for (field, msgs) in err.errors() {
            map.insert(field.clone(), msgs.clone());
        }
        Some(envelope_response(
            request,
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation.failed",
            lang::error_message(locale, "validation.failed", &[]),
            map,
        ))
    });

    errors.render(|err: &TooManyAttempts, request, status| {
        if !should_render_api_envelope(request) {
            return None;
        }
        let locale = set_locale::resolve_from_request(request);
        let seconds = err.retry_after().as_secs().max(1).to_string();
        let message = lang::error_message(locale, "request.too_many", &[("seconds", seconds.clone())]);
        Some(
            envelope_response(request, status, "request.too_many", message, BTreeMap::new())
                .with_header("Retry-After", seconds),
        )
    });

    errors.respond(|response, error, request| {
        if !should_render_api_envelope(request) {
            return response;
        }

        // Responses already rendered by ApiException/InvalidInput/TooManyAttempts carry X-Request-Id...
        if error.is::<ApiException>() || error.is::<InvalidInput>() || error.is::<TooManyAttempts>() {
            return response;
        }

        let status = response.status();
        let locale = set_locale::resolve_from_request(request);
        let debug = laravel::config().app.debug;

        let (code, message) = if status.is_server_error() {
            let msg = if debug {
                error.to_string()
            } else {
                lang::error_message(locale, "server.error", &[])
            };
            ("server.error", msg)
        } else if let Some(key) = status_code_key(status) {
            (key, lang::error_message(locale, key, &[]))
        } else {
            let raw = error.to_string();
            let msg = if debug && !raw.is_empty() {
                raw
            } else {
                lang::error_message(locale, "request.error", &[])
            };
            ("request.error", msg)
        };

        let mut rebuilt = envelope_response(request, status, code, message, BTreeMap::new());
        // Snapshot first, so repeated headers such as Set-Cookie are all copied.
        let existing: Vec<_> = rebuilt.headers().keys().cloned().collect();
        for (name, value) in response.headers() {
            if !existing.contains(name) && name.as_str() != "content-type" && name.as_str() != "content-length" {
                rebuilt.headers_mut().append(name.clone(), value.clone());
            }
        }
        rebuilt
    });
}
