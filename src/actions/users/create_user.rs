use laravel::mail;
use laravel::model::create;
use laravel::time::Timestamp;

use crate::enums::{QueuePriority, UserStatus};
use crate::lang::Locale;
use crate::mail::VerifyEmailMail;
use crate::models::User;
use crate::rules::normalize_email;

pub async fn run(name: &str, email: &str, password: &str, status: UserStatus, locale: Locale) -> laravel::Result<User> {
    let normalized = normalize_email(email);
    let user = create!(User {
        name: name.to_owned(),
        email: normalized.clone(),
        email_verified_at: None::<Timestamp>,
        password: password,
        status: status,
    })
    .await?;

    let (verification_url, expire_minutes) = VerifyEmailMail::build_url(user.id, &normalized)?;
    mail::to(&user)
        .queue(VerifyEmailMail {
            locale,
            verification_url,
            expire_minutes,
        })
        .on_queue(QueuePriority::Default.as_str())
        .await?;

    Ok(user)
}
