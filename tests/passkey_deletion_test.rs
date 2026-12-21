/// Deleting a passkey: `DELETE /user/passkeys/{passkey}`, which removes only one's own keys and
/// reports through a JSON status for API clients.
mod passkey_support;

use app::models::User;
use laravel::testing::prelude::*;
use laravel_passkeys::PasskeyUser;

use passkey_support::Authenticator;

#[laravel::test]
async fn user_can_delete_one_of_their_passkeys(app: Application) -> laravel::Result<()> {
    let events = laravel::event::fake();
    let user = User::factory().create().await?;
    let mut authenticator = Authenticator::new();
    passkey_support::register(&app, &user, &mut authenticator, "Phone")
        .await
        .assert_ok();

    let passkey = laravel_passkeys::Passkey::first_where(laravel_passkeys::Passkey::user_id.eq(user.passkey_user_id()))
        .await?
        .expect("the passkey exists");

    app.delete(format!("/user/passkeys/{}", passkey.id))
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json(serde_json::json!({ "status": "passkey-deleted" }));

    assert!(
        laravel_passkeys::Passkey::first_where(laravel_passkeys::Passkey::user_id.eq(user.passkey_user_id()),)
            .await?
            .is_none(),
        "the passkey is gone"
    );
    assert_eq!(
        events
            .dispatched::<laravel_passkeys::events::PasskeyDeleted<User>>()
            .len(),
        1,
        "the deletion event is dispatched"
    );

    Ok(())
}

#[laravel::test]
async fn deleting_a_passkey_requires_authentication(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.delete(format!("/user/passkeys/{}", user.id))
        .await
        .assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn users_cannot_delete_another_users_passkey(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let intruder = User::factory().create().await?;
    let mut authenticator = Authenticator::new();
    passkey_support::register(&app, &owner, &mut authenticator, "Owner Phone")
        .await
        .assert_ok();

    let passkey =
        laravel_passkeys::Passkey::first_where(laravel_passkeys::Passkey::user_id.eq(owner.passkey_user_id()))
            .await?
            .expect("the passkey exists");

    app.delete(format!("/user/passkeys/{}", passkey.id))
        .acting_as(&intruder)
        .await
        .assert_forbidden();

    // A nonexistent passkey of one's own...
    app.delete("/user/passkeys/999999")
        .acting_as(&owner)
        .await
        .assert_not_found();

    // ...while the owner's passkey survives...
    assert!(
        laravel_passkeys::Passkey::find_or_fail(passkey.id).await.is_ok(),
        "the passkey is untouched"
    );

    Ok(())
}
