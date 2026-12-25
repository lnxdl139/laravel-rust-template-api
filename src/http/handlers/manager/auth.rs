use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{IntoResponse, Request, Response, StatusCode};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::auth as auth_actions;
use crate::auth::guards::resolve_token_from_request;
use crate::data::LoginResult;
use crate::enums::{AuthGuard, TokenAbility};
use crate::exceptions::{ApiException, AuthException};
use crate::http::handlers::api::auth::DEVICE_TOKEN_HEADER;
use crate::http::middleware::set_locale;
use crate::http::requests::{ForgotPasswordInput, LoginInput, ResetPasswordInput};
use crate::http::resources::{ApiResource, MfaChallengeResource, TokenResource};
use crate::models::{Account, Manager};
use crate::support::http::resolve_device_name;

fn api_err(err: ApiException) -> laravel::Error {
    laravel::Error::new(err.status, err)
}

/// Authenticate a manager with email and password.
#[utoipa::path(
    tag = "Manager Auth",
    post,
    path = "/api/manager/auth/login",
    request_body = crate::http::requests::LoginInput,
    responses(
        (status = 200, description = "Token pair returned, or MFA challenge if required", content(
            (crate::http::resources::TokenResource = "application/json"),
            (crate::http::resources::MfaChallengeResource = "application/json"),
        )),
        (status = 401, description = "Invalid credentials", body = crate::docs::ErrorEnvelope),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn login(input: ValidRequest<LoginInput>) -> laravel::Result<Response> {
    let request = input.request();
    let device_name = resolve_device_name(input.device_name.as_deref(), request.header("user-agent"));
    let trusted_device = request.header(DEVICE_TOKEN_HEADER).map(str::to_owned);
    let ip = request.ip().to_string();
    let user_agent = request.header("user-agent").map(str::to_owned);

    let result = db::transaction(async |_| {
        auth_actions::login::run(
            AuthGuard::Manager,
            &input.email,
            input.password.as_str(),
            &device_name,
            trusted_device.as_deref(),
            Some(&ip),
            user_agent.as_deref(),
        )
        .await
        .map_err(api_err)
    })
    .await?;

    match result {
        LoginResult::Challenge(c) => Ok(ApiResource::make(MfaChallengeResource::from(&c)).into_response()),
        LoginResult::Tokens(pair) => Ok(ApiResource::make(TokenResource::from_pair(&pair)).into_response()),
    }
}

/// Refresh access and refresh tokens for manager.
#[utoipa::path(
    tag = "Manager Auth",
    post,
    path = "/api/manager/auth/refresh",
    responses(
        (status = 200, description = "Fresh token pair", body = crate::http::resources::TokenResource),
        (status = 401, description = "Invalid refresh token", body = crate::docs::ErrorEnvelope),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn refresh(request: Request) -> laravel::Result<Response> {
    let token = resolve_token_from_request(&request, AuthGuard::Manager, TokenAbility::RefreshToken)
        .await?
        .ok_or_else(|| api_err(AuthException::invalid_refresh_token()))?;

    let ip = request.ip().to_string();
    let user_agent = request.header("user-agent").map(str::to_owned);

    let pair = db::transaction(async |_| {
        auth_actions::refresh_token::run(AuthGuard::Manager, &token, Some(&ip), user_agent.as_deref())
            .await
            .map_err(api_err)
    })
    .await?;

    Ok(ApiResource::make(TokenResource::from_pair(&pair)).into_response())
}

/// Logout the current manager (revoke current session).
#[utoipa::path(
    tag = "Manager Auth",
    post,
    path = "/api/manager/auth/logout",
    responses(
        (status = 204, description = "Logged out successfully"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn logout(manager: Authenticated<Manager>, request: Request) -> laravel::Result<Response> {
    if let Some(token) = resolve_token_from_request(&request, AuthGuard::Manager, TokenAbility::AccessApi).await? {
        let account = Account::Manager((*manager).clone());
        db::transaction(async |_| auth_actions::revoke_current_session::run(&account, &token).await).await?;
    }

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

/// Logout the current manager from all devices (revoke all sessions).
#[utoipa::path(
    tag = "Manager Auth",
    post,
    path = "/api/manager/auth/logout-all",
    responses(
        (status = 204, description = "Logged out from all devices"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn logout_all(manager: Authenticated<Manager>) -> laravel::Result<Response> {
    let account = Account::Manager((*manager).clone());
    db::transaction(async |_| auth_actions::logout_everywhere::run(&account).await).await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

/// Request a password reset link for manager.
#[utoipa::path(
    tag = "Manager Auth",
    post,
    path = "/api/manager/auth/password/forgot",
    request_body = crate::http::requests::ForgotPasswordInput,
    responses(
        (status = 202, description = "Password reset email sent"),
        (status = 422, description = "Validation failed", body = crate::docs::ErrorEnvelope),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn forgot_password(input: ValidRequest<ForgotPasswordInput>) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(input.request());
    auth_actions::send_password_reset_link::run(AuthGuard::Manager, &input.email, locale).await?;
    Ok((StatusCode::ACCEPTED, ()).into_response())
}

/// Reset manager password using a token (from the email link).
#[utoipa::path(
    tag = "Manager Auth",
    post,
    path = "/api/manager/auth/password/reset",
    request_body = crate::http::requests::ResetPasswordInput,
    responses(
        (status = 204, description = "Password reset successfully"),
        (status = 400, description = "Invalid or expired reset token", body = crate::docs::ErrorEnvelope),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn reset_password(Valid(input): Valid<ResetPasswordInput>) -> laravel::Result<Response> {
    db::transaction(async |_| {
        auth_actions::reset_password::run(AuthGuard::Manager, &input.email, &input.token, input.password.as_str())
            .await
            .map_err(api_err)
    })
    .await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}
