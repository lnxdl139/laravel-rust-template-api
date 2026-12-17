use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, Sometimes, ValidatesRequest};

use crate::enums::{AuthGuard, ManagerRole};
use crate::models::{Manager, User};
use crate::rules::{ManagerRoleRule, UniqueActiveEmail, UserStatusRule};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreUserInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255), UniqueActiveEmail::for_users(None))]
    pub email: String,
    #[validate(required, password)]
    pub password: Password,
    #[validate(UserStatusRule)]
    pub status: Sometimes<String>,
}

#[laravel::input]
pub struct UpdateUserInput {
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,
    #[validate(required, email, max_length(255))]
    pub email: Sometimes<String>,
    #[validate(required, password)]
    pub password: Sometimes<Password>,
    #[validate(required, UserStatusRule)]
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

#[laravel::input]
#[validate(authenticated)]
pub struct StoreManagerInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255), UniqueActiveEmail::for_managers(None))]
    pub email: String,
    #[validate(required, password)]
    pub password: Password,
    #[validate(UserStatusRule)]
    pub status: Sometimes<String>,
    #[validate(min_items(1), each(required, ManagerRoleRule))]
    pub roles: Sometimes<Vec<String>>,
}

#[laravel::input]
pub struct UpdateManagerInput {
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,
    #[validate(required, email, max_length(255))]
    pub email: Sometimes<String>,
    #[validate(required, password)]
    pub password: Sometimes<Password>,
    #[validate(required, UserStatusRule)]
    pub status: Sometimes<String>,
    #[validate(required, min_items(1), each(required, ManagerRoleRule))]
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
