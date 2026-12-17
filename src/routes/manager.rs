use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::guards::{ManagerApiGuard, ManagerRefreshGuard, RequireManagerRole};
use crate::http::handlers::manager::{account, auth, managers, mfa, users};
use crate::http::middleware::{
    throttle_auth, throttle_auth_account, throttle_mfa_account, throttle_otp, throttle_password_confirm,
};

pub fn routes(route: &mut Router) {
    route.prefix("/manager").group(|route| {
        route.prefix("/auth").group(|route| {
            route
                .middleware(throttle_auth)
                .middleware(throttle_auth_account)
                .group(|route| {
                    route.post("/login", auth::login);
                    route.post("/password/forgot", auth::forgot_password);
                    route.post("/password/reset", auth::reset_password);
                });

            route
                .post("/refresh", auth::refresh)
                .middleware(Authenticate::via::<ManagerRefreshGuard>());

            route.middleware(Authenticate::via::<ManagerApiGuard>()).group(|route| {
                route.post("/logout", auth::logout);
                route.post("/logout-all", auth::logout_all);
            });
        });

        route.prefix("/auth/mfa").middleware(throttle_otp).group(|route| {
            route.post("/email/send", mfa::send_email_code);
            route
                .post("/verify", mfa::verify_challenge)
                .middleware(throttle_mfa_account);
        });

        route
            .prefix("/account")
            .middleware(Authenticate::via::<ManagerApiGuard>())
            .group(|route| {
                route.get("/profile", account::show_profile);
                route.patch("/profile", account::update_profile);
                route
                    .put("/password", account::update_password)
                    .middleware(throttle_password_confirm);
                route.get("/sessions", account::list_sessions);
                route.delete("/sessions/{session}", account::destroy_session);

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

                route.prefix("/trusted-devices").group(|route| {
                    route.get("/", mfa::list_trusted_devices);
                    route.delete("/{trustedDevice}", mfa::destroy_trusted_device);
                });
            });

        route.middleware(Authenticate::via::<ManagerApiGuard>()).group(|route| {
            route
                .prefix("/users")
                .middleware(RequireManagerRole::any_manager())
                .group(|route| {
                    route.get("/", users::index);
                    route.post("/", users::store);
                    route.get("/{user}", users::show);
                    route.put("/{user}", users::update);
                    route.patch("/{user}", users::update);
                    route.delete("/{user}", users::destroy);
                });

            route
                .prefix("/managers")
                .middleware(RequireManagerRole::super_manager_only())
                .group(|route| {
                    route.get("/", managers::index);
                    route.post("/", managers::store);
                    route.get("/{manager}", managers::show);
                    route.put("/{manager}", managers::update);
                    route.patch("/{manager}", managers::update);
                    route.delete("/{manager}", managers::destroy);
                });
        });
    });
}
