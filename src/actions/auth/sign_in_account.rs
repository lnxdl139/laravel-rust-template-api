use crate::actions::auth::issue_session_tokens;
use crate::data::TokenPairData;
use crate::models::Account;

pub async fn run(
    account: &mut Account,
    device_name: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> laravel::Result<TokenPairData> {
    account.touch_last_login().await?;
    issue_session_tokens::run(account, device_name, ip_address, user_agent).await
}
