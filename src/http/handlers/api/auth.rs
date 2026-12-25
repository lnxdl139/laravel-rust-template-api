use crate::actions::auth as auth_actions;
use crate::auth::guards::resolve_token_from_request;
use crate::data::LoginResult;
use crate::enums::{AuthGuard, TokenAbility};
use crate::exceptions::{ApiException, AuthException};
use crate::http::middleware::set_locale;
use crate::http::requests::{ForgotPasswordInput, LoginInput, RegisterInput, ResetPasswordInput, VerifyEmailInput};
use crate::http::resources::{ApiResource, MfaChallengeResource, TokenResource};
use crate::models::{Account, User};
use crate::support::http::{SignedLink, SignedLinkError, resolve_device_name};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{IntoResponse, Request, Response, StatusCode};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

pub const DEVICE_TOKEN_HEADER: &str = "x-device-token";

fn api_err(err: ApiException) -> laravel::Error {
    laravel::Error::new(err.status, err)
}

/// Register a new user account.
#[utoipa::path(
    tag = "User Auth",
    post,
    path = "/api/auth/register",
    request_body = crate::http::requests::RegisterInput,
    responses(
        (status = 201, description = "User registered; token pair returned", body = crate::http::resources::TokenResource),
        (status = 409, description = "Email already in use", body = crate::docs::ErrorEnvelope),
        (status = 422, description = "Validation failed", body = crate::docs::ErrorEnvelope),
        (status = 500, description = "Internal server error", body = crate::docs::ErrorEnvelope),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn register(input: ValidRequest<RegisterInput>) -> laravel::Result<Response> {
    let request = input.request();
    let locale = set_locale::resolve_from_request(request);
    let device_name = resolve_device_name(input.device_name.as_deref(), request.header("user-agent"));
    let ip = request.ip().to_string();
    let user_agent = request.header("user-agent").map(str::to_owned);

    let tokens = db::transaction(async |_| {
        let (_, pair) = auth_actions::register_user::run(
            &input.name,
            &input.email,
            input.password.as_str(),
            &device_name,
            Some(&ip),
            user_agent.as_deref(),
            locale,
        )
        .await?;
        Ok(pair)
    })
    .await?;

    Ok(ApiResource::created(TokenResource::from_pair(&tokens)).into_response())
}

/// Authenticate a user with email and password.
#[utoipa::path(
    tag = "User Auth",
    post,
    path = "/api/auth/login",
    request_body = crate::http::requests::LoginInput,
    responses(
        (status = 200, description = "Token pair returned, or MFA challenge if required", content(
            (crate::http::resources::TokenResource = "application/json"),
            (crate::http::resources::MfaChallengeResource = "application/json"),
        )),
        (status = 401, description = "Invalid credentials", body = crate::docs::ErrorEnvelope),
        (status = 500, description = "Internal server error", body = crate::docs::ErrorEnvelope),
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
            AuthGuard::User,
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

/// Refresh access and refresh tokens.
#[utoipa::path(
    tag = "User Auth",
    post,
    path = "/api/auth/refresh",
    responses(
        (status = 200, description = "Fresh token pair", body = crate::http::resources::TokenResource),
        (status = 401, description = "Invalid refresh token", body = crate::docs::ErrorEnvelope),
        (status = 500, description = "Internal server error", body = crate::docs::ErrorEnvelope),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn refresh(request: Request) -> laravel::Result<Response> {
    let token = resolve_token_from_request(&request, AuthGuard::User, TokenAbility::RefreshToken)
        .await?
        .ok_or_else(|| api_err(AuthException::invalid_refresh_token()))?;

    let ip = request.ip().to_string();
    let user_agent = request.header("user-agent").map(str::to_owned);

    let pair = db::transaction(async |_| {
        auth_actions::refresh_token::run(AuthGuard::User, &token, Some(&ip), user_agent.as_deref())
            .await
            .map_err(api_err)
    })
    .await?;

    Ok(ApiResource::make(TokenResource::from_pair(&pair)).into_response())
}

/// Logout the current user (revoke current session).
#[utoipa::path(
    tag = "User Auth",
    post,
    path = "/api/auth/logout",
    responses(
        (status = 204, description = "Logged out successfully"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn logout(user: Authenticated<User>, request: Request) -> laravel::Result<Response> {
    if let Some(token) = resolve_token_from_request(&request, AuthGuard::User, TokenAbility::AccessApi).await? {
        let account = Account::User((*user).clone());
        db::transaction(async |_| auth_actions::revoke_current_session::run(&account, &token).await).await?;
    }

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

/// Logout the current user from all devices (revoke all sessions).
#[utoipa::path(
    tag = "User Auth",
    post,
    path = "/api/auth/logout-all",
    responses(
        (status = 204, description = "Logged out from all devices"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn logout_all(user: Authenticated<User>) -> laravel::Result<Response> {
    let account = Account::User((*user).clone());
    db::transaction(async |_| auth_actions::logout_everywhere::run(&account).await).await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

/// Verify user's email address using a signed link.
#[utoipa::path(
    tag = "User Auth",
    get,
    path = "/api/auth/email/verify",
    params(
        ("id" = i64, Query, description = "User ID"),
        ("hash" = String, Query, description = "Verification hash"),
        ("expires" = i64, Query, description = "Expiration timestamp"),
        ("signature" = String, Query, description = "Signature"),
    ),
    responses(
        (status = 204, description = "Email verified successfully"),
        (status = 400, description = "Invalid or expired verification link", body = crate::docs::ErrorEnvelope),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn verify_email(Valid(input): Valid<VerifyEmailInput>) -> laravel::Result<Response> {
    let cfg = laravel::config();
    let key = cfg.app.key.as_deref().unwrap_or("");
    SignedLink::verify_params(
        key,
        &cfg.app.previous_keys,
        "/api/auth/email/verify",
        input.id,
        &input.hash,
        input.expires,
        &input.signature,
        std::time::SystemTime::try_from(laravel::now().timestamp()).unwrap_or(std::time::SystemTime::UNIX_EPOCH),
    )
    .map_err(|err| match err {
        SignedLinkError::Invalid => api_err(AuthException::invalid_verification_link()),
        SignedLinkError::Expired => api_err(AuthException::verification_link_expired()),
    })?;

    let mut user = User::query()
        .filter(User::id.eq(u64::try_from(input.id).unwrap_or_default()) & User::deleted_at.is_null())
        .first_or_fail()
        .await?;

    db::transaction(async |_| {
        auth_actions::verify_email::run(&mut user, &input.hash)
            .await
            .map_err(api_err)
    })
    .await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

/// Resend email verification link to the authenticated user.
#[utoipa::path(
    tag = "User Auth",
    post,
    path = "/api/auth/email/resend",
    responses(
        (status = 202, description = "Verification email sent"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn resend_verification(user: Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(&request);
    auth_actions::resend_verification_email::run(&user, locale)
        .await
        .map_err(api_err)?;

    Ok((StatusCode::ACCEPTED, ()).into_response())
}

/// Request a password reset link for the given email.
#[utoipa::path(
    tag = "User Auth",
    post,
    path = "/api/auth/password/forgot",
    request_body = crate::http::requests::ForgotPasswordInput,
    responses(
        (status = 202, description = "Password reset email sent"),
        (status = 422, description = "Validation failed", body = crate::docs::ErrorEnvelope),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn forgot_password(input: ValidRequest<ForgotPasswordInput>) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(input.request());
    auth_actions::send_password_reset_link::run(AuthGuard::User, &input.email, locale).await?;
    Ok((StatusCode::ACCEPTED, ()).into_response())
}

/// Reset user password using a token (from the email link).
#[utoipa::path(
    tag = "User Auth",
    post,
    path = "/api/auth/password/reset",
    request_body = crate::http::requests::ResetPasswordInput,
    responses(
        (status = 204, description = "Password reset successfully"),
        (status = 400, description = "Invalid or expired reset token", body = crate::docs::ErrorEnvelope),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn reset_password(Valid(input): Valid<ResetPasswordInput>) -> laravel::Result<Response> {
    db::transaction(async |_| {
        auth_actions::reset_password::run(AuthGuard::User, &input.email, &input.token, input.password.as_str())
            .await
            .map_err(api_err)
    })
    .await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}
