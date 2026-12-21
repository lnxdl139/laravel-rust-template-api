use std::sync::{Arc, Mutex};

use laravel::http::client;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::config::sms::SmsGatewaySettings;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmsMessageData {
    pub to: String,
    pub body: String,
    pub from: Option<String>,
}

impl SmsMessageData {
    pub fn new(to: impl Into<String>, body: impl Into<String>, from: Option<String>) -> Self {
        Self {
            to: to.into(),
            body: body.into(),
            from,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmsResultData {
    pub message_id: String,
    pub driver: String,
}

#[derive(Debug, Error)]
pub enum SmsGatewayException {
    #[error("SMS gateway driver [{driver}] is missing the [{key}] configuration.")]
    MissingConfiguration { driver: String, key: String },

    #[error("SMS gateway driver [{driver}] does not implement the SmsGateway contract.")]
    InvalidDriver { driver: String },

    #[error("SMS gateway connection failed: {0}")]
    ConnectionFailed(String),

    #[error("SMS gateway request failed with status [{0}].")]
    RequestFailed(u16),

    #[error("SMS gateway response does not contain a message id.")]
    InvalidResponse,
}

impl SmsGatewayException {
    pub fn missing_configuration(driver: &str, key: &str) -> Self {
        Self::MissingConfiguration {
            driver: driver.to_owned(),
            key: key.to_owned(),
        }
    }

    pub fn invalid_driver(driver: &str) -> Self {
        Self::InvalidDriver {
            driver: driver.to_owned(),
        }
    }
}

#[allow(async_fn_in_trait)]
pub trait SmsGateway: Send + Sync {
    async fn send(&self, message: &SmsMessageData) -> Result<SmsResultData, SmsGatewayException>;
}

pub struct HttpSmsGateway {
    pub base_url: String,
    pub token: String,
    pub endpoint: String,
    pub from: Option<String>,
    pub timeout_seconds: u64,
    pub attempts: u32,
    pub retry_sleep_ms: u64,
}

impl HttpSmsGateway {
    pub const DRIVER: &'static str = "http";
}

impl SmsGateway for HttpSmsGateway {
    #[allow(clippy::unused_async_trait_impl)]
    async fn send(&self, message: &SmsMessageData) -> Result<SmsResultData, SmsGatewayException> {
        let base = self.base_url.trim_end_matches('/');
        let path = self.endpoint.trim_start_matches('/');
        let url = format!("{base}/{path}");
        let from = message.from.as_deref().or(self.from.as_deref());

        let attempts = self.attempts.max(1);
        let mut last_err = None;
        let mut response = None;

        for attempt in 0..attempts {
            if attempt > 0 && self.retry_sleep_ms > 0 {
                tokio::time::sleep(std::time::Duration::from_millis(self.retry_sleep_ms)).await;
            }

            match client::post(&url)
                .token(&self.token)
                .accept("application/json")
                .timeout(std::time::Duration::from_secs(self.timeout_seconds.max(1)))
                .json(serde_json::json!({
                    "to": message.to,
                    "body": message.body,
                    "from": from,
                }))
                .await
            {
                Ok(resp) => {
                    if resp.failed() && attempt + 1 < attempts {
                        last_err = Some(SmsGatewayException::RequestFailed(resp.status().as_u16()));
                        continue;
                    }
                    response = Some(resp);
                    break;
                }
                Err(err) => {
                    last_err = Some(SmsGatewayException::ConnectionFailed(err.to_string()));
                }
            }
        }

        let Some(resp) = response else {
            return Err(last_err.unwrap_or_else(|| SmsGatewayException::ConnectionFailed("unknown".to_owned())));
        };

        if resp.failed() {
            return Err(SmsGatewayException::RequestFailed(resp.status().as_u16()));
        }

        let json: serde_json::Value = resp.json().map_err(|e| {
            let _ = e;
            SmsGatewayException::InvalidResponse
        })?;
        let message_id = json
            .get("id")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .ok_or(SmsGatewayException::InvalidResponse)?;

        Ok(SmsResultData {
            message_id: message_id.to_owned(),
            driver: Self::DRIVER.to_owned(),
        })
    }
}

pub struct LogSmsGateway {
    pub log_body: bool,
    pub default_from: Option<String>,
}

impl LogSmsGateway {
    pub const DRIVER: &'static str = "log";

    fn mask_phone(phone: &str) -> String {
        let chars: Vec<char> = phone.chars().collect();
        if chars.len() <= 4 {
            return "*".repeat(chars.len());
        }
        let visible_start = chars.len() - 4;
        let masked = "*".repeat(visible_start);
        let tail: String = chars.get(visible_start..).unwrap_or_default().iter().collect();
        format!("{masked}{tail}")
    }
}

impl SmsGateway for LogSmsGateway {
    #[allow(clippy::unused_async_trait_impl)]
    async fn send(&self, message: &SmsMessageData) -> Result<SmsResultData, SmsGatewayException> {
        let message_id = uuid::Uuid::new_v4().to_string();
        let masked_to = Self::mask_phone(&message.to);
        let from = message.from.as_deref().or(self.default_from.as_deref());
        let body_summary = if self.log_body {
            message.body.clone()
        } else {
            format!("[hidden, {} characters]", message.body.chars().count())
        };

        tracing::info!(
            message_id = %message_id,
            to = %masked_to,
            from = ?from,
            body = %body_summary,
            "SMS gateway (log driver) message."
        );

        Ok(SmsResultData {
            message_id,
            driver: Self::DRIVER.to_owned(),
        })
    }
}

#[derive(Clone, Default)]
pub struct FakeSmsGateway {
    sent: Arc<Mutex<Vec<SmsMessageData>>>,
}

impl FakeSmsGateway {
    pub const DRIVER: &'static str = "fake";

    pub fn new() -> Self {
        Self::default()
    }

    pub fn sent(&self) -> Vec<SmsMessageData> {
        let guard = match self.sent.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        guard.clone()
    }

    pub fn sent_to(&self, phone: &str) -> Vec<SmsMessageData> {
        self.sent().into_iter().filter(|m| m.to == phone).collect()
    }
}

impl SmsGateway for FakeSmsGateway {
    #[allow(clippy::unused_async_trait_impl)]
    async fn send(&self, message: &SmsMessageData) -> Result<SmsResultData, SmsGatewayException> {
        let mut guard = match self.sent.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        guard.push(message.clone());
        let count = guard.len();

        Ok(SmsResultData {
            message_id: format!("fake-{count}"),
            driver: Self::DRIVER.to_owned(),
        })
    }
}

pub enum ConfiguredGateway {
    Http(HttpSmsGateway),
    Log(LogSmsGateway),
    Fake(FakeSmsGateway),
}

impl ConfiguredGateway {
    pub async fn send(&self, message: &SmsMessageData) -> Result<SmsResultData, SmsGatewayException> {
        match self {
            Self::Http(g) => g.send(message).await,
            Self::Log(g) => g.send(message).await,
            Self::Fake(g) => g.send(message).await,
        }
    }
}

pub struct SmsGatewayManager;

impl SmsGatewayManager {
    pub fn gateway(
        settings: &SmsGatewaySettings,
        driver: Option<&str>,
    ) -> Result<ConfiguredGateway, SmsGatewayException> {
        let name = driver.filter(|d| !d.trim().is_empty()).unwrap_or_else(|| {
            if settings.driver.trim().is_empty() {
                LogSmsGateway::DRIVER
            } else {
                settings.driver.trim()
            }
        });

        match name {
            HttpSmsGateway::DRIVER => {
                let base_url = settings
                    .http_base_url
                    .as_deref()
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                    .ok_or_else(|| SmsGatewayException::missing_configuration("http", "base_url"))?
                    .to_owned();
                let token = settings
                    .http_token
                    .as_deref()
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                    .ok_or_else(|| SmsGatewayException::missing_configuration("http", "token"))?
                    .to_owned();
                let endpoint = settings.http_endpoint.trim();
                if endpoint.is_empty() {
                    return Err(SmsGatewayException::missing_configuration("http", "endpoint"));
                }

                Ok(ConfiguredGateway::Http(HttpSmsGateway {
                    base_url,
                    token,
                    endpoint: endpoint.to_owned(),
                    from: settings.from.clone(),
                    timeout_seconds: settings.http_timeout.as_secs(),
                    attempts: settings.http_attempts,
                    retry_sleep_ms: settings.http_retry_sleep_ms,
                }))
            }
            LogSmsGateway::DRIVER => {
                let log_body = settings
                    .log_body
                    .unwrap_or_else(|| laravel::config().app.env.is_local());
                Ok(ConfiguredGateway::Log(LogSmsGateway {
                    log_body,
                    default_from: settings.from.clone(),
                }))
            }
            FakeSmsGateway::DRIVER => Ok(ConfiguredGateway::Fake(FakeSmsGateway::new())),
            other => Err(SmsGatewayException::invalid_driver(other)),
        }
    }
}
