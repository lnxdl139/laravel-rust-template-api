use laravel::config::Section;
use laravel::time::ExactDuration;

#[derive(Debug, Clone, Section)]
pub struct MfaSettings {
    #[env("MFA_CHALLENGE_TTL", minutes, default = 10)]
    pub challenge_ttl: ExactDuration,

    #[env("MFA_MAX_ATTEMPTS", default = 5)]
    pub max_attempts: i16,

    #[env("MFA_EMAIL_OTP_TTL", minutes, default = 10)]
    pub email_otp_ttl: ExactDuration,

    #[env("MFA_TRUSTED_DEVICE_DAYS", default = 30)]
    pub trusted_device_days: i64,

    #[env("MFA_PASSKEY_OPTIONS_TTL", seconds, default = 300)]
    pub passkey_options_ttl: ExactDuration,
}

impl MfaSettings {
    pub const EMAIL_OTP_DIGITS: usize = 6;
    pub const PASSKEY_TIMEOUT_MS: u64 = 60_000;

    pub fn challenge_ttl_minutes(&self) -> i64 {
        (self.challenge_ttl.as_secs() / 60).max(1) as i64
    }

    pub fn email_otp_ttl_minutes(&self) -> i64 {
        (self.email_otp_ttl.as_secs() / 60).max(1) as i64
    }

    pub fn passkey_options_ttl_seconds(&self) -> i64 {
        self.passkey_options_ttl.as_secs().max(1) as i64
    }
}
