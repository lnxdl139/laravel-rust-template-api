use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{IntoResponse, Request, Response, StatusCode};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::mfa as mfa_actions;
use crate::data::RecoveryCodeStatusData;
use crate::enums::{AuthGuard, MfaMethod};
use crate::exceptions::{ApiException, MfaException};
use crate::http::middleware::set_locale;
use crate::http::requests::{
    ConfirmPasswordInput, ConfirmTotpInput, MfaChallengeInput, VerifyMfaChallengeInput, validated_query,
};
use crate::http::resources::{
    ApiResource, MfaStatusResource, PaginationMeta, RecoveryCodeStatusResource, RecoveryCodesResource, TokenResource,
    TotpSetupResource, serialize_trusted_device,
};
use crate::models::{Account, Manager};
use crate::queries::{TrustedDeviceQuery, trusted_device_query_spec};
use crate::support::http::resolve_device_name;

fn api_err(err: ApiException) -> laravel::Error {
    laravel::Error::new(err.status, err)
}

/// Send email OTP code for manager MFA challenge.
#[utoipa::path(
    tag = "Manager MFA",
    post,
    path = "/api/manager/mfa/email/send",
    request_body = crate::http::requests::MfaChallengeInput,
    responses(
        (status = 202, description = "Email OTP sent"),
        (status = 400, description = "Invalid challenge token", body = crate::docs::ErrorEnvelope),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn send_email_code(input: ValidRequest<MfaChallengeInput>) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(input.request());
    let (challenge, account) = mfa_actions::find_challenge_for_guard::run(AuthGuard::Manager, &input.challenge_token)
        .await
        .map_err(api_err)?;

    db::transaction(async |_| {
        mfa_actions::send_email_otp::run(&challenge, &account, locale)
            .await
            .map_err(api_err)
    })
    .await?;

    Ok((StatusCode::ACCEPTED, ()).into_response())
}

