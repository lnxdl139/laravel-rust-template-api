use crate::actions::users::{create_user, delete_user, list_users, update_user};
use crate::exceptions::ApiException;
use crate::http::requests::{CreateUserRequest, ListUsersQuery, UpdateUserRequest};
use crate::http::resources::{ApiResource, DeleteUserResponse, IntoApiResource, UserResponse};
use crate::models::User;
use laravel::db::Transaction;
use laravel::http::{Json, Query};
use serde_json::json;

/// Dùng Query cho danh sách & phân trang
pub async fn index(Query(filter): Query<ListUsersQuery>) -> Result<ApiResource<Vec<UserResponse>>, ApiException> {
    let (users, pagination) = list_users::run_all(filter).await?;
    Ok(UserResponse::collection_page(users, pagination))
}

/// Dùng Route Model Binding `user: User` cho chi tiết
pub async fn show(user: User) -> Result<ApiResource<UserResponse>, ApiException> {
    Ok(UserResponse::from(user)
        .resource()
        .with_meta([("version", json!("v1"))]))
}

/// Bọc Transaction tại caller trước khi gọi `create_user::run`
pub async fn store(
    mut tx: Transaction<'_>,
    Json(req): Json<CreateUserRequest>,
) -> Result<ApiResource<UserResponse>, ApiException> {
    let user = create_user::run(&mut tx, req).await?;
    Ok(ApiResource::created(user))
}

/// Kết hợp Route Model Binding `user: User` + Transaction
pub async fn update(
    mut tx: Transaction<'_>,
    user: User,
    Json(req): Json<UpdateUserRequest>,
) -> Result<ApiResource<UserResponse>, ApiException> {
    let updated = update_user::run(&mut tx, user, req).await?;
    Ok(updated.resource())
}

/// Kết hợp Route Model Binding `user: User` + Transaction
pub async fn destroy(
    mut tx: Transaction<'_>,
    user: User,
) -> Result<ApiResource<DeleteUserResponse>, ApiException> {
    let deleted = delete_user::run(&mut tx, user).await?;
    Ok(deleted.into_resource())
}