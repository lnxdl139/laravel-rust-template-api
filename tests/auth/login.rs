use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn user_can_login(app: Application) {
    let user = User::factory()
        .password("password123")
        .create()
        .await
        .expect("create user");

    let request = app.post("/api/auth/login");
    let payload = json!({
        "email": user.email,
        "password": "password123",
    });
    let res = request.json(&payload).await;
    res.assert_ok();

    let body = res.json();
    assert!(body["data"]["access_token"].is_string());
}
