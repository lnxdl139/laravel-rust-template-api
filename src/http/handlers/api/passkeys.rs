use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{IntoResponse, Request, Response, StatusCode};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::mfa as mfa_actions;
use crate::enums::{AuthGuard, MfaMethod};
use crate::exceptions::{ApiException, MfaException};
use crate::http::middleware::set_locale;
use crate::http::requests::{
    ConfirmPasswordInput, MfaChallengeInput, PasskeyLoginInput, StorePasskeyInput, VerifyMfaPasskeyInput,
    validated_query,
};
use crate::http::resources::{ApiResource, PaginationMeta, PasskeyOptionsResource, TokenResource, serialize_passkey};
use crate::models::{Account, User};
use crate::queries::{PasskeyQuery, passkey_query_spec};
use crate::support::http::resolve_device_name;

fn api_err(err: ApiException) -> laravel::Error {
    laravel::Error::new(err.status, err)
}

/// Get WebAuthn options for MFA passkey authentication (step 1 of 2).
#[utoipa::path(
    post,
    path = "/api/mfa/passkey/options",
    request_body = crate::http::requests::MfaChallengeInput,
    responses(
        (status = 200, description = "WebAuthn authentication options", body = crate::http::resources::PasskeyOptionsResource),
        (status = 400, description = "Invalid challenge token", body = crate::docs::ErrorEnvelope),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn mfa_passkey_options(Valid(input): Valid<MfaChallengeInput>) -> laravel::Result<Response> {
    let (mut challenge, account) = mfa_actions::find_challenge_for_guard(AuthGuard::User, &input.challenge_token)
        .await
        .map_err(api_err)?;

    let Account::User(user) = account else {
        return Err(api_err(MfaException::method_not_available()));
    };

    let options = db::transaction(async |_| {
        mfa_actions::generate_mfa_passkey_options(&mut challenge, &user)
            .await
            .map_err(api_err)
    })
    .await?;

    Ok(ApiResource::make(PasskeyOptionsResource {
        options,
        options_token: None,
    })
    .into_response())
}

/// Verify WebAuthn credential for MFA passkey (step 2 of 2).
#[utoipa::path(
    post,
    path = "/api/mfa/passkey/verify",
    request_body = crate::http::requests::VerifyMfaPasskeyInput,
    responses(
        (status = 200, description = "Token pair returned", body = crate::http::resources::TokenResource),
        (status = 400, description = "Invalid credential or challenge", body = crate::docs::ErrorEnvelope),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn verify_mfa_passkey(input: ValidRequest<VerifyMfaPasskeyInput>) -> laravel::Result<Response> {
    let request = input.request();
    let device_name = resolve_device_name(input.device_name.as_deref(), request.header("user-agent"));
    let remember_device = input.remember_device.unwrap_or(false);
    let ip = request.ip().to_string();
    let user_agent = request.header("user-agent").map(str::to_owned);

    let (mut challenge, account) = mfa_actions::find_challenge_for_guard(AuthGuard::User, &input.challenge_token)
        .await
        .map_err(api_err)?;

    mfa_actions::reserve_attempt(&mut challenge, &account, MfaMethod::Passkey)
        .await
        .map_err(api_err)?;

    let challenge_id = challenge.id;
    let result = db::transaction(async |_| {
        mfa_actions::verify_mfa_passkey_and_complete(
            challenge_id,
            &input.credential,
            &device_name,
            remember_device,
            Some(&ip),
            user_agent.as_deref(),
        )
        .await
        .map_err(api_err)
    })
    .await?;

    Ok(ApiResource::make(TokenResource::from_mfa_result(&result)).into_response())
}

/// Get WebAuthn options for passwordless passkey login (step 1 of 2).
#[utoipa::path(
    get,
    path = "/api/passkeys/login-options",
    responses(
        (status = 200, description = "WebAuthn login options", body = crate::http::resources::PasskeyOptionsResource),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn login_options() -> laravel::Result<Response> {
    let data = mfa_actions::generate_passkey_login_options().await?;
    Ok(ApiResource::make(PasskeyOptionsResource {
        options: data.options,
        options_token: Some(data.options_token),
    })
    .into_response())
}

/// Verify WebAuthn credential for passwordless login (step 2 of 2).
#[utoipa::path(
    post,
    path = "/api/passkeys/login",
    request_body = crate::http::requests::PasskeyLoginInput,
    responses(
        (status = 200, description = "Token pair returned", body = crate::http::resources::TokenResource),
        (status = 400, description = "Invalid credential or options token", body = crate::docs::ErrorEnvelope),
    ),
    security((), ("BearerAuth" = [])),
)]
pub async fn login(input: ValidRequest<PasskeyLoginInput>) -> laravel::Result<Response> {
    let request = input.request();
    let device_name = resolve_device_name(input.device_name.as_deref(), request.header("user-agent"));
    let ip = request.ip().to_string();
    let user_agent = request.header("user-agent").map(str::to_owned);

    let result = db::transaction(async |_| {
        mfa_actions::login_with_passkey(
            &input.options_token,
            &input.credential,
            &device_name,
            Some(&ip),
            user_agent.as_deref(),
        )
        .await
        .map_err(api_err)
    })
    .await?;

    Ok(ApiResource::make(TokenResource::from_mfa_result(&result)).into_response())
}

/// Get WebAuthn options for passkey registration (authenticated user).
#[utoipa::path(
    post,
    path = "/api/passkeys/registration-options",
    request_body = crate::http::requests::ConfirmPasswordInput,
    responses(
        (status = 200, description = "WebAuthn registration options", body = crate::http::resources::PasskeyOptionsResource),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn registration_options(
    user: Authenticated<User>,
    Valid(_input): Valid<ConfirmPasswordInput>,
) -> laravel::Result<Response> {
    let options = mfa_actions::generate_passkey_registration_options(&user).await?;
    Ok(ApiResource::make(PasskeyOptionsResource {
        options,
        options_token: None,
    })
    .into_response())
}

/// List registered passkeys for the authenticated user.
#[utoipa::path(
    get,
    path = "/api/passkeys",
    params(
        ("page" = Option<u64>, Query, description = "Page number"),
        ("per_page" = Option<u64>, Query, description = "Items per page"),
    ),
    responses(
        (status = 200, description = "Paginated list of passkeys", body = serde_json::Value),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn index(user: Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let q = validated_query(&request, &passkey_query_spec(), |_, _, _| {})?;
    let page = PasskeyQuery::list(&user, &q).await?;
    let items: Vec<serde_json::Value> = page.items.iter().map(|p| serialize_passkey(p, Some(&q))).collect();

    Ok(ApiResource::collection_paginated(items, PaginationMeta::from_page_meta(page.pagination)).into_response())
}

/// Register a new passkey for the authenticated user.
#[utoipa::path(
    post,
    path = "/api/passkeys",
    request_body = crate::http::requests::StorePasskeyInput,
    responses(
        (status = 201, description = "Passkey registered", body = serde_json::Value),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
        (status = 422, description = "Validation failed", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn store(user: Authenticated<User>, input: ValidRequest<StorePasskeyInput>) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(input.request());
    let (passkey, email_otp_disabled) = db::transaction(async |_| {
        mfa_actions::register_passkey(&user, &input.name, &input.credential, locale)
            .await
            .map_err(api_err)
    })
    .await?;

    Ok(ApiResource::created(serialize_passkey(&passkey, None))
        .with_meta([("email_otp_disabled", serde_json::json!(email_otp_disabled))])
        .into_response())
}

/// Delete a registered passkey.
#[utoipa::path(
    delete,
    path = "/api/passkeys/{passkey_id}",
    params(
        ("passkey_id" = u64, Path, description = "Passkey ID"),
    ),
    request_body = crate::http::requests::ConfirmPasswordInput,
    responses(
        (status = 204, description = "Passkey deleted"),
        (status = 401, description = "Unauthorized", body = crate::docs::ErrorEnvelope),
        (status = 404, description = "Passkey not found", body = crate::docs::ErrorEnvelope),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn destroy(
    user: Authenticated<User>,
    Params(passkey_id): Params<u64>,
    input: ValidRequest<ConfirmPasswordInput>,
) -> laravel::Result<Response> {
    let locale = set_locale::resolve_from_request(input.request());
    let passkey = PasskeyQuery::find_or_fail(&user, passkey_id).await?;

    db::transaction(async |_| {
        mfa_actions::delete_passkey(&user, &passkey, locale)
            .await
            .map_err(api_err)
    })
    .await?;

    Ok((StatusCode::NO_CONTENT, ()).into_response())
}
