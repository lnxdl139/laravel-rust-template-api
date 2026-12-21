use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    let _res = app
        .get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn unknown_api_route_returns_404_with_error_envelope(app: Application) {
    let response = app.get("/api/unknown").await;
    response
        .assert_not_found()
        .assert_json_path("code", "resource.not_found");
}

#[laravel::test]
async fn wrong_method_on_known_route_returns_405_with_error_envelope(app: Application) {
    let response = app.get("/api/auth/login").await;
    response
        .assert_method_not_allowed()
        .assert_json_path("code", "request.method_not_allowed");
}

#[laravel::test]
async fn six_per_minute_throttle_returns_429(app: Application) {
    for _ in 0..6 {
        let _ = app.post("/api/auth/email/verify").await;
    }
    let response = app.post("/api/auth/email/verify").await;
    response
        .assert_too_many_requests()
        .assert_json_path("code", "request.too_many");
}
