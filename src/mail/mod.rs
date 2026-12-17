use laravel::mail::{Mailable, Message};

use crate::enums::{AuthGuard, MfaAlertType, MfaMethod};
use crate::lang::{self, Locale};
use crate::support::http::{SignedLink, sha1_hex};

fn html_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn render_button_email(
    title: &str,
    intro: &str,
    action_label: &str,
    url: &str,
    expire: &str,
    outro: &str,
) -> (String, String) {
    let escaped_title = html_escape(title);
    let escaped_intro = html_escape(intro);
    let escaped_action = html_escape(action_label);
    let escaped_url = html_escape(url);
    let escaped_expire = html_escape(expire);
    let escaped_outro = html_escape(outro);

    let html = format!(
        "<html><body><h1>{escaped_title}</h1><p>{escaped_intro}</p><p><a href=\"{escaped_url}\">{escaped_action}</a></p><p>{escaped_expire}</p><p>{escaped_outro}</p><p>{escaped_url}</p></body></html>"
    );
    let text = format!("{intro}\n\n{action_label}: {url}\n\n{expire}\n\n{outro}");

    (html, text)
}

pub struct VerifyEmailMail {
    pub locale: Locale,
    pub verification_url: String,
    pub expire_minutes: u64,
}

impl VerifyEmailMail {
    pub fn build_url(user_id: u64, email: &str) -> laravel::Result<(String, u64)> {
        let cfg = laravel::config();
        let auth_cfg = cfg.section::<crate::config::auth::AuthSettings>();
        let app_cfg = cfg.section::<crate::config::auth::AppSettings>();
        let app_key = cfg.app.key.as_deref().unwrap_or("");
        let minutes = auth_cfg.verification_expire_minutes();
        let url = SignedLink::build_frontend_url(
            app_key,
            &app_cfg.frontend_url,
            "/verify-email",
            "/api/auth/email/verify",
            user_id,
            &sha1_hex(email),
            minutes,
            std::time::SystemTime::try_from(laravel::now().timestamp()).unwrap_or(std::time::SystemTime::UNIX_EPOCH),
        )?;
        Ok((url, minutes))
    }
}

impl Mailable for VerifyEmailMail {
    fn build(&self) -> laravel::Result<Message> {
        let subject = lang::text(self.locale, "auth_notifications.verify_email.subject", &[]);
        let intro = lang::text(self.locale, "auth_notifications.verify_email.intro", &[]);
        let action = lang::text(self.locale, "auth_notifications.verify_email.action", &[]);
        let expire = lang::text(
            self.locale,
            "auth_notifications.verify_email.expire",
            &[("minutes", self.expire_minutes.to_string())],
        );
        let outro = lang::text(self.locale, "auth_notifications.verify_email.outro", &[]);

        let (html, text) = render_button_email(&subject, &intro, &action, &self.verification_url, &expire, &outro);

        Ok(Message::new().subject(subject).html(html).text(text))
    }
}

pub struct VerifyNewEmailMail {
    pub locale: Locale,
    pub confirmation_url: String,
    pub expire_minutes: u64,
}

impl VerifyNewEmailMail {
    pub fn build_url(user_id: u64, pending_email: &str) -> laravel::Result<(String, u64)> {
        let cfg = laravel::config();
        let auth_cfg = cfg.section::<crate::config::auth::AuthSettings>();
        let app_cfg = cfg.section::<crate::config::auth::AppSettings>();
        let app_key = cfg.app.key.as_deref().unwrap_or("");
        let minutes = auth_cfg.verification_expire_minutes();
        let url = SignedLink::build_frontend_url(
            app_key,
            &app_cfg.frontend_url,
            "/confirm-email",
            "/api/account/email/confirm",
            user_id,
            &sha1_hex(pending_email),
            minutes,
            std::time::SystemTime::try_from(laravel::now().timestamp()).unwrap_or(std::time::SystemTime::UNIX_EPOCH),
        )?;
        Ok((url, minutes))
    }
}

impl Mailable for VerifyNewEmailMail {
    fn build(&self) -> laravel::Result<Message> {
        let subject = lang::text(self.locale, "auth_notifications.verify_new_email.subject", &[]);
        let intro = lang::text(self.locale, "auth_notifications.verify_new_email.intro", &[]);
        let action = lang::text(self.locale, "auth_notifications.verify_new_email.action", &[]);
        let expire = lang::text(
            self.locale,
            "auth_notifications.verify_new_email.expire",
            &[("minutes", self.expire_minutes.to_string())],
        );
        let outro = lang::text(self.locale, "auth_notifications.verify_new_email.outro", &[]);

        let (html, text) = render_button_email(&subject, &intro, &action, &self.confirmation_url, &expire, &outro);

        Ok(Message::new().subject(subject).html(html).text(text))
    }
}

