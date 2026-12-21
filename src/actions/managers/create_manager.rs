use laravel::model::create;

use crate::enums::{ManagerRole, UserStatus};
use crate::models::Manager;
use crate::rules::normalize_email;

pub async fn run(
    name: &str,
    email: &str,
    password: &str,
    status: UserStatus,
    roles: Option<Vec<ManagerRole>>,
) -> laravel::Result<Manager> {
    let normalized = normalize_email(email);
    let now = laravel::now().timestamp();

    let manager = create!(Manager {
        name: name.to_owned(),
        email: normalized,
        email_verified_at: Some(now),
        password: password,
        status: status,
    })
    .await?;

    let assigned = roles.unwrap_or_else(|| vec![ManagerRole::Manager]);
    manager.sync_roles(&assigned).await?;

    Ok(manager)
}
