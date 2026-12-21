use laravel::mail;
use laravel::model::update;

use crate::enums::QueuePriority;
use crate::lang::Locale;
use crate::mail::{EmailChangeRequestedMail, VerifyNewEmailMail};
use crate::models::User;
use crate::rules::normalize_email;

pub async fn run(
    user: &mut User,
    name: Option<&str>,
    requested_email: Option<&str>,
    locale: Locale,
) -> laravel::Result<()> {
    let new_name = name.map(str::to_owned).unwrap_or_else(|| user.name.clone());
    let requested = requested_email.map(normalize_email);
    let email_change_requested = requested.as_deref().is_some_and(|e| !e.is_empty() && e != user.email);

    if let Some(pending) = requested.as_ref().filter(|_| email_change_requested) {
        let now = laravel::now().timestamp();
        update!(user {
            name: new_name,
            pending_email: Some(pending.clone()),
            pending_email_requested_at: Some(now),
        })
        .await?;
    } else {
        update!(user { name: new_name }).await?;
    }

    if let Some(pending) = requested.filter(|_| email_change_requested) {
        let (confirmation_url, expire_minutes) = VerifyNewEmailMail::build_url(user.id, &pending)?;

        mail::to(pending.as_str())
            .queue(VerifyNewEmailMail {
                locale,
                confirmation_url,
                expire_minutes,
            })
            .on_queue(QueuePriority::Default.as_str())
            .await?;

        mail::to(&*user)
            .queue(EmailChangeRequestedMail { locale })
            .on_queue(QueuePriority::Default.as_str())
            .await?;
    }

    Ok(())
}
