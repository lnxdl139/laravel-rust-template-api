use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn user_can_register(app: Application) {
    let req = app.post("/api/auth/register");
    let payload = json!({
        "name": "Ada Lovelace",
        "email": "ada@example.com",
        "password": "password123",
        "password_confirmation": "password123",
    });
    let _res = req.json(&payload).await.assert_status(201);

    let user = User::query()
        .filter(User::email.eq("ada@example.com"))
        .first()
        .await
        .expect("db error")
        .expect("user should be created");

    assert_eq!(user.name, "Ada Lovelace");
}

#[laravel::test]
async fn registration_requires_unique_email(app: Application) {
    let user = User::factory().create().await.expect("create user");

    let req = app.post("/api/auth/register");
    let payload = json!({
        "name": "Another",
        "email": user.email,
        "password": "password123",
        "password_confirmation": "password123",
    });
    let _res = req.json(&payload).await.assert_status(422);
}
