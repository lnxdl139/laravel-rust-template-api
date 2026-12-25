use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{IntoResponse, Request, Response, StatusCode};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::users::{create_user, delete_user, update_user};
use crate::enums::UserStatus;
use crate::exceptions::ApiException;
use crate::http::middleware::set_locale;
use crate::http::requests::{StoreUserInput, UpdateUserInput, validated_query};
use crate::http::resources::{ApiResource, PaginationMeta, serialize_user};
use crate::models::{Manager, UserPolicy};
use crate::queries::{TrashedMode, UserQuery, user_query_spec, validate_user_status_filter};

fn forbidden() -> laravel::Error {
    laravel::Error::new(403, ApiException::localized("auth.forbidden", 403))
}

fn parse_status(raw: Option<&str>) -> UserStatus {
    match raw {
        Some("suspended") => UserStatus::Suspended,
        _ => UserStatus::Active,
    }
}

/// List users (manager only).
#[utoipa::path(
    tag = "Manager Users",
    get,
    path = "/api/manager/users",
    params(
        ("page" = Option<u64>, Query, description = "Page number"),
        ("per_page" = Option<u64>, Query, description = "Items per page"),
        ("trashed" = Option<String>, Query, description = "Filter by trashed state (with, only, without)"),
        ("status" = Option<String>, Query, description = "Filter by status (active, suspended)"),
    ),
    responses(
        (status = 200, description = "Paginated list of users", body = serde_json::Value),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
        (status = 403, description = "Forbidden", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn index(actor: Authenticated<Manager>, request: Request) -> laravel::Result<Response> {
    if !UserPolicy::view_any(&actor).await? {
        return Err(forbidden());
    }

    let q = validated_query(&request, &user_query_spec(), validate_user_status_filter)?;
    let page = UserQuery::list(&q).await?;
    let items: Vec<serde_json::Value> = page.items.iter().map(|u| serialize_user(u, false, Some(&q))).collect();

    Ok(ApiResource::collection_paginated(items, &PaginationMeta::from_page_meta(page.pagination)).into_response())
}

/// Get a specific user by ID (manager only).
#[utoipa::path(
    tag = "Manager Users",
    get,
    path = "/api/manager/users/{user_id}",
    params(
        ("user_id" = u64, Path, description = "User ID"),
        ("trashed" = Option<String>, Query, description = "Filter by trashed state (with, only, without)"),
    ),
    responses(
        (status = 200, description = "User details", body = serde_json::Value),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
        (status = 403, description = "Forbidden", body = crate::docs::ErrorEnvelope),
        (status = 404, description = "User not found", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn show(
    actor: Authenticated<Manager>,
    Params(user_id): Params<u64>,
    request: Request,
) -> laravel::Result<Response> {
    let q = validated_query(&request, &user_query_spec(), validate_user_status_filter)?;
    let target = UserQuery::find_or_fail(user_id, q.trashed_mode()).await?;

    if !UserPolicy::view(&actor, &target).await? {
        return Err(forbidden());
    }

    Ok(ApiResource::make(serialize_user(&target, false, Some(&q))).into_response())
}

/// Create a new user (manager only).
#[utoipa::path(
    tag = "Manager Users",
    post,
    path = "/api/manager/users",
    request_body = crate::http::requests::StoreUserInput,
    responses(
        (status = 201, description = "User created", body = serde_json::Value),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
        (status = 403, description = "Forbidden", body = crate::docs::ErrorEnvelope),
        (status = 422, description = "Validation failed", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn store(actor: Authenticated<Manager>, input: ValidRequest<StoreUserInput>) -> laravel::Result<Response> {
    if !UserPolicy::create(&actor).await? {
        return Err(forbidden());
    }

    let locale = set_locale::resolve_from_request(input.request());
    let status = parse_status(input.status.present().map(String::as_str));

    let user = db::transaction(async |_| {
        create_user::run(&input.name, &input.email, input.password.as_str(), status, locale).await
    })
    .await?;

    Ok(ApiResource::created(serialize_user(&user, false, None)).into_response())
}

/// Update a user (manager only).
#[utoipa::path(
    tag = "Manager Users",
    put,
    path = "/api/manager/users/{user_id}",
    params(
        ("user_id" = u64, Path, description = "User ID"),
    ),
    request_body = crate::http::requests::UpdateUserInput,
    responses(
        (status = 200, description = "User updated", body = serde_json::Value),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
        (status = 403, description = "Forbidden", body = crate::docs::ErrorEnvelope),
        (status = 404, description = "User not found", body = crate::docs::ErrorEnvelope),
        (status = 422, description = "Validation failed", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn update(
    actor: Authenticated<Manager>,
    Params(user_id): Params<u64>,
    input: ValidRequest<UpdateUserInput>,
) -> laravel::Result<Response> {
    let mut target = UserQuery::find_or_fail(user_id, TrashedMode::ActiveOnly).await?;

    if !UserPolicy::update(&actor, &target).await? {
        return Err(forbidden());
    }

    let locale = set_locale::resolve_from_request(input.request());
    let update_input = update_user::UpdateUserInput {
        name: input.name.present().cloned(),
        email: input.email.present().cloned(),
        password: input.password.present().map(|p| p.as_str().to_owned()),
        status: input.status.present().map(|s| parse_status(Some(s.as_str()))),
    };

    db::transaction(async |_| update_user::run(&mut target, update_input, locale).await).await?;

    Ok(ApiResource::make(serialize_user(&target, false, None)).into_response())
}

/// Delete a user (manager only).
#[utoipa::path(
    tag = "Manager Users",
    delete,
    path = "/api/manager/users/{user_id}",
    params(
        ("user_id" = u64, Path, description = "User ID"),
    ),
    responses(
        (status = 204, description = "User deleted"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
        (status = 403, description = "Forbidden", body = crate::docs::ErrorEnvelope),
        (status = 404, description = "User not found", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn destroy(actor: Authenticated<Manager>, Params(user_id): Params<u64>) -> laravel::Result<Response> {
    let mut target = UserQuery::find_or_fail(user_id, TrashedMode::ActiveOnly).await?;

    if !UserPolicy::delete(&actor, &target).await? {
        return Err(forbidden());
    }

    db::transaction(async |_| delete_user::run(&mut target).await).await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}
