use laravel::hash::Password;

use laravel::validation::Sometimes;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateManagerProfileInput {
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,
}

#[laravel::input]
#[validate(anyone)]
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
#[validate(authenticated)]
pub struct UpdatePasswordInput {
    #[validate(required, current_password)]
    pub current_password: Password,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPasswordInput {
    #[validate(required, current_password)]
    pub password: Password,
}
