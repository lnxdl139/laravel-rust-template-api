use laravel::auth::MustVerifyEmail;
use laravel::crypt::Encrypted;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::update;
use laravel::time::Timestamp;

use crate::enums::{AuthGuard, MfaMethod};
use crate::models::{Manager, MfaChallengeRecord, PersonalAccessToken, TrustedDevice, User};

/// Unified account abstraction across the `user` and `manager` guards for shared Auth and MFA actions.
#[derive(Debug, Clone)]
pub enum Account {
    User(User),
    Manager(Manager),
}

impl From<User> for Account {
    fn from(user: User) -> Self {
        Self::User(user)
    }
}

impl From<Manager> for Account {
    fn from(manager: Manager) -> Self {
        Self::Manager(manager)
    }
}

impl From<&Account> for Address {
    fn from(account: &Account) -> Self {
        match account {
            Account::User(u) => Address::from(u),
            Account::Manager(m) => Address::from(m),
        }
    }
}

impl Account {
    pub fn id(&self) -> u64 {
        match self {
            Self::User(u) => u.id,
            Self::Manager(m) => m.id,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::User(u) => &u.name,
            Self::Manager(m) => &m.name,
        }
    }

    pub fn email(&self) -> &str {
        match self {
            Self::User(u) => &u.email,
            Self::Manager(m) => &m.email,
        }
    }

    pub fn guard(&self) -> AuthGuard {
        match self {
            Self::User(_) => AuthGuard::User,
            Self::Manager(_) => AuthGuard::Manager,
        }
    }

