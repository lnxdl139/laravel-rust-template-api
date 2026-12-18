use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, Sometimes, ValidatesRequest};
use utoipa::ToSchema;

use crate::enums::{AuthGuard, ManagerRole};
use crate::models::{Manager, User};
use crate::rules::{ManagerRoleRule, UniqueActiveEmail, UserStatusRule};

#[laravel::input]
#[validate(authenticated)]
#[derive(ToSchema)]
pub struct StoreUserInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255), UniqueActiveEmail::for_users(None))]
    pub email: String,
    #[validate(required, password)]
    #[schema(value_type = String)]
    pub password: Password,
    #[validate(UserStatusRule)]
    #[schema(value_type = String)]
    pub status: Sometimes<String>,
}

#[derive(ToSchema)]
#[laravel::input]
pub struct UpdateUserInput {
    #[validate(required, max_length(255))]
    #[schema(value_type = String)]
    pub name: Sometimes<String>,
    #[validate(required, email, max_length(255))]
    #[schema(value_type = String)]
    pub email: Sometimes<String>,
    #[validate(required, password)]
    #[schema(value_type = String)]
    pub password: Sometimes<Password>,
    #[validate(required, UserStatusRule)]
    #[schema(value_type = String)]
    pub status: Sometimes<String>,
}

impl ValidatesRequest for UpdateUserInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(request.user::<Manager>().await?.is_some())
    }

    async fn rules(&self, request: &Request, mut rules: Rules) -> laravel::Result<Rules> {
        let target_id = request
            .uri()
            .path()
            .rsplit('/')
            .next()
            .and_then(|s| s.parse::<u64>().ok());
        if !self.email.is_missing() {
            rules = rules.field(
                "email",
                [Rule::custom(UniqueActiveEmail {
                    guard: AuthGuard::User,
                    ignore_id: target_id,
                })],
            );
        }
        let _ = std::marker::PhantomData::<User>;
        Ok(rules)
    }
}

#[derive(ToSchema)]
#[laravel::input]
#[validate(authenticated)]
pub struct StoreManagerInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255), UniqueActiveEmail::for_managers(None))]
    pub email: String,
    #[validate(required, password)]
    #[schema(value_type = String)]
    pub password: Password,
    #[validate(UserStatusRule)]
    #[schema(value_type = String)]
    pub status: Sometimes<String>,
    #[validate(min_items(1), each(required, ManagerRoleRule))]
    #[schema(value_type = Vec<String>)]
    pub roles: Sometimes<Vec<String>>,
}
#[derive(ToSchema)]

#[laravel::input]
pub struct UpdateManagerInput {
    #[validate(required, max_length(255))]
    #[schema(value_type = String)]
    pub name: Sometimes<String>,
    #[validate(required, email, max_length(255))]
    #[schema(value_type = String)]
    pub email: Sometimes<String>,
    #[validate(required, password)]
    #[schema(value_type = String)]
    pub password: Sometimes<Password>,
    #[schema(value_type = String)]
    pub status: Sometimes<String>,
    #[validate(required, min_items(1), each(required, ManagerRoleRule))]
    #[schema(value_type = Vec<String>)]
    pub roles: Sometimes<Vec<String>>,
}

impl ValidatesRequest for UpdateManagerInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(request.user::<Manager>().await?.is_some())
    }

    async fn rules(&self, request: &Request, mut rules: Rules) -> laravel::Result<Rules> {
        let target_id = request
            .uri()
            .path()
            .rsplit('/')
            .next()
            .and_then(|s| s.parse::<u64>().ok());
        if !self.email.is_missing() {
            rules = rules.field(
                "email",
                [Rule::custom(UniqueActiveEmail {
                    guard: AuthGuard::Manager,
                    ignore_id: target_id,
                })],
            );
        }
        let _ = std::marker::PhantomData::<ManagerRole>;
        Ok(rules)
    }
}
