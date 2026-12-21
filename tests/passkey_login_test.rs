mod passkey_support;
/// Passkey login: `GET /passkeys/login/options` and `POST /passkeys/login` — the guest
/// ceremony, with forgery, replay, and expiry checks.
use app::models::User;
use laravel::testing::{TestResponse, prelude::*};
use serde_json::json;

use passkey_support::Authenticator;

async fn login_options(app: &Application) -> TestResponse {
    app.get("/passkeys/login/options").await
}

#[laravel::test]
async fn user_can_login_with_a_passkey(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authenticator = Authenticator::new();
    passkey_support::register(&app, &user, &mut authenticator, "Phone")
        .await
        .assert_ok();

    let options = login_options(&app).await;
    let json = options.assert_ok().json();
    assert_eq!(json["options"]["rpId"], "localhost");
    assert!(json["options"]["challenge"].is_string());

    let credential = authenticator.sign(&json["options"]);
    app.post("/passkeys/login")
        .with_cookies_from(&options)
        .json(json!({ "credential": credential }))
        .await
        .assert_ok()
        .assert_authenticated();

    Ok(())
}

#[laravel::test]
async fn guests_may_start_a_login_ceremony_but_authenticated_users_are_redirected(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/passkeys/login/options").await.assert_ok();
    app.get("/passkeys/login/options")
        .acting_as(&user)
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn login_rejects_a_forged_signature(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authenticator = Authenticator::new();
    passkey_support::register(&app, &user, &mut authenticator, "Phone")
        .await
        .assert_ok();

    // Another key claiming the same credential ID: the signature won't verify...
    let mut forger = Authenticator::new();
    forger.credential_id = authenticator.credential_id.clone();
    forger.user_handle = authenticator.user_handle.clone();
    let options = login_options(&app).await;
    let credential = forger.sign(&options.json()["options"]);
    app.post("/passkeys/login")
        .with_cookies_from(&options)
        .json(json!({ "credential": credential }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["credential"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_rejects_an_unknown_passkey(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;
    let mut stranger = Authenticator::new();

    let options = login_options(&app).await;
    let credential = stranger.sign(&options.json()["options"]);
    app.post("/passkeys/login")
        .with_cookies_from(&options)
        .json(json!({ "credential": credential }))
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("credential", "Passkey not recognized.")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_rejects_a_low_signature_counter(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authenticator = Authenticator::new();
    passkey_support::register(&app, &user, &mut authenticator, "Phone")
        .await
        .assert_ok();

    // A clone whose counter didn't go up; verified through the crate's action...
    authenticator.counter = 0;
    let options_json = login_options(&app).await.json();
    let options: laravel_passkeys::webauthn::RequestOptions = serde_json::from_value(serde_json::json!({
        "challenge": options_json["options"]["challenge"],
        "rp_id": "localhost",
        "allow_credentials": [],
        "timeout": 60_000,
    }))
    .expect("request options");
    let credential_value = authenticator.sign(&options_json["options"]);
    let credential =
        laravel_passkeys::webauthn::PublicKeyCredential::from_json(&credential_value).expect("a credential");

    let passkeys = laravel_passkeys::Passkeys::<User>::new();
    let error = passkeys
        .verify(&credential, &options, None)
        .await
        .expect_err("a low counter is refused");
    assert!(format!("{error:?}").contains("verify passkey"), "{error:?}");

    Ok(())
}

#[laravel::test]
async fn login_options_expire_and_their_challenge_works_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authenticator = Authenticator::new();
    passkey_support::register(&app, &user, &mut authenticator, "Phone")
        .await
        .assert_ok();

    // Answered after the timeout has passed...
    let options = login_options(&app).await;
    let credential = authenticator.sign(&options.json()["options"]);
    app.travel(5.minutes());
    app.post("/passkeys/login")
        .with_cookies_from(&options)
        .json(json!({ "credential": credential }))
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("credential", "Unable to verify passkey.")])
        .assert_guest();

    // The same answer sent twice: the challenge is spent after the first...
    let options = login_options(&app).await;
    let credential = authenticator.sign(&options.json()["options"]);
    app.post("/passkeys/login")
        .with_cookies_from(&options)
        .json(json!({ "credential": credential }))
        .await
        .assert_ok();
    app.post("/passkeys/login")
        .with_cookies_from(&options)
        .json(json!({ "credential": credential }))
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("credential", "Passkey verification session expired.")])
        .assert_guest();

    Ok(())
}
