mod schemas;

pub use schemas::*;

use utoipa::OpenApi;
use utoipa::openapi::Components;
use utoipa_scalar::Servable;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Laravel for Rust API",
        version = "1.0.0",
        description = "REST API for the Laravel for Rust template application.",
    ),
    paths(
        // System
        crate::http::handlers::health::show,

        // User auth
        crate::http::handlers::api::auth::register,
        crate::http::handlers::api::auth::login,
        crate::http::handlers::api::auth::refresh,
        crate::http::handlers::api::auth::logout,
        crate::http::handlers::api::auth::logout_all,
        crate::http::handlers::api::auth::forgot_password,
        crate::http::handlers::api::auth::reset_password,
        crate::http::handlers::api::auth::verify_email,
        crate::http::handlers::api::auth::resend_verification,

        // User MFA
        crate::http::handlers::api::mfa::status,
        crate::http::handlers::api::mfa::send_email_code,
        crate::http::handlers::api::mfa::verify_challenge,
        crate::http::handlers::api::mfa::store_totp,
        crate::http::handlers::api::mfa::confirm_totp,
        crate::http::handlers::api::mfa::destroy_totp,
        crate::http::handlers::api::mfa::store_email_otp,
        crate::http::handlers::api::mfa::destroy_email_otp,
        crate::http::handlers::api::mfa::show_recovery_codes,
        crate::http::handlers::api::mfa::regenerate_recovery_codes,
        crate::http::handlers::api::mfa::list_trusted_devices,
        crate::http::handlers::api::mfa::destroy_trusted_device,

        // User account
        crate::http::handlers::api::account::show_profile,
        crate::http::handlers::api::account::update_profile,
        crate::http::handlers::api::account::destroy_account,
        crate::http::handlers::api::account::confirm_email_change,
        crate::http::handlers::api::account::cancel_email_change,
        crate::http::handlers::api::account::update_password,
        crate::http::handlers::api::account::list_sessions,
        crate::http::handlers::api::account::destroy_session,

        // Manager auth
        crate::http::handlers::manager::auth::login,
        crate::http::handlers::manager::auth::refresh,
        crate::http::handlers::manager::auth::logout,
        crate::http::handlers::manager::auth::logout_all,
        crate::http::handlers::manager::auth::forgot_password,
        crate::http::handlers::manager::auth::reset_password,

        // Manager MFA
        crate::http::handlers::manager::mfa::status,
        crate::http::handlers::manager::mfa::send_email_code,
        crate::http::handlers::manager::mfa::verify_challenge,
        crate::http::handlers::manager::mfa::store_totp,
        crate::http::handlers::manager::mfa::confirm_totp,
        crate::http::handlers::manager::mfa::destroy_totp,
        crate::http::handlers::manager::mfa::store_email_otp,
        crate::http::handlers::manager::mfa::destroy_email_otp,
        crate::http::handlers::manager::mfa::show_recovery_codes,
        crate::http::handlers::manager::mfa::regenerate_recovery_codes,
        crate::http::handlers::manager::mfa::list_trusted_devices,
        crate::http::handlers::manager::mfa::destroy_trusted_device,

        // Manager account
        crate::http::handlers::manager::account::show_profile,
        crate::http::handlers::manager::account::update_profile,
        crate::http::handlers::manager::account::update_password,
        crate::http::handlers::manager::account::list_sessions,
        crate::http::handlers::manager::account::destroy_session,

        // Manager: user management
        crate::http::handlers::manager::users::index,
        crate::http::handlers::manager::users::store,
        crate::http::handlers::manager::users::show,
        crate::http::handlers::manager::users::update,
        crate::http::handlers::manager::users::destroy,

        // Manager: manager management
        crate::http::handlers::manager::managers::index,
        crate::http::handlers::manager::managers::store,
        crate::http::handlers::manager::managers::show,
        crate::http::handlers::manager::managers::update,
        crate::http::handlers::manager::managers::destroy,
    ),
    tags(
        (name = "System", description = "Service health and status"),
        (name = "User Auth", description = "User authentication and email verification"),
        (name = "User MFA", description = "User multi-factor authentication"),
        (name = "User Account", description = "Authenticated user profile, password, sessions, and account deletion"),
        (name = "Manager Auth", description = "Manager authentication and email verification"),
        (name = "Manager MFA", description = "Manager multi-factor authentication"),
        (name = "Manager Account", description = "Authenticated manager profile, password, and sessions"),
        (name = "Manager Users", description = "Manager management of user accounts"),
        (name = "Manager Managers", description = "Manager management of manager accounts"),
    ),
    components(schemas(
        crate::docs::ErrorEnvelope,
        crate::docs::HealthResponse,
        crate::http::resources::TokenResource,
        crate::http::resources::MfaChallengeResource,
        crate::http::resources::SessionResource,
        crate::http::resources::RecoveryCodesResource,
        crate::http::resources::RoleResource,
        crate::data::MfaStatusData,
        crate::data::TotpSetupData,
        crate::data::RecoveryCodeStatusData,
        crate::http::requests::LoginInput,
        crate::http::requests::RegisterInput,
        crate::http::requests::ForgotPasswordInput,
        crate::http::requests::ResetPasswordInput,
        crate::http::requests::VerifyEmailInput,
        crate::http::requests::UpdateUserProfileInput,
        crate::http::requests::UpdatePasswordInput,
        crate::http::requests::ConfirmPasswordInput,
        crate::http::requests::ConfirmEmailChangeInput,
        crate::http::requests::MfaChallengeInput,
        crate::http::requests::VerifyMfaChallengeInput,
        crate::http::requests::ConfirmTotpInput,
        crate::http::requests::StoreUserInput,
        crate::http::requests::UpdateUserInput,
        crate::http::requests::StoreManagerInput,
        crate::http::requests::UpdateManagerInput,
        crate::http::requests::UpdateManagerProfileInput,
    )),
    security(
        ("BearerAuth" = []),
    ),
)]
pub struct ApiDoc;

pub fn build_openapi() -> utoipa::openapi::OpenApi {
    let mut spec = ApiDoc::openapi();

    let mut components = Components::new();
    components.add_security_scheme("BearerAuth", crate::docs::bearer_auth_scheme());
    spec.components = Some(components);

    spec
}

pub async fn serve_openapi() -> axum::Json<utoipa::openapi::OpenApi> {
    axum::Json(build_openapi())
}

pub async fn serve_scalar_ui() -> axum::response::Html<String> {
    let openapi = build_openapi();
    let scalar = utoipa_scalar::Scalar::with_url("/api/docs/openapi.json", openapi);
    axum::response::Html(scalar.to_html())
}
