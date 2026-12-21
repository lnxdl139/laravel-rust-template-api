/// Deleting an account deletes its passkeys: `Account::delete_passkeys` (used by the account
/// deletion flow and `users/delete_user`) removes the crate's `passkeys` rows.
mod passkey_support;

use app::models::{Account, User};
use laravel::testing::prelude::*;
use laravel_passkeys::PasskeyUser;
use serde_json::json;

use passkey_support::Authenticator;

async fn register_passkey(app: &Application, user: &User, name: &str) {
    let mut authenticator = Authenticator::new();
    let options = app.get("/user/passkeys/options").acting_as(user).await;
    let credential = authenticator.register(&options.json()["options"]);
    app.post("/user/passkeys")
        .acting_as(user)
        .with_cookies_from(&options)
        .json(json!({ "name": name, "credential": credential }))
        .await
        .assert_ok();
}

#[laravel::test]
async fn deleting_an_account_deletes_its_passkeys(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    register_passkey(&app, &user, "Phone").await;
    assert!(user.has_passkeys_enabled().await?);

    Account::User(user.clone()).delete_passkeys().await?;

    assert!(!user.has_passkeys_enabled().await?, "the passkeys are gone");
    assert!(
        laravel_passkeys::Passkey::first_where(laravel_passkeys::Passkey::user_id.eq(user.passkey_user_id()),)
            .await?
            .is_none(),
        "the passkey rows are deleted"
    );

    Ok(())
}

#[laravel::test]
async fn deleting_another_users_account_does_not_touch_their_passkeys(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    register_passkey(&app, &owner, "Owner Phone").await;

    Account::User(stranger.clone()).delete_passkeys().await?;

    assert!(
        owner.has_passkeys_enabled().await?,
        "the owner's passkeys survive the stranger's cleanup"
    );

    Ok(())
}
