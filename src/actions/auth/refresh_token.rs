use crate::actions::auth::issue_session_tokens;
use crate::data::TokenPairData;
use crate::enums::AuthGuard;
use crate::exceptions::{ApiException, AuthException};
use crate::models::{Account, PersonalAccessToken};

pub async fn run(
    guard: AuthGuard,
    refresh_token: &PersonalAccessToken,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> Result<TokenPairData, ApiException> {
    if !refresh_token.is_refresh_token() {
        return Err(AuthException::invalid_refresh_token());
    }

    let deleted = PersonalAccessToken::query()
        .filter(PersonalAccessToken::id.eq(refresh_token.id))
        .delete()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    if deleted == 0 {
        return Err(AuthException::invalid_refresh_token());
    }

    let Some(account) = Account::find_by_guard_and_id(guard, refresh_token.tokenable_id)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?
    else {
        return Err(AuthException::invalid_refresh_token());
    };

    if !account.is_active() {
        return Err(AuthException::account_disabled());
    }

    issue_session_tokens::run(&account, &refresh_token.name, ip_address, user_agent)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))
}
