mod passkey_support;
/// Passkey registration: `GET /user/passkeys/options` and `POST /user/passkeys`, with a software
/// authenticator answering the WebAuthn ceremonies.
use app::models::User;
use laravel::testing::prelude::*;
use laravel_passkeys::PasskeyUser;

use passkey_support::Authenticator;

#[laravel::test]
async fn user_can_register_a_passkey(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authenticator = Authenticator::new();

    let options = app.get("/user/passkeys/options").acting_as(&user).await;
    let json = options.assert_ok().json();
    let options_json = &json["options"];
    assert_eq!(options_json["rp"]["id"], "localhost");
    assert_eq!(options_json["user"]["name"], user.email);
    assert_eq!(options_json["authenticatorSelection"]["residentKey"], "required");
    assert_eq!(options_json["attestation"], "none");
    assert!(options_json["challenge"].is_string());

    let response = passkey_support::register(&app, &user, &mut authenticator, "MacBook Touch ID").await;
    let body = response.assert_ok().json();
    assert_eq!(body["status"], "passkey-registered");
    assert_eq!(body["name"], "MacBook Touch ID");

    let passkey = laravel_passkeys::Passkey::first_where(laravel_passkeys::Passkey::user_id.eq(user.passkey_user_id()))
        .await?
        .expect("the passkey exists");
    assert_eq!(passkey.credential_id, authenticator.id());
    assert_eq!(passkey.credential.transports, ["internal", "hybrid"]);

    // The options are spent, so the same answer doesn't register again...
    app.post("/user/passkeys")
        .acting_as(&user)
        .with_cookies_from(&options)
        .json(serde_json::json!({ "name": "Again", "credential": authenticator.last_credential.clone() }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["credential"]);

    // The next options exclude the registered passkey...
    let next = app.get("/user/passkeys/options").acting_as(&user).await.json();
    assert_eq!(next["options"]["excludeCredentials"][0]["id"], authenticator.id());

    Ok(())
}

#[laravel::test]
async fn registering_a_passkey_requires_authentication(app: Application) {
    app.get("/user/passkeys/options").await.assert_unauthorized();
    app.post("/user/passkeys")
        .json(serde_json::json!({}))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn registering_a_passkey_rejects_blank_or_overlong_names(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authenticator = Authenticator::new();
    let credential =
        authenticator.register(&app.get("/user/passkeys/options").acting_as(&user).await.json()["options"]);

    app.post("/user/passkeys")
        .acting_as(&user)
        .json(serde_json::json!({ "name": "", "credential": credential }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);

    app.post("/user/passkeys")
        .acting_as(&user)
        .json(serde_json::json!({ "name": "x".repeat(300), "credential": credential }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);
    Ok(())
}

#[laravel::test]
async fn registering_a_passkey_rejects_a_missing_credential(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/user/passkeys")
        .acting_as(&user)
        .json(serde_json::json!({ "name": "Phone" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["credential"]);
    Ok(())
}

#[laravel::test]
async fn registering_a_passkey_rejects_a_credential_from_another_origin(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authenticator = Authenticator::new().with_origin("http://evil.example.com");

    let options = app.get("/user/passkeys/options").acting_as(&user).await;
    let credential = authenticator.register(&options.json()["options"]);

    app.post("/user/passkeys")
        .acting_as(&user)
        .with_cookies_from(&options)
        .json(serde_json::json!({ "name": "Phone", "credential": credential }))
        .await
        .assert_unprocessable();
    Ok(())
}

#[laravel::test]
async fn registering_the_same_credential_twice_fails(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authenticator = Authenticator::new();
    passkey_support::register(&app, &user, &mut authenticator, "First")
        .await
        .assert_ok();

    let options = app.get("/user/passkeys/options").acting_as(&user).await;
    let credential = authenticator.register(&options.json()["options"]);
    app.post("/user/passkeys")
        .acting_as(&user)
        .with_cookies_from(&options)
        .json(serde_json::json!({ "name": "Second", "credential": credential }))
        .await
        .assert_unprocessable();
    Ok(())
}