    pub fn morph_type(&self) -> &'static str {
        self.guard().morph_type()
    }

    pub fn is_active(&self) -> bool {
        match self {
            Self::User(u) => u.is_active(),
            Self::Manager(m) => m.is_active(),
        }
    }

    pub fn password_hash(&self) -> &PasswordHash {
        match self {
            Self::User(u) => &u.password,
            Self::Manager(m) => &m.password,
        }
    }

    pub fn has_verified_email(&self) -> bool {
        match self {
            Self::User(u) => u.has_verified_email(),
            Self::Manager(m) => m.has_verified_email(),
        }
    }

    pub fn two_factor_secret(&self) -> Option<&Encrypted<String>> {
        match self {
            Self::User(u) => u.two_factor_secret.as_ref(),
            Self::Manager(m) => m.two_factor_secret.as_ref(),
        }
    }

    pub fn has_confirmed_totp(&self) -> bool {
        match self {
            Self::User(u) => u.has_confirmed_totp(),
            Self::Manager(m) => m.has_confirmed_totp(),
        }
    }

    pub fn has_pending_totp(&self) -> bool {
        match self {
            Self::User(u) => u.has_pending_totp(),
            Self::Manager(m) => m.has_pending_totp(),
        }
    }

    pub fn has_email_otp_enabled(&self) -> bool {
        match self {
            Self::User(u) => u.has_email_otp_enabled(),
            Self::Manager(m) => m.has_email_otp_enabled(),
        }
    }

    pub async fn has_passkeys_enabled(&self) -> laravel::Result<bool> {
        match self {
            Self::User(u) => u.has_passkeys_enabled().await,
            Self::Manager(_) => Ok(false),
        }
    }

    pub async fn passkeys_count(&self) -> laravel::Result<u64> {
        match self {
            Self::User(u) => u.passkeys_count().await,
            Self::Manager(_) => Ok(0),
        }
    }

    pub async fn has_strong_mfa_factor(&self) -> laravel::Result<bool> {
        Ok(self.has_confirmed_totp() || self.has_passkeys_enabled().await?)
    }

    pub fn recovery_codes(&self) -> Vec<String> {
        match self {
            Self::User(u) => u.recovery_codes(),
            Self::Manager(m) => m.recovery_codes(),
        }
    }

    pub fn remaining_recovery_codes_count(&self) -> usize {
        match self {
            Self::User(u) => u.remaining_recovery_codes_count(),
            Self::Manager(m) => m.remaining_recovery_codes_count(),
        }
    }

    pub async fn available_mfa_methods(&self) -> laravel::Result<Vec<MfaMethod>> {
        match self {
            Self::User(u) => u.available_mfa_methods().await,
            Self::Manager(m) => Ok(m.available_mfa_methods()),
        }
    }

    pub async fn has_mfa_enabled(&self) -> laravel::Result<bool> {
        match self {
            Self::User(u) => u.has_mfa_enabled().await,
            Self::Manager(m) => Ok(m.has_mfa_enabled()),
        }
    }

    pub async fn active_trusted_devices_count(&self) -> laravel::Result<u64> {
        match self {
            Self::User(u) => u.active_trusted_devices_count().await,
            Self::Manager(m) => m.active_trusted_devices_count().await,
        }
    }

    pub async fn find_by_guard_and_id(guard: AuthGuard, id: u64) -> laravel::Result<Option<Self>> {
        match guard {
            AuthGuard::User => Ok(User::query()
                .filter(User::id.eq(id) & User::deleted_at.is_null())
                .first()
                .await?
                .map(Account::User)),
            AuthGuard::Manager => Ok(Manager::query()
                .filter(Manager::id.eq(id) & Manager::deleted_at.is_null())
                .first()
                .await?
                .map(Account::Manager)),
        }
    }

    pub async fn find_by_guard_and_email(guard: AuthGuard, email: &str) -> laravel::Result<Option<Self>> {
        match guard {
            AuthGuard::User => Ok(User::query()
                .filter(User::email.eq(email) & User::deleted_at.is_null())
                .first()
                .await?
                .map(Account::User)),
            AuthGuard::Manager => Ok(Manager::query()
                .filter(Manager::email.eq(email) & Manager::deleted_at.is_null())
                .first()
                .await?
                .map(Account::Manager)),
        }
    }

    pub async fn lock_for_update(&self) -> laravel::Result<Option<Self>> {
        match self {
            Self::User(u) => Ok(User::query()
                .filter(User::id.eq(u.id) & User::deleted_at.is_null())
                .lock_for_update()
                .first()
                .await?
                .map(Account::User)),
            Self::Manager(m) => Ok(Manager::query()
                .filter(Manager::id.eq(m.id) & Manager::deleted_at.is_null())
                .lock_for_update()
                .first()
                .await?
                .map(Account::Manager)),
        }
    }

    pub async fn touch_last_login(&mut self) -> laravel::Result<()> {
        let now = laravel::now().timestamp();
        match self {
            Self::User(u) => {
                update!(u {
                    last_login_at: Some(now)
                })
                .await?;
            }
            Self::Manager(m) => {
                update!(m {
                    last_login_at: Some(now)
                })
                .await?;
            }
        }
        Ok(())
    }

    pub async fn revoke_all_tokens(&self) -> laravel::Result<()> {
        PersonalAccessToken::query()
            .filter(
                PersonalAccessToken::tokenable_type.eq(self.morph_type())
                    & PersonalAccessToken::tokenable_id.eq(self.id()),
            )
            .delete()
            .await?;
        Ok(())
    }

    pub async fn revoke_tokens_except(&self, keep_ids: &[u64]) -> laravel::Result<()> {
        if keep_ids.is_empty() {
            return self.revoke_all_tokens().await;
        }

        PersonalAccessToken::query()
            .filter(
                PersonalAccessToken::tokenable_type.eq(self.morph_type())
                    & PersonalAccessToken::tokenable_id.eq(self.id())
                    & PersonalAccessToken::id.is_not_in(keep_ids),
            )
            .delete()
            .await?;
        Ok(())
    }

    pub async fn invalidate_mfa_challenges(&self) -> laravel::Result<()> {
        MfaChallengeRecord::query()
            .filter(
                MfaChallengeRecord::authenticatable_type.eq(self.morph_type())
                    & MfaChallengeRecord::authenticatable_id.eq(self.id())
                    & MfaChallengeRecord::consumed_at.is_null(),
            )
            .delete()
            .await?;
        Ok(())
    }

    pub async fn revoke_trusted_devices(&self) -> laravel::Result<u64> {
        TrustedDevice::query()
            .filter(
                TrustedDevice::authenticatable_type.eq(self.morph_type())
                    & TrustedDevice::authenticatable_id.eq(self.id()),
            )
            .delete()
            .await
    }

    pub async fn update_password(&mut self, plain_password: &str) -> laravel::Result<()> {
        let token = laravel::auth::RememberToken::from(laravel::str::random(60));
        match self {
            Self::User(u) => {
                update!(u {
                    password: plain_password,
                    remember_token: Some(token),
                    pending_email: None::<String>,
                    pending_email_requested_at: None::<Timestamp>,
                })
                .await?;
            }
            Self::Manager(m) => {
                update!(m {
                    password: plain_password,
                    remember_token: Some(token),
                })
                .await?;
            }
        }
        Ok(())
    }

    pub async fn mark_email_verified(&mut self) -> laravel::Result<()> {
        let now = laravel::now().timestamp();
        match self {
            Self::User(u) => {
                update!(u {
                    email_verified_at: Some(now)
                })
                .await?;
            }
            Self::Manager(m) => {
                update!(m {
                    email_verified_at: Some(now)
                })
                .await?;
            }
        }
        Ok(())
    }

    pub async fn enable_totp(&mut self, secret: String, recovery_codes: Vec<String>) -> laravel::Result<()> {
        match self {
            Self::User(u) => {
                update!(u {
                    two_factor_secret: Some(secret),
                    two_factor_recovery_codes: Some(recovery_codes),
                    two_factor_confirmed_at: None::<Timestamp>,
                })
                .await?;
            }
            Self::Manager(m) => {
                update!(m {
                    two_factor_secret: Some(secret),
                    two_factor_recovery_codes: Some(recovery_codes),
                    two_factor_confirmed_at: None::<Timestamp>,
                })
                .await?;
            }
        }
        Ok(())
    }

    pub async fn confirm_totp(&mut self) -> laravel::Result<()> {
        let now = laravel::now().timestamp();
        match self {
            Self::User(u) => {
                update!(u {
                    two_factor_confirmed_at: Some(now)
                })
                .await?;
            }
            Self::Manager(m) => {
                update!(m {
                    two_factor_confirmed_at: Some(now)
                })
                .await?;
            }
        }
        Ok(())
    }

    pub async fn disable_totp(&mut self) -> laravel::Result<()> {
        match self {
            Self::User(u) => {
                update!(u {
                    two_factor_secret: None::<String>,
                    two_factor_recovery_codes: None::<Vec<String>>,
                    two_factor_confirmed_at: None::<Timestamp>,
                })
                .await?;
            }
            Self::Manager(m) => {
                update!(m {
                    two_factor_secret: None::<String>,
                    two_factor_recovery_codes: None::<Vec<String>>,
                    two_factor_confirmed_at: None::<Timestamp>,
                })
                .await?;
            }
        }
        Ok(())
    }

    pub async fn set_recovery_codes(&mut self, codes: Vec<String>) -> laravel::Result<()> {
        match self {
            Self::User(u) => {
                update!(u {
                    two_factor_recovery_codes: Some(codes)
                })
                .await?;
            }
            Self::Manager(m) => {
                update!(m {
                    two_factor_recovery_codes: Some(codes)
                })
                .await?;
            }
        }
        Ok(())
    }

    pub async fn set_email_otp_enabled(&mut self, enabled: bool) -> laravel::Result<()> {
        let value = enabled.then(|| laravel::now().timestamp());
        match self {
            Self::User(u) => {
                update!(u {
                    email_otp_enabled_at: value
                })
                .await?;
            }
            Self::Manager(m) => {
                update!(m {
                    email_otp_enabled_at: value
                })
                .await?;
            }
        }
        Ok(())
    }

    pub async fn delete_passkeys(&self) -> laravel::Result<()> {
        if let Self::User(u) = self {
            laravel_passkeys::Passkey::query()
                .filter(laravel_passkeys::Passkey::user_id.eq(u.id))
                .delete()
                .await?;
        }
        Ok(())
    }
}
