use app::enums::{ManagerRole, UserStatus};
use app::mail::VerifyEmailMail;
use app::models::{Manager, User};
use laravel::mail;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::tokens::manager_access_token;

async fn super_manager() -> laravel::Result<Manager> {
    let manager = Manager::factory().create().await?;
    manager.assign_role(ManagerRole::SuperManager).await?;
    Ok(manager)
}

#[laravel::test]
async fn concurrent_updates_cannot_remove_all_active_super_managers(app: Application) -> laravel::Result<()> {
    let first = super_manager().await?;
    let second = super_manager().await?;
    let first_token = manager_access_token(&first).await;
    let second_token = manager_access_token(&second).await;

    let (demote_second, demote_first) = tokio::join!(
        app.patch(format!("/api/manager/managers/{}", second.id))
            .token(&first_token)
            .json(json!({ "status": "suspended" })),
        app.patch(format!("/api/manager/managers/{}", first.id))
            .token(&second_token)
            .json(json!({ "status": "suspended" })),
    );

    let statuses = [demote_second.status().as_u16(), demote_first.status().as_u16()];
    let success_count = statuses.iter().filter(|&&s| s == 200).count();
    let conflict_count = statuses.iter().filter(|&&s| s == 409).count();

    assert_eq!(
        success_count, 1,
        "only one of two concurrent super-manager demotions may succeed: {statuses:?}"
    );
    assert_eq!(
        conflict_count, 1,
        "the losing concurrent demotion must return conflict: {statuses:?}"
    );

    let managers = Manager::query()
        .filter(Manager::status.eq(UserStatus::Active) & Manager::deleted_at.is_null())
        .get()
        .await?;
    let mut active_super_managers = 0;
    for manager in managers {
        if manager.has_role(ManagerRole::SuperManager).await? {
            active_super_managers += 1;
        }
    }

    assert!(
        active_super_managers >= 1,
        "at least one active super manager must remain after concurrent updates"
    );

    Ok(())
}

#[laravel::test]
async fn concurrent_user_email_updates_queue_one_verification_email_per_success(
    app: Application,
) -> laravel::Result<()> {
    let admin = super_manager().await?;
    let bearer = manager_access_token(&admin).await;
    let user = User::factory().create().await?;
    let fake = mail::fake();

    let (first, second) = tokio::join!(
        app.patch(format!("/api/manager/users/{}", user.id))
            .token(&bearer)
            .json(json!({ "email": "race-one@example.com" })),
        app.patch(format!("/api/manager/users/{}", user.id))
            .token(&bearer)
            .json(json!({ "email": "race-two@example.com" })),
    );

    let statuses = [first.status().as_u16(), second.status().as_u16()];
    let success_count = statuses.iter().filter(|&&s| s == 200).count();
    assert!(
        success_count >= 1,
        "at least one concurrent email update must succeed: {statuses:?}"
    );

    let refreshed = User::find(user.id).await?.expect("user exists");
    assert!(
        refreshed.email == "race-one@example.com" || refreshed.email == "race-two@example.com",
        "final email must be one of the concurrent updates, got {}",
        refreshed.email
    );

    let queued = fake.queued::<VerifyEmailMail>();
    assert_eq!(
        queued.len(),
        success_count,
        "each successful email update must queue exactly one verification email"
    );

    Ok(())
}
