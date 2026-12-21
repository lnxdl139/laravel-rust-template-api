use crate::actions::auth::issue_token_pair;
use crate::data::TokenPairData;
use crate::models::Account;
use crate::support::http::truncate_user_agent;

pub async fn run(
    account: &Account,
    device_name: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> laravel::Result<TokenPairData> {
    let truncated_ua = truncate_user_agent(user_agent);
    issue_token_pair::run(account, device_name, ip_address, truncated_ua.as_deref()).await
}
