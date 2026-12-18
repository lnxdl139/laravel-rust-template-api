use laravel::hash::Password;

use laravel::validation::Sometimes;
use utoipa::ToSchema;

#[laravel::input]
#[validate(authenticated)]
#[derive(ToSchema)]
pub struct UpdateManagerProfileInput {
    #[validate(required, max_length(255))]
    #[schema(value_type = String)]
    pub name: Sometimes<String>,
}

#[laravel::input]
#[validate(anyone)]
#[derive(ToSchema)]
pub struct ConfirmEmailChangeInput {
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
#[validate(authenticated)]
pub struct UpdatePasswordInput {
    #[validate(required, current_password)]
    #[schema(value_type = String)]
    pub current_password: Password,
    #[validate(required, password, confirmed)]
    #[schema(value_type = String)]
    pub password: Password,
}

#[derive(ToSchema)]
#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPasswordInput {
    #[validate(required, current_password)]
    #[schema(value_type = String)]
    pub password: Password,
}
