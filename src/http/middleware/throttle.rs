use laravel::http::middleware::Throttle;
use laravel::http::{Next, middleware};

use laravel::prelude::*;
use laravel::time::ToSpan;
use sha1::{Digest, Sha1};

use crate::enums::AuthGuard;
use crate::models::{Manager, MfaChallengeRecord, User};
use crate::rules::normalize_email;

#[derive(Default)]
#[laravel::input]
#[validate(anyone)]
struct ThrottleEmailPayload {
    email: Option<String>,
    challenge_token: Option<String>,
}

async fn subject_key(request: &Request) -> laravel::Result<String> {
    // `request.user` errors when the route has no request guard and no session (public routes);
    // throttle by IP instead of failing the request.
    if let Ok(Some(user)) = request.user::<User>().await {
        return Ok(format!("user:{}", user.id));
    }
    if let Ok(Some(manager)) = request.user::<Manager>().await {
        return Ok(format!("manager:{}", manager.id));
    }
    Ok(request.ip().to_string())
}

#[middleware]
pub async fn throttle_api(request: Request, next: Next) -> laravel::Result<Response> {
    let key = subject_key(&request).await?;
    Throttle::per_minute(60)
        .bucket("api")
        .by(key)
        .handle(request, next)
        .await
}

#[middleware]
pub async fn throttle_auth(mut request: Request, next: Next) -> laravel::Result<Response> {
    request.load_input().await?;
    let email = request
        .parse::<ThrottleEmailPayload>()
        .ok()
        .and_then(|p| p.email)
        .map(|v| normalize_email(&v))
        .unwrap_or_default();

    let site = if request.path().starts_with("/api/manager") {
        AuthGuard::Manager.as_str()
    } else {
        AuthGuard::User.as_str()
    };
    let ip = request.ip().to_string();

    let per_ip = format!("auth|{site}|{email}|{ip}");
    Throttle::per_minute(5)
        .bucket("auth-ip")
        .by(per_ip)
        .handle(request, next)
        .await
}

#[middleware]
pub async fn throttle_auth_account(mut request: Request, next: Next) -> laravel::Result<Response> {
    request.load_input().await?;
    let email = request
        .parse::<ThrottleEmailPayload>()
        .ok()
        .and_then(|p| p.email)
        .map(|v| normalize_email(&v))
        .unwrap_or_default();

    let site = if request.path().starts_with("/api/manager") {
        AuthGuard::Manager.as_str()
    } else {
        AuthGuard::User.as_str()
    };
    let per_account = format!("auth-account|{site}|{email}");

    Throttle::per(10, 15.minutes())
        .bucket("auth-account")
        .by(per_account)
        .handle(request, next)
        .await
}

#[middleware]
pub async fn throttle_otp(mut request: Request, next: Next) -> laravel::Result<Response> {
    let subject = if let Ok(Some(user)) = request.user::<User>().await {
        format!("user:{}", user.id)
    } else if let Ok(Some(manager)) = request.user::<Manager>().await {
        format!("manager:{}", manager.id)
    } else {
        request.load_input().await?;
        let token = request
            .parse::<ThrottleEmailPayload>()
            .ok()
            .and_then(|p| p.challenge_token)
            .unwrap_or_default();
        hex::encode(Sha1::digest(token.as_bytes()))
    };

    let key = format!("otp|{subject}|{}", request.ip());
    Throttle::per_minute(5)
        .bucket("otp")
        .by(key)
        .handle(request, next)
        .await
}

#[middleware]
pub async fn throttle_mfa_account(mut request: Request, next: Next) -> laravel::Result<Response> {
    request.load_input().await?;
    let token = request
        .parse::<ThrottleEmailPayload>()
        .ok()
        .and_then(|p| p.challenge_token)
        .unwrap_or_default();

    let account = if token.is_empty() {
        format!("challenge:{}", hex::encode(Sha1::digest(token.as_bytes())))
    } else {
        let hash = MfaChallengeRecord::hash_token(&token);
        match MfaChallengeRecord::query()
            .filter(MfaChallengeRecord::token_hash.eq(&hash))
            .first()
            .await?
        {
            Some(c) => format!("{}:{}", c.authenticatable_type, c.authenticatable_id),
            None => format!("challenge:{}", hex::encode(Sha1::digest(token.as_bytes()))),
        }
    };

    Throttle::per(10, 15.minutes())
        .bucket("mfa-account")
        .by(format!("mfa-account|{account}"))
        .handle(request, next)
        .await
}

#[middleware]
pub async fn throttle_password_confirm(request: Request, next: Next) -> laravel::Result<Response> {
    let key = format!("password-confirm|{}", subject_key(&request).await?);
    Throttle::per(5, 15.minutes())
        .bucket("password-confirm")
        .by(key)
        .handle(request, next)
        .await
}

#[middleware]
pub async fn throttle_passkey_login(request: Request, next: Next) -> laravel::Result<Response> {
    let key = format!("passkey-login|{}", request.ip());
    Throttle::per_minute(20)
        .bucket("passkey-login")
        .by(key)
        .handle(request, next)
        .await
}

#[middleware]
pub async fn throttle_six_per_minute(request: Request, next: Next) -> laravel::Result<Response> {
    let key = subject_key(&request).await?;
    Throttle::per_minute(6)
        .bucket("six-per-min")
        .by(key)
        .handle(request, next)
        .await
}
