use crate::models::Account;

pub async fn run(account: &mut Account) -> laravel::Result<()> {
    account.disable_totp().await?;
    account.set_email_otp_enabled(false).await?;
    account.delete_passkeys().await?;
    account.revoke_trusted_devices().await?;
    account.invalidate_mfa_challenges().await?;
    Ok(())
}
