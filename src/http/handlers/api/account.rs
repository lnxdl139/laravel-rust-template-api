use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{IntoResponse, Request, Response, StatusCode};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::account as account_actions;
use crate::actions::auth as auth_actions;
use crate::auth::guards::resolve_token_from_request;
use crate::enums::{AuthGuard, TokenAbility};
use crate::exceptions::{AccountException, ApiException};
use crate::http::middleware::set_locale;
use crate::http::requests::{
    ConfirmEmailChangeInput, ConfirmPasswordInput, UpdatePasswordInput, UpdateUserProfileInput, validated_query,
};
use crate::http::resources::{ApiResource, PaginationMeta, SessionResource, serialize_user};
use crate::models::{Account, User};
use crate::queries::{SessionQuery, session_query_spec};
use crate::support::http::{SignedLink, SignedLinkError};

fn api_err(err: ApiException) -> laravel::Error {
    laravel::Error::new(err.status, err)
}

/// Get the authenticated user's profile.
#[utoipa::path(
    tag = "User Account",
    get,
    path = "/api/account/profile",
    responses(
        (status = 200, description = "User profile", body = serde_json::Value),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn show_profile(user: Authenticated<User>) -> laravel::Result<Response> {
    Ok(ApiResource::make(serialize_user(&user, true, None)).into_response())
}

/// Update the authenticated user's profile (name and/or email).
#[utoipa::path(
    tag = "User Account",
    put,
    path = "/api/account/profile",
    request_body = crate::http::requests::UpdateUserProfileInput,
    responses(
        (status = 200, description = "Updated user profile", body = serde_json::Value),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
        (status = 422, description = "Validation failed", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn update_profile(
    user: Authenticated<User>,
    input: ValidRequest<UpdateUserProfileInput>,
) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(input.request());
    let mut target = (*user).clone();

    db::transaction(async |_| {
        account_actions::update_user_profile::run(
            &mut target,
            input.name.present().map(String::as_str),
            input.email.present().map(String::as_str),
            locale,
        )
        .await
    })
    .await?;

    Ok(ApiResource::make(serialize_user(&target, true, None)).into_response())
}

/// Delete the authenticated user's own account.
#[utoipa::path(
    tag = "User Account",
    delete,
    path = "/api/account",
    request_body = crate::http::requests::ConfirmPasswordInput,
    responses(
        (status = 204, description = "Account deleted"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn destroy_account(
    user: Authenticated<User>,
    Valid(_input): Valid<ConfirmPasswordInput>,
) -> laravel::Result<Response> {
    let mut target = (*user).clone();
    db::transaction(async |_| account_actions::delete_own_user_account::run(&mut target).await).await?;
    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

/// Confirm email change using a signed link.
#[utoipa::path(
    tag = "User Account",
    get,
    path = "/api/account/email/confirm",
    params(
        ("id" = i64, Query, description = "User ID"),
        ("hash" = String, Query, description = "Verification hash"),
        ("expires" = i64, Query, description = "Expiration timestamp"),
        ("signature" = String, Query, description = "Signature"),
    ),
    responses(
        (status = 204, description = "Email change confirmed"),
        (status = 400, description = "Invalid or expired link", body = crate::docs::ErrorEnvelope),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn confirm_email_change(Valid(input): Valid<ConfirmEmailChangeInput>) -> laravel::Result<Response> {
    let cfg = laravel::config();
    let key = cfg.app.key.as_deref().unwrap_or("");

    SignedLink::verify_params(
        key,
        &cfg.app.previous_keys,
        "/api/account/email/confirm",
        input.id,
        &input.hash,
        input.expires,
        &input.signature,
        std::time::SystemTime::try_from(laravel::now().timestamp()).unwrap_or(std::time::SystemTime::UNIX_EPOCH),
    )
    .map_err(|err| match err {
        SignedLinkError::Invalid => api_err(AccountException::email_change_link_invalid()),
        SignedLinkError::Expired => api_err(AccountException::email_change_link_expired()),
    })?;

    db::transaction(async |_| {
        let mut user = User::query()
            .filter(User::id.eq(u64::try_from(input.id).unwrap_or_default()) & User::deleted_at.is_null())
            .lock_for_update()
            .first_or_fail()
            .await?;

        account_actions::confirm_email_change::run(&mut user, &input.hash)
            .await
            .map_err(api_err)
    })
    .await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

/// Cancel a pending email change request.
#[utoipa::path(
    tag = "User Account",
    post,
    path = "/api/account/email/cancel",
    responses(
        (status = 204, description = "Email change cancelled"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn cancel_email_change(user: Authenticated<User>) -> laravel::Result<Response> {
    let mut target = (*user).clone();
    db::transaction(async |_| {
        account_actions::cancel_email_change::run(&mut target)
            .await
            .map_err(api_err)
    })
    .await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

/// Update the authenticated user's password.
#[utoipa::path(
    tag = "User Account",
    put,
    path = "/api/account/password",
    request_body = crate::http::requests::UpdatePasswordInput,
    responses(
        (status = 204, description = "Password updated"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
        (status = 422, description = "Validation failed", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn update_password(
    user: Authenticated<User>,
    input: ValidRequest<UpdatePasswordInput>,
) -> laravel::Result<Response> {
    let current_token = resolve_token_from_request(input.request(), AuthGuard::User, TokenAbility::AccessApi).await?;
    let mut account = Account::User((*user).clone());

    db::transaction(async |_| {
        account_actions::change_password::run(&mut account, input.password.as_str(), current_token.as_ref()).await
    })
    .await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

/// List active sessions for the authenticated user.
#[utoipa::path(
    tag = "User Account",
    get,
    path = "/api/account/sessions",
    params(
        ("page" = Option<u64>, Query, description = "Page number"),
        ("per_page" = Option<u64>, Query, description = "Items per page"),
    ),
    responses(
        (status = 200, description = "Paginated list of sessions", body = serde_json::Value),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn list_sessions(user: Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let q = validated_query(&request, &session_query_spec(), |_, _, _| {})?;
    let current_token = resolve_token_from_request(&request, AuthGuard::User, TokenAbility::AccessApi).await?;
    let current_refresh_id = current_token.and_then(|t| t.refresh_token_id);

    let account = Account::User((*user).clone());
    let page = SessionQuery::list(&account, &q).await?;
    let items: Vec<SessionResource> = page
        .items
        .iter()
        .map(|item| SessionResource::from_item(item, current_refresh_id))
        .collect();

    Ok(ApiResource::collection_paginated(items, &PaginationMeta::from_page_meta(page.pagination)).into_response())
}

/// Revoke a specific session by ID.
#[utoipa::path(
    tag = "User Account",
    delete,
    path = "/api/account/sessions/{session_id}",
    params(
        ("session_id" = u64, Path, description = "Session ID"),
    ),
    responses(
        (status = 204, description = "Session revoked"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
        (status = 404, description = "Session not found", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn destroy_session(user: Authenticated<User>, Params(session_id): Params<u64>) -> laravel::Result<Response> {
    let account = Account::User((*user).clone());
    let token = SessionQuery::find_or_fail(&account, session_id).await?;

    db::transaction(async |_| auth_actions::revoke_current_session::run(&account, &token).await).await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}
