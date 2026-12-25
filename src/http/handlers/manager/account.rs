use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{IntoResponse, Request, Response, StatusCode};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::account as account_actions;
use crate::actions::auth as auth_actions;
use crate::actions::managers::update_manager_profile;
use crate::auth::guards::resolve_token_from_request;
use crate::enums::{AuthGuard, TokenAbility};
use crate::http::requests::{UpdateManagerProfileInput, UpdatePasswordInput, validated_query};
use crate::http::resources::{ApiResource, PaginationMeta, SessionResource, serialize_manager};
use crate::models::{Account, Manager};
use crate::queries::{SessionQuery, session_query_spec};

/// Get the authenticated manager's profile.
#[utoipa::path(
    tag = "Manager Account",
    get,
    path = "/api/manager/account/profile",
    responses(
        (status = 200, description = "Manager profile", body = serde_json::Value),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn show_profile(manager: Authenticated<Manager>) -> laravel::Result<Response> {
    let roles = manager.roles().await?;
    Ok(ApiResource::make(serialize_manager(&manager, Some(&roles), None, None)).into_response())
}

/// Update the authenticated manager's profile (name only).
#[utoipa::path(
    tag = "Manager Account",
    put,
    path = "/api/manager/account/profile",
    request_body = crate::http::requests::UpdateManagerProfileInput,
    responses(
        (status = 200, description = "Updated manager profile", body = serde_json::Value),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
        (status = 422, description = "Validation failed", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn update_profile(
    manager: Authenticated<Manager>,
    Valid(input): Valid<UpdateManagerProfileInput>,
) -> laravel::Result<Response> {
    let mut target = (*manager).clone();
    db::transaction(async |_| update_manager_profile::run(&mut target, input.name.present().map(String::as_str)).await)
        .await?;

    let roles = target.roles().await?;
    Ok(ApiResource::make(serialize_manager(&target, Some(&roles), None, None)).into_response())
}

/// Update the authenticated manager's password.
#[utoipa::path(
    tag = "Manager Account",
    put,
    path = "/api/manager/account/password",
    request_body = crate::http::requests::UpdatePasswordInput,
    responses(
        (status = 204, description = "Password updated"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
        (status = 422, description = "Validation failed", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn update_password(
    manager: Authenticated<Manager>,
    input: ValidRequest<UpdatePasswordInput>,
) -> laravel::Result<Response> {
    let current_token =
        resolve_token_from_request(input.request(), AuthGuard::Manager, TokenAbility::AccessApi).await?;
    let mut account = Account::Manager((*manager).clone());

    db::transaction(async |_| {
        account_actions::change_password::run(&mut account, input.password.as_str(), current_token.as_ref()).await
    })
    .await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

/// List active sessions for the authenticated manager.
#[utoipa::path(
    tag = "Manager Account",
    get,
    path = "/api/manager/account/sessions",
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
pub async fn list_sessions(manager: Authenticated<Manager>, request: Request) -> laravel::Result<Response> {
    let q = validated_query(&request, &session_query_spec(), |_, _, _| {})?;
    let current_token = resolve_token_from_request(&request, AuthGuard::Manager, TokenAbility::AccessApi).await?;
    let current_refresh_id = current_token.and_then(|t| t.refresh_token_id);

    let account = Account::Manager((*manager).clone());
    let page = SessionQuery::list(&account, &q).await?;
    let items: Vec<SessionResource> = page
        .items
        .iter()
        .map(|item| SessionResource::from_item(item, current_refresh_id))
        .collect();

    Ok(ApiResource::collection_paginated(items, &PaginationMeta::from_page_meta(page.pagination)).into_response())
}

/// Revoke a specific session by ID for manager.
#[utoipa::path(
    tag = "Manager Account",
    delete,
    path = "/api/manager/account/sessions/{session_id}",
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
pub async fn destroy_session(
    manager: Authenticated<Manager>,
    Params(session_id): Params<u64>,
) -> laravel::Result<Response> {
    let account = Account::Manager((*manager).clone());
    let token = SessionQuery::find_or_fail(&account, session_id).await?;

    db::transaction(async |_| auth_actions::revoke_current_session::run(&account, &token).await).await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}
