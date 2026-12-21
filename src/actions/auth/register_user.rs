use laravel::model::create;
use laravel::time::Timestamp;

use crate::actions::auth::issue_session_tokens;
use crate::data::TokenPairData;
use crate::enums::UserStatus;
use crate::events::UserRegistered;
use crate::lang::Locale;
use crate::models::{Account, User};
use crate::rules::normalize_email;

pub async fn run(
    name: &str,
    email: &str,
    password: &str,
    device_name: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
    locale: Locale,
) -> laravel::Result<(User, TokenPairData)> {
    let normalized = normalize_email(email);
    let user = create!(User {
        name: name.to_owned(),
        email: normalized.clone(),
        email_verified_at: None::<Timestamp>,
        password: password,
        status: UserStatus::Active,
    })
    .await?;

    UserRegistered {
        user_id: user.id,
        email: normalized,
        name: user.name.clone(),
        locale,
    }
    .dispatch()
    .await?;

    let account = Account::User(user.clone());
    let tokens = issue_session_tokens::run(&account, device_name, ip_address, user_agent).await?;

    Ok((user, tokens))
}
