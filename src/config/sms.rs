use laravel::config::Section;
use laravel::time::ExactDuration;

#[derive(Debug, Clone, Section)]
pub struct SmsGatewaySettings {
    #[env("SMS_GATEWAY_DRIVER", default = "log")]
    pub driver: String,

    #[env("SMS_GATEWAY_LOG_BODY")]
    pub log_body: Option<bool>,

    #[env("SMS_GATEWAY_FROM")]
    pub from: Option<String>,

    #[env("SMS_GATEWAY_HTTP_BASE_URL")]
    pub http_base_url: Option<String>,

    #[env("SMS_GATEWAY_HTTP_TOKEN")]
    pub http_token: Option<String>,

    #[env("SMS_GATEWAY_HTTP_ENDPOINT", default = "/messages")]
    pub http_endpoint: String,

    #[env("SMS_GATEWAY_HTTP_TIMEOUT", seconds, default = 10)]
    pub http_timeout: ExactDuration,

    #[env("SMS_GATEWAY_HTTP_ATTEMPTS", default = 1)]
    pub http_attempts: u32,

    #[env("SMS_GATEWAY_HTTP_RETRY_SLEEP_MS", default = 0)]
    pub http_retry_sleep_ms: u64,
}