/// Verify MFA challenge for manager (TOTP, email OTP, or recovery code).
#[utoipa::path(
    tag = "Manager MFA",
    post,
    path = "/api/manager/mfa/verify",
    request_body = crate::http::requests::VerifyMfaChallengeInput,
    responses(
        (status = 200, description = "Token pair returned", body = crate::http::resources::TokenResource),
        (status = 400, description = "Invalid code or challenge", body = crate::docs::ErrorEnvelope),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn verify_challenge(input: ValidRequest<VerifyMfaChallengeInput>) -> laravel::Result<Response> {
    let request = input.request();
    let locale = set_locale::resolve_from_request(request);
    let device_name = resolve_device_name(input.device_name.as_deref(), request.header("user-agent"));
    let remember_device = input.remember_device.unwrap_or(false);
    let ip = request.ip().to_string();
    let user_agent = request.header("user-agent").map(str::to_owned);

    let method =
        MfaMethod::from_str_value(&input.method).ok_or_else(|| api_err(MfaException::method_not_available()))?;

    let (mut challenge, account) =
        mfa_actions::find_challenge_for_guard::run(AuthGuard::Manager, &input.challenge_token)
            .await
            .map_err(api_err)?;

    mfa_actions::reserve_attempt::run(&mut challenge, &account, method)
        .await
        .map_err(api_err)?;

    let challenge_id = challenge.id;
    let result = db::transaction(async |_| {
        mfa_actions::verify_and_complete_challenge::run(
            AuthGuard::Manager,
            challenge_id,
            method,
            &input.code,
            &device_name,
            remember_device,
            Some(&ip),
            user_agent.as_deref(),
            locale,
        )
        .await
        .map_err(api_err)
    })
    .await?;

    Ok(ApiResource::make(TokenResource::from_mfa_result(&result)).into_response())
}

/// Get current MFA status for the authenticated manager.
#[utoipa::path(
    tag = "Manager MFA",
    get,
    path = "/api/manager/mfa/status",
    responses(
        (status = 200, description = "MFA status", body = crate::http::resources::MfaStatusResource),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn status(manager: Authenticated<Manager>) -> laravel::Result<Response> {
    let account = Account::Manager((*manager).clone());
    let data: MfaStatusResource = mfa_actions::get_mfa_status::run(&account).await?;
    Ok(ApiResource::make(data).into_response())
}

/// Initiate TOTP setup for manager (returns secret and QR code).
#[utoipa::path(
    tag = "Manager MFA",
    post,
    path = "/api/manager/mfa/totp",
    request_body = crate::http::requests::ConfirmPasswordInput,
    responses(
        (status = 200, description = "TOTP setup data (secret, QR code)", body = crate::http::resources::TotpSetupResource),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
        (status = 409, description = "TOTP already enabled", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn store_totp(
    manager: Authenticated<Manager>,
    Valid(_input): Valid<ConfirmPasswordInput>,
) -> laravel::Result<Response> {
    let mut account = Account::Manager((*manager).clone());
    let setup: TotpSetupResource =
        db::transaction(async |_| mfa_actions::enable_totp::run(&mut account).await.map_err(api_err)).await?;

    Ok(ApiResource::make(setup).into_response())
}

/// Confirm TOTP setup for manager with a code, returns recovery codes.
#[utoipa::path(
    tag = "Manager MFA",
    post,
    path = "/api/manager/mfa/totp/confirm",
    request_body = crate::http::requests::ConfirmTotpInput,
    responses(
        (status = 200, description = "TOTP confirmed, recovery codes returned", body = crate::http::resources::RecoveryCodesResource),
        (status = 400, description = "Invalid TOTP code", body = crate::docs::ErrorEnvelope),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn confirm_totp(
    manager: Authenticated<Manager>,
    input: ValidRequest<ConfirmTotpInput>,
) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(input.request());
    let mut account = Account::Manager((*manager).clone());

    let (codes, email_otp_disabled) = db::transaction(async |_| {
        mfa_actions::confirm_totp::run(&mut account, &input.code, locale)
            .await
            .map_err(api_err)
    })
    .await?;

    let resource = ApiResource::make(RecoveryCodesResource {
        recovery_codes: codes.clone(),
        remaining: codes.len(),
    })
    .with_meta([("email_otp_disabled", serde_json::json!(email_otp_disabled))]);

    Ok(resource.into_response())
}

/// Disable TOTP for the authenticated manager.
#[utoipa::path(
    tag = "Manager MFA",
    delete,
    path = "/api/manager/mfa/totp",
    request_body = crate::http::requests::ConfirmPasswordInput,
    responses(
        (status = 204, description = "TOTP disabled"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn destroy_totp(
    manager: Authenticated<Manager>,
    input: ValidRequest<ConfirmPasswordInput>,
) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(input.request());
    let mut account = Account::Manager((*manager).clone());

    db::transaction(async |_| {
        mfa_actions::disable_totp::run(&mut account, locale)
            .await
            .map_err(api_err)
    })
    .await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

/// Enable email OTP for the authenticated manager.
#[utoipa::path(
    tag = "Manager MFA",
    post,
    path = "/api/manager/mfa/email",
    request_body = crate::http::requests::ConfirmPasswordInput,
    responses(
        (status = 204, description = "Email OTP enabled"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn store_email_otp(
    manager: Authenticated<Manager>,
    input: ValidRequest<ConfirmPasswordInput>,
) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(input.request());
    let mut account = Account::Manager((*manager).clone());

    db::transaction(async |_| {
        mfa_actions::enable_email_otp::run(&mut account, locale)
            .await
            .map_err(api_err)
    })
    .await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

/// Disable email OTP for the authenticated manager.
#[utoipa::path(
    tag = "Manager MFA",
    delete,
    path = "/api/manager/mfa/email",
    request_body = crate::http::requests::ConfirmPasswordInput,
    responses(
        (status = 204, description = "Email OTP disabled"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn destroy_email_otp(
    manager: Authenticated<Manager>,
    input: ValidRequest<ConfirmPasswordInput>,
) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(input.request());
    let mut account = Account::Manager((*manager).clone());

    db::transaction(async |_| {
        mfa_actions::disable_email_otp::run(&mut account, locale)
            .await
            .map_err(api_err)
    })
    .await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

/// Get the count of remaining recovery codes for manager.
#[utoipa::path(
    tag = "Manager MFA",
    get,
    path = "/api/manager/mfa/recovery-codes",
    responses(
        (status = 200, description = "Recovery codes status", body = crate::http::resources::RecoveryCodeStatusResource),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn show_recovery_codes(manager: Authenticated<Manager>) -> laravel::Result<Response> {
    let data = RecoveryCodeStatusResource::from(RecoveryCodeStatusData {
        remaining: manager.remaining_recovery_codes_count(),
    });
    Ok(ApiResource::make(data).into_response())
}

/// Regenerate recovery codes for manager (invalidates old ones).
#[utoipa::path(
    tag = "Manager MFA",
    post,
    path = "/api/manager/mfa/recovery-codes/regenerate",
    request_body = crate::http::requests::ConfirmPasswordInput,
    responses(
        (status = 200, description = "New recovery codes generated", body = crate::http::resources::RecoveryCodesResource),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn regenerate_recovery_codes(
    manager: Authenticated<Manager>,
    Valid(_input): Valid<ConfirmPasswordInput>,
) -> laravel::Result<Response> {
    let mut account = Account::Manager((*manager).clone());
    let data = db::transaction(async |_| {
        mfa_actions::regenerate_recovery_codes::run(&mut account)
            .await
            .map_err(api_err)
    })
    .await?;

    Ok(ApiResource::make(RecoveryCodesResource::from(data)).into_response())
}

/// List trusted devices for the authenticated manager.
#[utoipa::path(
    tag = "Manager MFA",
    get,
    path = "/api/manager/mfa/trusted-devices",
    params(
        ("page" = Option<u64>, Query, description = "Page number"),
        ("per_page" = Option<u64>, Query, description = "Items per page"),
    ),
    responses(
        (status = 200, description = "Paginated list of trusted devices", body = serde_json::Value),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn list_trusted_devices(manager: Authenticated<Manager>, request: Request) -> laravel::Result<Response> {
    let q = validated_query(&request, &trusted_device_query_spec(), |_, _, _| {})?;
    let account = Account::Manager((*manager).clone());
    let page = TrustedDeviceQuery::list(&account, &q).await?;
    let items: Vec<serde_json::Value> = page
        .items
        .iter()
        .map(|d| serialize_trusted_device(d, Some(&q)))
        .collect();

    Ok(ApiResource::collection_paginated(items, &PaginationMeta::from_page_meta(page.pagination)).into_response())
}

/// Remove a trusted device for manager.
#[utoipa::path(
    tag = "Manager MFA",
    delete,
    path = "/api/manager/mfa/trusted-devices/{device_id}",
    params(
        ("device_id" = u64, Path, description = "Trusted device ID"),
    ),
    responses(
        (status = 204, description = "Trusted device removed"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
        (status = 404, description = "Trusted device not found", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn destroy_trusted_device(
    manager: Authenticated<Manager>,
    Params(device_id): Params<u64>,
) -> laravel::Result<Response> {
    let account = Account::Manager((*manager).clone());
    let device = TrustedDeviceQuery::find_or_fail(&account, device_id).await?;
    device.delete().await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}
