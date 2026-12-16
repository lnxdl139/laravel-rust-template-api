use crate::http::resources::{ApiResource, IntoApiResource, PaginationMeta};
use crate::models::User;
use serde::Serialize;
use serde_json::json;

#[derive(Debug, Clone, Serialize)]
pub struct UserResponse {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub status: String,
    pub email_verified: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeleteUserResponse {
    pub deleted: bool,
    pub user_id: i64,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            name: user.name,
            email: user.email,
            status: user.status,
            email_verified: user.email_verified_at.is_some(),
        }
    }
}

impl IntoApiResource for UserResponse {}
impl IntoApiResource for DeleteUserResponse {}

impl UserResponse {
    pub fn resource(self) -> ApiResource<Self> {
        self.into_resource()
    }

    pub fn collection_page(items: Vec<Self>, pagination: PaginationMeta) -> ApiResource<Vec<Self>> {
        ApiResource::collection_paginated(items, pagination).with_meta([("resource", json!("users"))])
    }
}