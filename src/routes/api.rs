use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::{UserApiGuard, UserRefreshGuard};
use crate::http::handlers::api::{account, auth, mfa, passkeys};
use crate::http::handlers::health;
use crate::http::middleware::{
    ensure_email_is_verified::ensure_email_is_verified, throttle_auth, throttle_auth_account, throttle_mfa_account,
    throttle_otp, throttle_passkey_login, throttle_password_confirm, throttle_six_per_minute,
};

pub fn routes(route: &mut Router) {
    // Thêm docs vào API routes để tránh hoàn toàn Inertia fallback
    route.get("/docs", crate::http::docs::serve_scalar_ui);
    route.get("/docs/openapi.json", crate::http::docs::serve_openapi);

    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/health", health::show);

    route.prefix("/auth").group(|route| {
        route
            .middleware(throttle_auth)
            .middleware(throttle_auth_account)
            .group(|route| {
                route.post("/register", auth::register);
                route.post("/login", auth::login);
                route.post("/password/forgot", auth::forgot_password);
                route.post("/password/reset", auth::reset_password);
            });

        route
            .post("/refresh", auth::refresh)
            .middleware(Authenticate::via::<UserRefreshGuard>());

        route
            .post("/email/verify", auth::verify_email)
            .middleware(throttle_six_per_minute);

        route.middleware(Authenticate::via::<UserApiGuard>()).group(|route| {
            route.post("/logout", auth::logout);
            route.post("/logout-all", auth::logout_all);
            route
                .post("/email/resend", auth::resend_verification)
                .middleware(throttle_six_per_minute);
        });
    });

    route.prefix("/auth/mfa").middleware(throttle_otp).group(|route| {
        route.post("/email/send", mfa::send_email_code);
        route
            .post("/verify", mfa::verify_challenge)
            .middleware(throttle_mfa_account);
        route.post("/passkey/options", passkeys::mfa_passkey_options);
        route
            .post("/passkey/verify", passkeys::verify_mfa_passkey)
            .middleware(throttle_mfa_account);
    });

    route
        .prefix("/auth/passkey")
        .middleware(throttle_passkey_login)
        .group(|route| {
            route.post("/options", passkeys::login_options);
            route.post("/login", passkeys::login);
        });

    route
        .post("/account/email/confirm", account::confirm_email_change)
        .middleware(throttle_six_per_minute);

    route
        .prefix("/account")
        .middleware(Authenticate::via::<UserApiGuard>())
        .group(|route| {
            route
                .delete("/", account::destroy_account)
                .middleware(throttle_password_confirm);
            route.get("/profile", account::show_profile);
            route
                .patch("/profile", account::update_profile)
                .middleware(throttle_password_confirm);
            route.delete("/email/pending", account::cancel_email_change);
            route
                .put("/password", account::update_password)
                .middleware(throttle_password_confirm);
            route.get("/sessions", account::list_sessions);
            route.delete("/sessions/{session}", account::destroy_session);
        });

    route
        .prefix("/account")
        .middleware(Authenticate::via::<UserApiGuard>())
        .middleware(ensure_email_is_verified)
        .group(|route| {
            route.prefix("/mfa").group(|route| {
                route.get("/", mfa::status);
                route
                    .post("/totp", mfa::store_totp)
                    .middleware(throttle_password_confirm);
                route.post("/totp/confirm", mfa::confirm_totp).middleware(throttle_otp);
                route
                    .delete("/totp", mfa::destroy_totp)
                    .middleware(throttle_password_confirm);
                route
                    .post("/email", mfa::store_email_otp)
                    .middleware(throttle_password_confirm);
                route
                    .delete("/email", mfa::destroy_email_otp)
                    .middleware(throttle_password_confirm);
                route.get("/recovery-codes", mfa::show_recovery_codes);
                route
                    .post("/recovery-codes", mfa::regenerate_recovery_codes)
                    .middleware(throttle_password_confirm);
            });

            route.prefix("/passkeys").group(|route| {
                route
                    .post("/options", passkeys::registration_options)
                    .middleware(throttle_password_confirm);
                route.get("/", passkeys::index);
                route.post("/", passkeys::store);
                route
                    .delete("/{passkeyId}", passkeys::destroy)
                    .middleware(throttle_password_confirm);
            });

            route.prefix("/trusted-devices").group(|route| {
                route.get("/", mfa::list_trusted_devices);
                route.delete("/{trustedDevice}", mfa::destroy_trusted_device);
            });
        });
}
