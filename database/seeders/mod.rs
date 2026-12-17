use laravel::db::seeder;
use laravel::model::create;

use crate::config::auth::AuthSettings;
use crate::enums::{ManagerRole, UserStatus};
use crate::models::{Manager, Role, User};

#[seeder]
pub async fn roles() -> laravel::Result<()> {
    for role in ManagerRole::values() {
        Role::first_or_create(
            Role::name.eq(role) & Role::guard_name.eq(Manager::GUARD_NAME),
            create!(Role { .. }),
        )
        .await?;
    }

    Ok(())
}

#[seeder]
pub async fn manager() -> laravel::Result<()> {
    roles().await?;

    let cfg = laravel::config();
    let settings = cfg.section::<AuthSettings>();
    let email = crate::rules::normalize_email(&settings.seed_manager_email);

    let exists = Manager::query()
        .filter(Manager::email.eq(&email) & Manager::deleted_at.is_null())
        .exists()
        .await?;

    if exists {
        return Ok(());
    }

    let Some(password) = settings.seed_manager_password.as_deref().filter(|p| !p.is_empty()) else {
        return Err(std::io::Error::other(
            "Set MANAGER_SEED_PASSWORD to seed the super manager outside the local environment.",
        )
        .into());
    };

    let now = laravel::now().timestamp();
    let manager = create!(Manager {
        name: settings.seed_manager_name.clone(),
        email: email,
        email_verified_at: Some(now),
        password: password,
        status: UserStatus::Active,
    })
    .await?;

    manager.assign_role(ManagerRole::SuperManager).await?;

    Ok(())
}

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    roles().await?;

    if laravel::config().app.env.is_local() {
        manager().await?;

        let email = "test@example.com";
        let exists = User::query()
            .filter(User::email.eq(email) & User::deleted_at.is_null())
            .exists()
            .await?;

        if !exists {
            create!(User::factory() {
                name: "Test User",
                email: email,
            })
            .await?;
        }
    }

    Ok(())
}
