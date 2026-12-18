use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, Sometimes, ValidatesRequest};
use utoipa::ToSchema;

use crate::enums::AuthGuard;
use crate::rules::UniqueActiveEmail;

#[laravel::input]
#[validate(anyone)]
#[derive(ToSchema)]
pub struct LoginInput {
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(required, max_length(255))]
    #[schema(value_type = String)]
    pub password: Password,
    #[validate(max_length(255))]
    pub device_name: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
#[derive(ToSchema)]
pub struct RegisterInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255), UniqueActiveEmail::for_users(None))]
    pub email: String,
    #[validate(required, password, confirmed)]
    #[schema(value_type = String)]
    pub password: Password,
    #[validate(max_length(255))]
    pub device_name: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
#[derive(ToSchema)]
pub struct ForgotPasswordInput {
    #[validate(required, email, max_length(255))]
    pub email: String,
}

#[laravel::input]
#[validate(anyone)]
#[derive(ToSchema)]
pub struct ResetPasswordInput {
    #[validate(required, max_length(255))]
    pub token: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(required, password, confirmed)]
    #[schema(value_type = String)]
    pub password: Password,
}

#[laravel::input]
#[validate(anyone)]
#[derive(ToSchema)]
pub struct VerifyEmailInput {
    #[validate(required, min_value(1))]
    pub id: i64,
    #[validate(required, max_length(255))]
    pub hash: String,
    #[validate(required)]
    pub expires: i64,
    #[validate(required, max_length(255))]
    pub signature: String,
}

#[laravel::input]
#[derive(ToSchema)]
pub struct UpdateUserProfileInput {
    #[validate(required, max_length(255))]
    #[schema(value_type = String)]
    pub name: Sometimes<String>,
    #[validate(required, email, max_length(255))]
    #[schema(value_type = String)]
    pub email: Sometimes<String>,
    #[validate(max_length(255))]
    #[schema(value_type = String)]
    pub current_password: Sometimes<Password>,
}

impl ValidatesRequest for UpdateUserProfileInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(request.user::<crate::models::User>().await?.is_some())
    }

    async fn rules(&self, request: &Request, mut rules: Rules) -> laravel::Result<Rules> {
        let user = request.user::<crate::models::User>().await?.expect("authorized user");

        let requested = self
            .email
            .present()
            .map(String::as_str)
            .map(crate::rules::normalize_email)
            .filter(|e| !e.is_empty());

        if let Some(ref email) = requested
            && email != &user.email
        {
            rules = rules.field("email", [Rule::custom(UniqueActiveEmail::for_users(Some(user.id)))]);
            rules = rules.field("current_password", [Rule::required(), Rule::current_password()]);
        }

        let _ = AuthGuard::User;
        Ok(rules)
    }
}
