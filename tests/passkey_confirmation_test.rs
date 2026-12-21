/// Passkey confirmation: `GET /passkeys/confirm/options` and `POST /passkeys/confirm`, the
/// ceremony that satisfies a recent-password requirement with one of the user's passkeys.
mod passkey_support;

use app::models::User;
use laravel::testing::{TestResponse, prelude::*};
use serde_json::json;

use passkey_support::Authenticator;

async fn confirm_options(app: &Application, user: &User) -> TestResponse {
    app.get("/passkeys/confirm/options").acting_as(user).await
}

#[laravel::test]
async fn user_confirms_their_password_with_their_own_passkey(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authenticator = Authenticator::new();
    passkey_support::register(&app, &user, &mut authenticator, "Phone")
        .await
        .assert_ok();

    let options = confirm_options(&app, &user).await;
    let json = options.assert_ok().json();
    assert_eq!(json["options"]["rpId"], "localhost");

    let credential = authenticator.sign(&json["options"]);
    app.post("/passkeys/confirm")
        .acting_as(&user)
        .with_cookies_from(&options)
        .header("accept", "application/json")
        .json(json!({ "credential": credential }))
        .await
        .assert_ok()
        .assert_session_present("auth.password_confirmed_at");

    Ok(())
}

#[laravel::test]
async fn confirmation_requires_authentication(app: Application) {
    app.get("/passkeys/confirm/options").await.assert_unauthorized();
    app.post("/passkeys/confirm")
        .json(serde_json::json!({ "credential": serde_json::Value::Null }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn confirmation_rejects_another_users_passkey(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let intruder = User::factory().create().await?;
    let mut owner_authenticator = Authenticator::new();
    passkey_support::register(&app, &owner, &mut owner_authenticator, "Owner Phone")
        .await
        .assert_ok();

    // The intruder's options list only the intruder's (zero) passkeys; a passkey registered for
    // someone else is refused...
    let options = confirm_options(&app, &intruder).await;
    let credential = owner_authenticator.sign(&options.json()["options"]);
    app.post("/passkeys/confirm")
        .acting_as(&intruder)
        .with_cookies_from(&options)
        .json(json!({ "credential": credential }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["credential"]);

    // ...and the session has no confirmed-password marker...
    app.post("/passkeys/confirm")
        .acting_as(&owner)
        .json(json!({ "credential": owner_authenticator.last_credential.clone() }))
        .await
        .assert_unprocessable();

    Ok(())
}
