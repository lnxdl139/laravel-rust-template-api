use std::time::Duration;

use laravel::cache;
use laravel::config::app::Environment;
use laravel::errors::Errors;
use laravel::mail::{self, Mailable, Message};
use sha1::{Digest, Sha1};

use crate::config::services::SystemAlertSettings;

#[derive(Debug, Clone)]
pub struct SystemErrorAlertMail {
    pub app_name: String,
    pub environment: String,
    pub error_type: String,
    pub message: String,
    pub location: String,
    pub request_id: String,
}

impl Mailable for SystemErrorAlertMail {
    fn build(&self) -> laravel::Result<Message> {
        let subject = format!("[{}][{}] {}", self.app_name, self.environment, self.error_type);
        let text = format!(
            "Exception: {}\nEnvironment: {}\nLocation: {}\nRequest ID: {}\n\nMessage:\n{}",
            self.error_type, self.environment, self.location, self.request_id, self.message
        );
        Ok(Message::new().subject(subject).text(text))
    }
}

pub fn register_reporter(errors: &mut Errors) {
    errors.report_all(|error| {
        let config = laravel::config();
        if matches!(config.app.env, Environment::Local | Environment::Testing) {
            return;
        }

        let settings = config.section::<SystemAlertSettings>();
        let channels = &settings.channels;
        let slack_token = settings.slack_bot_token.as_deref().filter(|s| !s.trim().is_empty());
        let slack_channel = settings.resolved_slack_channel();
        let mail_to = settings.resolved_mail();

        let wants_slack = channels.iter().any(|c| c.eq_ignore_ascii_case("slack"))
            && slack_token.is_some()
            && slack_channel.is_some();
        let wants_mail = mail_to.is_some() && (channels.iter().any(|c| c.eq_ignore_ascii_case("mail")) || !wants_slack);

        if !wants_slack && !wants_mail {
            return;
        }

        let location = error
            .location()
            .map(|loc| format!("{}:{}", loc.file(), loc.line()))
            .unwrap_or_else(|| "unknown".to_owned());
        let error_type = error.type_name().to_owned();
        let message = safe_message(error);
        let app_name = config.app.name.clone();
        let environment = format!("{:?}", config.app.env).to_ascii_lowercase();

        let fingerprint_input = format!("{error_type}|{location}");
        let fingerprint = hex::encode(Sha1::digest(fingerprint_input.as_bytes()));
        let throttle_key = format!("system-error:{fingerprint}");

        let slack_token = slack_token.map(str::to_owned);
        let slack_channel = slack_channel.map(str::to_owned);
        let mail_to = mail_to.map(str::to_owned);

        laravel::task::spawn(async move {
            let acquired = cache::add(&throttle_key, true, Duration::from_secs(600))
                .await
                .unwrap_or(false);

            if !acquired {
                return;
            }

            let mut any_failed = false;

            if wants_slack
                && let (Some(token), Some(channel)) = (slack_token, slack_channel)
                && send_slack_alert(
                    &token,
                    &channel,
                    &app_name,
                    &environment,
                    &error_type,
                    &message,
                    &location,
                )
                .await
                .is_err()
            {
                any_failed = true;
            }

            if wants_mail
                && let Some(recipient) = mail_to
                && mail::to(recipient.as_str())
                    .queue(SystemErrorAlertMail {
                        app_name,
                        environment,
                        error_type,
                        message,
                        location,
                        request_id: "n/a".to_owned(),
                    })
                    .await
                    .is_err()
            {
                any_failed = true;
            }

            if any_failed {
                let _ = cache::forget(&throttle_key).await;
            }
        });
    });
}

fn safe_message(error: &laravel::Error) -> String {
    if error.is::<laravel::db::DatabaseError>() {
        return "Database error occurred (details redacted).".to_owned();
    }

    error.to_string()
}

async fn send_slack_alert(
    token: &str,
    channel: &str,
    app_name: &str,
    environment: &str,
    error_type: &str,
    message: &str,
    location: &str,
) -> laravel::Result<()> {
    let title = format!("[{app_name}][{environment}] {error_type}");
    let payload = serde_json::json!({
        "channel": channel,
        "text": title,
        "blocks": [
            {
                "type": "header",
                "text": { "type": "plain_text", "text": "Unexpected exception" }
            },
            {
                "type": "section",
                "fields": [
                    { "type": "mrkdwn", "text": format!("*Exception*\n{error_type}") },
                    { "type": "mrkdwn", "text": format!("*Environment*\n{environment}") },
                    { "type": "mrkdwn", "text": format!("*Location*\n{location}") }
                ]
            },
            {
                "type": "section",
                "text": { "type": "mrkdwn", "text": format!("*Message*\n{message}") }
            }
        ]
    });

    laravel::http::client::post("https://slack.com/api/chat.postMessage")
        .token(token)
        .json(payload)
        .ensure_successful()
        .await?;

    Ok(())
}