pub struct EmailChangeRequestedMail {
    pub locale: Locale,
}

impl Mailable for EmailChangeRequestedMail {
    fn build(&self) -> laravel::Result<Message> {
        let subject = lang::text(self.locale, "auth_notifications.email_change_requested.subject", &[]);
        let intro = lang::text(self.locale, "auth_notifications.email_change_requested.intro", &[]);
        let not_you = lang::text(self.locale, "auth_notifications.email_change_requested.not_you", &[]);
        let text = format!("{intro}\n\n{not_you}");
        let html = format!(
            "<html><body><h1>{}</h1><p>{}</p><p>{}</p></body></html>",
            html_escape(&subject),
            html_escape(&intro),
            html_escape(&not_you)
        );

        Ok(Message::new().subject(subject).html(html).text(text))
    }
}

pub struct ResetPasswordMail {
    pub locale: Locale,
    pub reset_url: String,
    pub expire_minutes: u64,
}

impl ResetPasswordMail {
    pub fn build_url(guard: AuthGuard, token: &str, email: &str) -> (String, u64) {
        let cfg = laravel::config();
        let auth_cfg = cfg.section::<crate::config::auth::AuthSettings>();
        let app_cfg = cfg.section::<crate::config::auth::AppSettings>();
        let minutes = auth_cfg.password_reset_expire_minutes(guard);
        let query = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("token", token)
            .append_pair("email", email)
            .finish();
        let base = app_cfg.frontend_url.trim_end_matches('/');
        let prefix = guard.frontend_prefix();
        (format!("{base}{prefix}/reset-password?{query}"), minutes)
    }
}

impl Mailable for ResetPasswordMail {
    fn build(&self) -> laravel::Result<Message> {
        let subject = lang::text(self.locale, "auth_notifications.reset_password.subject", &[]);
        let intro = lang::text(self.locale, "auth_notifications.reset_password.intro", &[]);
        let action = lang::text(self.locale, "auth_notifications.reset_password.action", &[]);
        let expire = lang::text(
            self.locale,
            "auth_notifications.reset_password.expire",
            &[("minutes", self.expire_minutes.to_string())],
        );
        let outro = lang::text(self.locale, "auth_notifications.reset_password.outro", &[]);

        let (html, text) = render_button_email(&subject, &intro, &action, &self.reset_url, &expire, &outro);

        Ok(Message::new().subject(subject).html(html).text(text))
    }
}

pub struct EmailOtpMail {
    pub locale: Locale,
    pub code: String,
    pub ttl_minutes: u64,
}

impl Mailable for EmailOtpMail {
    fn build(&self) -> laravel::Result<Message> {
        let subject = lang::text(self.locale, "mfa.email_otp.subject", &[]);
        let intro = lang::text(self.locale, "mfa.email_otp.intro", &[]);
        let expires = lang::text(
            self.locale,
            "mfa.email_otp.expires",
            &[("minutes", self.ttl_minutes.to_string())],
        );
        let ignore = lang::text(self.locale, "mfa.email_otp.ignore", &[]);

        let text = format!("{intro}\n\n{}\n\n{expires}\n\n{ignore}", self.code);
        let html = format!(
            "<html><body><h1>{}</h1><p>{}</p><p><strong>{}</strong></p><p>{}</p><p>{}</p></body></html>",
            html_escape(&subject),
            html_escape(&intro),
            html_escape(&self.code),
            html_escape(&expires),
            html_escape(&ignore),
        );

        Ok(Message::new().subject(subject).html(html).text(text))
    }
}

pub struct MfaAlertMail {
    pub locale: Locale,
    pub alert_type: MfaAlertType,
    pub method: Option<MfaMethod>,
}

impl Mailable for MfaAlertMail {
    fn build(&self) -> laravel::Result<Message> {
        let method_label = match self.method {
            Some(method) => lang::text(self.locale, &format!("mfa.methods.{}", method.as_str()), &[]),
            None => String::new(),
        };
        let replace = [("method", method_label)];
        let subject_key = format!("mfa.alerts.{}.subject", self.alert_type.as_str());
        let body_key = format!("mfa.alerts.{}.body", self.alert_type.as_str());

        let subject = lang::text(self.locale, &subject_key, &replace);
        let body = lang::text(self.locale, &body_key, &replace);
        let not_you = lang::text(self.locale, "mfa.alerts.not_you", &[]);

        let text = format!("{body}\n\n{not_you}");
        let html = format!(
            "<html><body><h1>{}</h1><p>{}</p><p>{}</p></body></html>",
            html_escape(&subject),
            html_escape(&body),
            html_escape(&not_you),
        );

        Ok(Message::new().subject(subject).html(html).text(text))
    }
}
