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

pub async fn send_email_code(input: ValidRequest<MfaChallengeInput>) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(input.request());
    let (challenge, account) = mfa_actions::find_challenge_for_guard(AuthGuard::Manager, &input.challenge_token)
        .await
        .map_err(api_err)?;

    db::transaction(async |_| {
        mfa_actions::send_email_otp(&challenge, &account, locale)
            .await
            .map_err(api_err)
    })
    .await?;

    Ok((StatusCode::ACCEPTED, ()).into_response())
}

pub async fn verify_challenge(input: ValidRequest<VerifyMfaChallengeInput>) -> laravel::Result<Response> {
    let request = input.request();
    let locale = set_locale::resolve_from_request(request);
    let device_name = resolve_device_name(input.device_name.as_deref(), request.header("user-agent"));
    let remember_device = input.remember_device.unwrap_or(false);
    let ip = request.ip().to_string();
    let user_agent = request.header("user-agent").map(str::to_owned);

    let method =
        MfaMethod::from_str_value(&input.method).ok_or_else(|| api_err(MfaException::method_not_available()))?;

    let (mut challenge, account) = mfa_actions::find_challenge_for_guard(AuthGuard::Manager, &input.challenge_token)
        .await
        .map_err(api_err)?;

    mfa_actions::reserve_attempt(&mut challenge, &account, method)
        .await
        .map_err(api_err)?;

    let challenge_id = challenge.id;
    let result = db::transaction(async |_| {
        mfa_actions::verify_and_complete_challenge(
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

pub async fn status(manager: Authenticated<Manager>) -> laravel::Result<Response> {
    let account = Account::Manager((*manager).clone());
    let data: MfaStatusResource = mfa_actions::get_mfa_status(&account).await?;
    Ok(ApiResource::make(data).into_response())
}

pub async fn store_totp(
    manager: Authenticated<Manager>,
    Valid(_input): Valid<ConfirmPasswordInput>,
) -> laravel::Result<Response> {
    let mut account = Account::Manager((*manager).clone());
    let setup: TotpSetupResource =
        db::transaction(async |_| mfa_actions::enable_totp(&mut account).await.map_err(api_err)).await?;

    Ok(ApiResource::make(setup).into_response())
}

pub async fn confirm_totp(
    manager: Authenticated<Manager>,
    input: ValidRequest<ConfirmTotpInput>,
) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(input.request());
    let mut account = Account::Manager((*manager).clone());

    let (codes, email_otp_disabled) = db::transaction(async |_| {
        mfa_actions::confirm_totp(&mut account, &input.code, locale)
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

pub async fn destroy_totp(
    manager: Authenticated<Manager>,
    input: ValidRequest<ConfirmPasswordInput>,
) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(input.request());
    let mut account = Account::Manager((*manager).clone());

    db::transaction(async |_| mfa_actions::disable_totp(&mut account, locale).await.map_err(api_err)).await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

pub async fn store_email_otp(
    manager: Authenticated<Manager>,
    input: ValidRequest<ConfirmPasswordInput>,
) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(input.request());
    let mut account = Account::Manager((*manager).clone());

    db::transaction(async |_| {
        mfa_actions::enable_email_otp(&mut account, locale)
            .await
            .map_err(api_err)
    })
    .await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

pub async fn destroy_email_otp(
    manager: Authenticated<Manager>,
    input: ValidRequest<ConfirmPasswordInput>,
) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(input.request());
    let mut account = Account::Manager((*manager).clone());

    db::transaction(async |_| {
        mfa_actions::disable_email_otp(&mut account, locale)
            .await
            .map_err(api_err)
    })
    .await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

pub async fn show_recovery_codes(manager: Authenticated<Manager>) -> laravel::Result<Response> {
    let data = RecoveryCodeStatusResource::from(RecoveryCodeStatusData {
        remaining: manager.remaining_recovery_codes_count(),
    });
    Ok(ApiResource::make(data).into_response())
}

pub async fn regenerate_recovery_codes(
    manager: Authenticated<Manager>,
    Valid(_input): Valid<ConfirmPasswordInput>,
) -> laravel::Result<Response> {
    let mut account = Account::Manager((*manager).clone());
    let data = db::transaction(async |_| {
        mfa_actions::regenerate_recovery_codes(&mut account)
            .await
            .map_err(api_err)
    })
    .await?;

    Ok(ApiResource::make(RecoveryCodesResource::from(data)).into_response())
}

pub async fn list_trusted_devices(manager: Authenticated<Manager>, request: Request) -> laravel::Result<Response> {
    let q = validated_query(&request, &trusted_device_query_spec(), |_, _, _| {})?;
    let account = Account::Manager((*manager).clone());
    let page = TrustedDeviceQuery::list(&account, &q).await?;
    let items: Vec<serde_json::Value> = page
        .items
        .iter()
        .map(|d| serialize_trusted_device(d, Some(&q)))
        .collect();

    Ok(ApiResource::collection_paginated(items, PaginationMeta::from_page_meta(page.pagination)).into_response())
}

pub async fn destroy_trusted_device(
    manager: Authenticated<Manager>,
    Params(device_id): Params<u64>,
) -> laravel::Result<Response> {
    let account = Account::Manager((*manager).clone());
    let device = TrustedDeviceQuery::find_or_fail(&account, device_id).await?;
    device.delete().await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}
