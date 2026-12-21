use laravel::db::{self, col, values};
use laravel::hash;
use laravel::mail;

use crate::enums::{AuthGuard, QueuePriority};
use crate::lang::Locale;
use crate::mail::ResetPasswordMail;
use crate::models::Account;
use crate::rules::normalize_email;

pub async fn run(guard: AuthGuard, email: &str, locale: Locale) -> laravel::Result<()> {
    let normalized = normalize_email(email);
    let Some(account) = Account::find_by_guard_and_email(guard, &normalized).await? else {
        return Ok(());
    };

    let table = guard.password_reset_table();
    let plain_token = laravel::str::random(64);
    let token_hash = hash::make(&plain_token).await?;
    let token_hash_str = token_hash.as_str().to_owned();
    let created_at = laravel::now().timestamp();

    db::table(table).filter(col("email").eq(&normalized)).delete().await?;
    db::table(table)
        .insert(values! {
            email: &normalized,
            token: &token_hash_str,
            created_at: created_at,
        })
        .await?;

    let (reset_url, expire_minutes) = ResetPasswordMail::build_url(guard, &plain_token, account.email());

    mail::to(&account)
        .queue(ResetPasswordMail {
            locale,
            reset_url,
            expire_minutes,
        })
        .on_queue(QueuePriority::Default.as_str())
        .await?;

    Ok(())
}
