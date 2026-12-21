// MFA: how passkeys (managed by the crate) interact with the MFA status and challenge flow.
//
// Passkeys are not part of the MFA challenge flow: `available_mfa_methods` lists only TOTP,
// email OTP, and recovery codes, while passkeys are tracked by `passkeys_count`. A challenge
// that tries to verify with `passkey` is rejected as an invalid method.

use app::actions::mfa;
use app::models::{Account, User};
use laravel::testing::prelude::*;
use laravel_passkeys::PasskeyUser;
use serde_json::json;

use crate::support::passkey::Authenticator;

async fn register_passkey(app: &Application, user: &User, name: &str) -> Authenticator {
    let mut authenticator = Authenticator::new();
    let options = app.get("/user/passkeys/options").acting_as(user).await;
    let credential = authenticator.register(&options.json()["options"]);
    app.post("/user/passkeys")
        .acting_as(user)
        .with_cookies_from(&options)
        .json(json!({ "name": name, "credential": credential }))
        .await
        .assert_ok();
    authenticator
}

#[laravel::test]
async fn a_user_without_passkeys_has_no_passkey_method(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let methods = Account::User(user.clone()).available_mfa_methods().await?;
    assert!(methods.is_empty(), "no MFA challenge methods yet");
    assert!(!user.has_passkeys_enabled().await?, "the account has no strong factor");
    Ok(())
}

#[laravel::test]
async fn registered_passkeys_count_in_the_mfa_status(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let before = mfa::get_mfa_status::run(&Account::User(user.clone())).await?;
    assert_eq!(before.passkeys_count, 0);
    assert!(!before.methods.iter().any(|m| m == "passkey"));

    register_passkey(&app, &user, "Phone").await;

    let after = mfa::get_mfa_status::run(&Account::User(user.clone())).await?;
    assert_eq!(after.passkeys_count, 1, "the passkey counts");
    assert!(
        !after.methods.iter().any(|m| m == "passkey"),
        "passkeys are not an MFA challenge method"
    );
    assert!(after.enabled, "the account has an MFA factor");
    Ok(())
}

#[laravel::test]
async fn verifying_a_challenge_with_the_passkey_method_is_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    register_passkey(&app, &user, "Phone").await;

    let account = Account::User(user.clone());
    let challenge = mfa::create_mfa_challenge::run(&account, &account.available_mfa_methods().await?).await?;

    // The passkey method isn't one a challenge accepts (only totp, email, recovery_code)...
    app.post("/api/auth/mfa/verify")
        .json(json!({
            "challenge_token": challenge.challenge_token,
            "method": "passkey",
            "code": "not-a-passkey-code",
        }))
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("method", "invalid")]);

    Ok(())
}

#[laravel::test]
async fn wiping_mfa_factors_removes_passkeys(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    register_passkey(&app, &user, "Phone").await;
    assert!(user.has_passkeys_enabled().await?);

    mfa::wipe_mfa_factors::run(&mut Account::User(user.clone())).await?;

    assert!(
        !user.has_passkeys_enabled().await?,
        "the passkeys are gone with the MFA factors"
    );
    assert!(
        laravel_passkeys::Passkey::first_where(laravel_passkeys::Passkey::user_id.eq(user.passkey_user_id()),)
            .await?
            .is_none(),
        "the passkey row is deleted"
    );
    Ok(())
}
