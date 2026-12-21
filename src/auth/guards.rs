use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::http::{Middleware, Next, Request, Response};
use laravel::model::update;
use subtle::ConstantTimeEq;

use crate::enums::{AuthGuard, ManagerRole, TokenAbility};
use crate::exceptions::{ApiException, AuthException};
use crate::models::{Manager, PersonalAccessToken, User};

pub fn parse_bearer_token(raw: &str) -> Option<(u64, &str)> {
    let (id_part, secret) = raw.split_once('|')?;
    let id = id_part.parse::<u64>().ok()?;
    if secret.is_empty() {
        return None;
    }
    Some((id, secret))
}

pub async fn resolve_token_from_request(
    request: &Request,
    guard: AuthGuard,
    required_ability: TokenAbility,
) -> laravel::Result<Option<PersonalAccessToken>> {
    let Some(raw) = request.bearer_token() else {
        return Ok(None);
    };
    let Some((token_id, secret)) = parse_bearer_token(raw) else {
        return Ok(None);
    };

    let Some(token) = PersonalAccessToken::query()
        .filter(PersonalAccessToken::id.eq(token_id) & PersonalAccessToken::tokenable_type.eq(guard.morph_type()))
        .first()
        .await?
    else {
        return Ok(None);
    };

    let expected_hash = PersonalAccessToken::hash_token(secret);
    if !bool::from(token.token.as_bytes().ct_eq(expected_hash.as_bytes())) {
        return Ok(None);
    }

    if token.is_expired() {
        return Ok(None);
    }

    if !token.has_ability(required_ability) {
        return Ok(None);
    }

    Ok(Some(token))
}

async fn authenticate_user(
    request: &Request,
    required_ability: TokenAbility,
    touch_last_used: bool,
) -> laravel::Result<Option<User>> {
    let Some(mut token) = resolve_token_from_request(request, AuthGuard::User, required_ability).await? else {
        return Ok(None);
    };

    let Some(user) = User::query()
        .filter(User::id.eq(token.tokenable_id) & User::deleted_at.is_null())
        .first()
        .await?
    else {
        return Ok(None);
    };

    if !user.is_active() {
        return Err(laravel::Error::new(403, AuthException::account_disabled()));
    }

    if touch_last_used {
        let now = laravel::now().timestamp();
        let _ = update!(token {
            last_used_at: Some(now)
        })
        .await;
    }

    Ok(Some(user))
}

async fn authenticate_manager(
    request: &Request,
    required_ability: TokenAbility,
    touch_last_used: bool,
) -> laravel::Result<Option<Manager>> {
    let Some(mut token) = resolve_token_from_request(request, AuthGuard::Manager, required_ability).await? else {
        return Ok(None);
    };

    let Some(manager) = Manager::query()
        .filter(Manager::id.eq(token.tokenable_id) & Manager::deleted_at.is_null())
        .first()
        .await?
    else {
        return Ok(None);
    };

    if !manager.is_active() {
        return Err(laravel::Error::new(403, AuthException::account_disabled()));
    }

    if touch_last_used {
        let now = laravel::now().timestamp();
        let _ = update!(token {
            last_used_at: Some(now)
        })
        .await;
    }

    Ok(Some(manager))
}

#[singleton]
pub struct UserApiGuard;

impl RequestGuard for UserApiGuard {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<Self::User>> {
        authenticate_user(request, TokenAbility::AccessApi, true).await
    }
}

#[singleton]
pub struct UserRefreshGuard;

impl RequestGuard for UserRefreshGuard {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<Self::User>> {
        authenticate_user(request, TokenAbility::RefreshToken, false).await
    }
}

#[singleton]
pub struct ManagerApiGuard;

impl RequestGuard for ManagerApiGuard {
    type User = Manager;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<Self::User>> {
        authenticate_manager(request, TokenAbility::AccessApi, true).await
    }
}

#[singleton]
pub struct ManagerRefreshGuard;

impl RequestGuard for ManagerRefreshGuard {
    type User = Manager;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<Self::User>> {
        authenticate_manager(request, TokenAbility::RefreshToken, false).await
    }
}

/// Ensures the authenticated manager holds at least one of the listed roles.
#[derive(Debug, Clone, Copy)]
pub struct RequireManagerRole(pub &'static [ManagerRole]);

impl RequireManagerRole {
    pub const fn any_manager() -> Self {
        Self(&[ManagerRole::SuperManager, ManagerRole::Manager])
    }

    pub const fn super_manager_only() -> Self {
        Self(&[ManagerRole::SuperManager])
    }
}

impl Middleware for RequireManagerRole {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(manager) = request.user::<Manager>().await? else {
            return Err(laravel::Error::new(
                401,
                ApiException::localized("auth.unauthenticated", 401),
            ));
        };

        if !manager.has_any_role(self.0).await? {
            return Err(laravel::Error::new(403, ApiException::localized("auth.forbidden", 403)));
        }

        Ok(next.run(request).await)
    }
}
