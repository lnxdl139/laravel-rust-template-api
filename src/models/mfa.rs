use hmac::{Hmac, KeyInit, Mac};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::{Timestamp, ToSpan};
use sha2::{Digest, Sha256};

use crate::enums::AuthGuard;

type HmacSha256 = Hmac<Sha256>;

#[model(table = "mfa_challenges")]
pub struct MfaChallengeRecord {
    pub id: u64,
    pub authenticatable_type: String,
    pub authenticatable_id: u64,
    #[serde(skip)]
    pub token_hash: String,
    #[serde(skip)]
    pub passkey_options: Option<String>,
    #[default]
    pub attempts: i16,
    pub expires_at: Timestamp,
    pub consumed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl MfaChallengeRecord {
    pub fn hash_token(plain_token: &str) -> String {
        hex::encode(Sha256::digest(plain_token.as_bytes()))
    }

    pub fn is_usable(&self) -> bool {
        self.consumed_at.is_none() && self.expires_at > laravel::now().timestamp()
    }

    pub fn has_reached_max_attempts(&self, max_attempts: i16) -> bool {
        self.attempts >= max_attempts
    }
}

#[factory(MfaChallengeRecord)]
pub struct MfaChallengeRecordFactory;

impl MfaChallengeRecordFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<MfaChallengeRecord> {
        let token = laravel::str::random(64);
        create!(MfaChallengeRecord {
            authenticatable_type: AuthGuard::User.morph_type().to_owned(),
            authenticatable_id: 1_u64,
            token_hash: MfaChallengeRecord::hash_token(&token),
            expires_at: (laravel::now() + 10.minutes()).timestamp(),
        })
    }
}

#[model(table = "email_otps")]
pub struct EmailOtp {
    pub id: u64,
    pub authenticatable_type: String,
    pub authenticatable_id: u64,
    pub mfa_challenge_id: u64,
    #[serde(skip)]
    pub code_hash: String,
    pub expires_at: Timestamp,
    pub used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub mfa_challenge: BelongsTo<MfaChallengeRecord>,
}

impl EmailOtp {
    pub fn hash_code(code: &str) -> String {
        let cfg = laravel::config();
        let key = cfg.app.key.as_deref().unwrap_or("laravel-rust-fallback-key");
        let mut mac = HmacSha256::new_from_slice(key.as_bytes()).expect("HMAC accepts any key length");
        mac.update(code.as_bytes());
        hex::encode(mac.finalize().into_bytes())
    }
}

#[factory(EmailOtp)]
pub struct EmailOtpFactory;

impl EmailOtpFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<EmailOtp> {
        create!(EmailOtp {
            authenticatable_type: AuthGuard::User.morph_type().to_owned(),
            authenticatable_id: 1_u64,
            mfa_challenge: MfaChallengeRecord::factory(),
            code_hash: EmailOtp::hash_code("123456"),
            expires_at: (laravel::now() + 10.minutes()).timestamp(),
        })
    }
}

#[model(table = "trusted_devices")]
pub struct TrustedDevice {
    pub id: u64,
    pub authenticatable_type: String,
    pub authenticatable_id: u64,
    #[serde(skip)]
    pub token_hash: String,
    pub name: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl TrustedDevice {
    pub fn hash_token(plain_token: &str) -> String {
        hex::encode(Sha256::digest(plain_token.as_bytes()))
    }

    pub fn is_active(&self) -> bool {
        self.expires_at > laravel::now().timestamp()
    }
}

#[factory(TrustedDevice)]
pub struct TrustedDeviceFactory;

impl TrustedDeviceFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TrustedDevice> {
        let token = laravel::str::random(64);
        create!(TrustedDevice {
            authenticatable_type: AuthGuard::User.morph_type().to_owned(),
            authenticatable_id: 1_u64,
            token_hash: TrustedDevice::hash_token(&token),
            name: fake.word(),
            expires_at: (laravel::now() + 30.days()).timestamp(),
        })
    }
}
