use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{IntoResponse, Request, Response, StatusCode};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::managers::{self, UpdateManagerInput as ActionUpdateManagerInput};
use crate::enums::{ManagerRole, UserStatus};
use crate::exceptions::ApiException;
use crate::http::requests::{StoreManagerInput, UpdateManagerInput, validated_query};
use crate::http::resources::{ApiResource, PaginationMeta, serialize_manager};
use crate::models::{Manager, ManagerPolicy};
use crate::queries::{ManagerQuery, TrashedMode, manager_query_spec, validate_manager_filters};

fn forbidden() -> laravel::Error {
    laravel::Error::new(403, ApiException::localized("auth.forbidden", 403))
}

fn api_err(err: ApiException) -> laravel::Error {
    laravel::Error::new(err.status, err)
}

fn parse_status(raw: Option<&str>) -> UserStatus {
    match raw {
        Some("suspended") => UserStatus::Suspended,
        _ => UserStatus::Active,
    }
}

fn parse_roles(raw: &[String]) -> Vec<ManagerRole> {
    raw.iter()
        .filter_map(|r| match r.as_str() {
            "super_manager" => Some(ManagerRole::SuperManager),
            "manager" => Some(ManagerRole::Manager),
            _ => None,
        })
        .collect()
}

pub async fn index(actor: Authenticated<Manager>, request: Request) -> laravel::Result<Response> {
    if !ManagerPolicy::view_any(&actor).await? {
        return Err(forbidden());
    }

    let q = validated_query(&request, &manager_query_spec(), validate_manager_filters)?;
    let page = ManagerQuery::list(&q).await?;
    let items: Vec<serde_json::Value> = page
        .items
        .iter()
        .map(|(m, roles, count)| serialize_manager(m, roles.as_deref(), *count, Some(&q)))
        .collect();

    Ok(ApiResource::collection_paginated(items, PaginationMeta::from_page_meta(page.pagination)).into_response())
}

pub async fn show(
    actor: Authenticated<Manager>,
    Params(manager_id): Params<u64>,
    request: Request,
) -> laravel::Result<Response> {
    let q = validated_query(&request, &manager_query_spec(), validate_manager_filters)?;
    let target = ManagerQuery::find_or_fail(manager_id, q.trashed_mode()).await?;

    if !ManagerPolicy::view(&actor, &target).await? {
        return Err(forbidden());
    }

    let roles = if q.includes("roles") {
        Some(target.roles().await?)
    } else {
        None
    };
    let count = if q.includes("rolesCount") {
        if let Some(ref r) = roles {
            Some(r.len() as u64)
        } else {
            Some(target.roles().await?.len() as u64)
        }
    } else {
        None
    };

    Ok(ApiResource::make(serialize_manager(&target, roles.as_deref(), count, Some(&q))).into_response())
}

pub async fn store(actor: Authenticated<Manager>, input: ValidRequest<StoreManagerInput>) -> laravel::Result<Response> {
    if !ManagerPolicy::create(&actor).await? {
        return Err(forbidden());
    }

    let status = parse_status(input.status.present().map(String::as_str));
    let roles = input.roles.present().map(|r| parse_roles(r));

    let manager = db::transaction(async |_| {
        managers::create_manager(&input.name, &input.email, input.password.as_str(), status, roles).await
    })
    .await?;

    let loaded_roles = manager.roles().await?;
    Ok(ApiResource::created(serialize_manager(&manager, Some(&loaded_roles), None, None)).into_response())
}

pub async fn update(
    actor: Authenticated<Manager>,
    Params(manager_id): Params<u64>,
    input: ValidRequest<UpdateManagerInput>,
) -> laravel::Result<Response> {
    let mut target = ManagerQuery::find_or_fail(manager_id, TrashedMode::ActiveOnly).await?;

    let mut attributes = Vec::new();
    if !input.name.is_missing() {
        attributes.push("name".to_owned());
    }
    if !input.email.is_missing() {
        attributes.push("email".to_owned());
    }
    if !input.password.is_missing() {
        attributes.push("password".to_owned());
    }
    if !input.status.is_missing() {
        attributes.push("status".to_owned());
    }
    if !input.roles.is_missing() {
        attributes.push("roles".to_owned());
    }

    if !ManagerPolicy::update(&actor, &target, attributes).await? {
        return Err(forbidden());
    }

    let action_input = ActionUpdateManagerInput {
        name: input.name.present().cloned(),
        email: input.email.present().cloned(),
        password: input.password.present().map(|p| p.as_str().to_owned()),
        status: input.status.present().map(|s| parse_status(Some(s.as_str()))),
        roles: input.roles.present().map(|r| parse_roles(r)),
    };

    db::transaction(async |_| {
        managers::update_manager(&mut target, action_input)
            .await
            .map_err(api_err)
    })
    .await?;

    let loaded_roles = target.roles().await?;
    Ok(ApiResource::make(serialize_manager(&target, Some(&loaded_roles), None, None)).into_response())
}

pub async fn destroy(actor: Authenticated<Manager>, Params(manager_id): Params<u64>) -> laravel::Result<Response> {
    let mut target = ManagerQuery::find_or_fail(manager_id, TrashedMode::ActiveOnly).await?;

    if !ManagerPolicy::delete(&actor, &target).await? {
        return Err(forbidden());
    }

    db::transaction(async |_| managers::delete_manager(&mut target).await.map_err(api_err)).await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}
