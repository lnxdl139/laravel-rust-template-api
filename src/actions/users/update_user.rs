use laravel::mail;
use laravel::model::update;
use laravel::time::Timestamp;

use crate::enums::{AuthGuard, QueuePriority, UserStatus};
use crate::events::{UserLoggedOutEverywhereEvent, UserPasswordChangedEvent};
use crate::lang::Locale;
use crate::mail::VerifyEmailMail;
use crate::models::{Account, User};
use crate::rules::normalize_email;

#[derive(Debug, Default)]
pub struct UpdateUserInput {
    pub name: Option<String>,
    pub email: Option<String>,
    pub password: Option<String>,
    pub status: Option<UserStatus>,
}

pub async fn run(user: &mut User, input: UpdateUserInput, locale: Locale) -> laravel::Result<()> {
    let new_name = input.name.unwrap_or_else(|| user.name.clone());
    let next_email = input
        .email
        .map(|e| normalize_email(&e))
        .unwrap_or_else(|| user.email.clone());
    let email_changed = next_email != user.email;
    let new_status = input.status.unwrap_or(user.status);
    let suspended = new_status != user.status && new_status == UserStatus::Suspended;
    let password_changed = input.password.is_some();

    let next_verified_at = if email_changed {
        None::<Timestamp>
    } else {
        user.email_verified_at
    };

    if let Some(new_password) = input.password.as_deref() {
        update!(user {
            name: new_name,
            email: next_email,
            email_verified_at: next_verified_at,
            password: new_password,
            status: new_status,
        })
        .await?;
    } else {
        update!(user {
            name: new_name,
            email: next_email,
            email_verified_at: next_verified_at,
            status: new_status,
        })
        .await?;
    }

    if email_changed {
        let (verification_url, expire_minutes) = VerifyEmailMail::build_url(user.id, &user.email)?;
        mail::to(&*user)
            .queue(VerifyEmailMail {
                locale,
                verification_url,
                expire_minutes,
            })
            .on_queue(QueuePriority::Default.as_str())
            .await?;
    }

    if password_changed || suspended {
        Account::User(user.clone()).revoke_all_tokens().await?;
    }

    if password_changed {
        UserPasswordChangedEvent {
            guard: AuthGuard::User,
            account_id: user.id,
        }
        .dispatch()
        .await?;
    }

    if suspended {
        UserLoggedOutEverywhereEvent {
            guard: AuthGuard::User,
            account_id: user.id,
        }
        .dispatch()
        .await?;
    }

    Ok(())
}
