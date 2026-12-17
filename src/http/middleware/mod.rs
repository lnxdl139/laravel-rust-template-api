pub mod assign_request_id;
pub mod ensure_email_is_verified;
pub mod force_json_response;
mod handle_inertia_requests;
pub mod set_locale;
pub mod throttle;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;
pub use throttle::{
    throttle_api, throttle_auth, throttle_auth_account, throttle_mfa_account, throttle_otp, throttle_passkey_login,
    throttle_password_confirm, throttle_six_per_minute,
};

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
