use serde::Serialize;
use serde_json::{Map, Value};
use utoipa::ToSchema;

use crate::http::resources::api_resource::format_opt_timestamp;
use crate::models::{Manager, Role, User};
use crate::queries::ValidatedQuery;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RoleResource {
    pub id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl RoleResource {
    pub fn from_role(role: &Role, query: Option<&ValidatedQuery>) -> Self {
        let include_name = query.is_none_or(|q| q.field_selected("roles", "name"));
        Self {
            id: role.id,
            name: include_name.then(|| role.name.clone()),
        }
    }
}

pub fn serialize_user(user: &User, is_owner: bool, query: Option<&ValidatedQuery>) -> Value {
    let mut map = Map::new();
    let keep = |field: &str| query.is_none_or(|q| q.field_selected("users", field));

    map.insert("id".to_owned(), Value::from(user.id));

    if keep("name") {
        map.insert("name".to_owned(), Value::from(user.name.clone()));
    }
    if keep("email") {
        map.insert("email".to_owned(), Value::from(user.email.clone()));
    }
    if keep("status") {
        map.insert("status".to_owned(), Value::from(user.status.as_str()));
    }
    if is_owner && keep("pending_email") {
        map.insert(
            "pending_email".to_owned(),
            user.pending_email.clone().map_or(Value::Null, Value::from),
        );
    }
    if is_owner && keep("pending_email_requested_at") {
        map.insert(
            "pending_email_requested_at".to_owned(),
            format_opt_timestamp(user.pending_email_requested_at).map_or(Value::Null, Value::from),
        );
    }
    if keep("email_verified_at") {
        map.insert(
            "email_verified_at".to_owned(),
            format_opt_timestamp(user.email_verified_at).map_or(Value::Null, Value::from),
        );
    }
    if keep("last_login_at") {
        map.insert(
            "last_login_at".to_owned(),
            format_opt_timestamp(user.last_login_at).map_or(Value::Null, Value::from),
        );
    }
    if keep("created_at") {
        map.insert(
            "created_at".to_owned(),
            Value::from(crate::http::resources::api_resource::format_timestamp(user.created_at)),
        );
    }
    if keep("updated_at") {
        map.insert(
            "updated_at".to_owned(),
            Value::from(crate::http::resources::api_resource::format_timestamp(user.updated_at)),
        );
    }
    if keep("deleted_at") && query.is_none() {
        map.insert(
            "deleted_at".to_owned(),
            format_opt_timestamp(user.deleted_at).map_or(Value::Null, Value::from),
        );
    }

    Value::Object(map)
}

pub fn serialize_manager(
    manager: &Manager,
    roles: Option<&[Role]>,
    roles_count: Option<u64>,
    query: Option<&ValidatedQuery>,
) -> Value {
    let mut map = Map::new();
    let keep = |field: &str| query.is_none_or(|q| q.field_selected("managers", field));

    map.insert("id".to_owned(), Value::from(manager.id));

    if keep("name") {
        map.insert("name".to_owned(), Value::from(manager.name.clone()));
    }
    if keep("email") {
        map.insert("email".to_owned(), Value::from(manager.email.clone()));
    }
    if keep("status") {
        map.insert("status".to_owned(), Value::from(manager.status.as_str()));
    }
    if keep("email_verified_at") {
        map.insert(
            "email_verified_at".to_owned(),
            format_opt_timestamp(manager.email_verified_at).map_or(Value::Null, Value::from),
        );
    }
    if keep("last_login_at") {
        map.insert(
            "last_login_at".to_owned(),
            format_opt_timestamp(manager.last_login_at).map_or(Value::Null, Value::from),
        );
    }
    if keep("created_at") {
        map.insert(
            "created_at".to_owned(),
            Value::from(crate::http::resources::api_resource::format_timestamp(
                manager.created_at,
            )),
        );
    }
    if keep("updated_at") {
        map.insert(
            "updated_at".to_owned(),
            Value::from(crate::http::resources::api_resource::format_timestamp(
                manager.updated_at,
            )),
        );
    }
    if keep("deleted_at") && query.is_none() {
        map.insert(
            "deleted_at".to_owned(),
            format_opt_timestamp(manager.deleted_at).map_or(Value::Null, Value::from),
        );
    }

    if let Some(roles) = roles {
        let serialized: Vec<RoleResource> = roles.iter().map(|r| RoleResource::from_role(r, query)).collect();
        map.insert(
            "roles".to_owned(),
            serde_json::to_value(serialized).unwrap_or(Value::Array(Vec::new())),
        );
    }

    if let Some(count) = roles_count {
        map.insert("roles_count".to_owned(), Value::from(count));
    }

    Value::Object(map)
}
