use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct SystemAlertSettings {
    #[env("SYSTEM_ALERT_CHANNELS", separator = ",")]
    pub channels: Vec<String>,

    #[env("SYSTEM_ALERT_SLACK_CHANNEL")]
    pub slack_channel: Option<String>,

    #[env("SLACK_BOT_USER_DEFAULT_CHANNEL")]
    pub default_slack_channel: Option<String>,

    #[env("SLACK_BOT_USER_OAUTH_TOKEN")]
    pub slack_bot_token: Option<String>,

    #[env("SYSTEM_ALERT_MAIL")]
    pub mail: Option<String>,
}

impl SystemAlertSettings {
    pub fn resolved_slack_channel(&self) -> Option<&str> {
        self.slack_channel
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| self.default_slack_channel.as_deref().filter(|s| !s.trim().is_empty()))
    }

    pub fn resolved_mail(&self) -> Option<&str> {
        self.mail.as_deref().filter(|s| !s.trim().is_empty())
    }
}
