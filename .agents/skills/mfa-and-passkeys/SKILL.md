---
name: mfa-and-passkeys
description: Implements multi-factor authentication (MFA) flows, TOTP, email OTP, recovery codes, trusted devices, and WebAuthn passkeys in Laravel for Rust. Use when working on MFA, two-factor authentication, passkeys, recovery codes, trusted devices, or challenge-based auth flows.
---

# MFA, TOTP, Recovery Codes & Passkeys

Consult the installed framework docs and this project's conventions for the MFA module. The MFA challenge logic lives in `src/actions/mfa/` (one module per action, each exposing `run`); passkey cryptography and routes are provided by the `laravel-rust-passkeys` crate.

## MFA Architecture

### 1. Challenge-based Flow

API MFA operations use a **challenge pattern**:

```
1. Start a challenge by logging in with a password (or `POST /api/auth/mfa/email/send`)
2. Verify the challenge (`POST /api/auth/mfa/verify`)
3. Complete the challenge → issue tokens and optionally a trusted device token
```

Key actions in `src/actions/mfa/` (call each module's `run`):

- `challenge_gate::run(account, trusted_device_token)` → returns `Option<MfaChallenge>` when MFA is required
- `create_mfa_challenge::run(account, methods)` → creates a challenge row with a TTL
- `find_challenge_for_guard::run(guard, plain_token)` → retrieves the challenge and account
- `ensure_challenge_open::run(challenge, account, method)` → validates TTL, attempts, and available method
- `reserve_attempt::run(challenge, account, method)` → atomically increments attempts
- `lock_challenge::run(guard, challenge_id)` → loads and reserves the attempt for verification
- `verify_and_complete_challenge::run(...)` → verifies TOTP/email/recovery code, issues a trusted device, returns `MfaLoginResultData`
- `complete_challenge::run(...)` → final token issuance
- `issue_trusted_device::run(...)` → stores a hashed trusted device token
- `get_mfa_status::run(account)` → returns `MfaStatusData` (`enabled`, `methods`, `totp_enabled`, `totp_confirmed`, `email_otp_enabled`, `passkeys_count`, `recovery_codes_remaining`, `trusted_devices_count`)
- `wipe_mfa_factors::run(account)` → disables TOTP/email OTP, deletes passkeys, revokes trusted devices, invalidates challenges

### 2. MFA Methods

`MfaMethod` in `src/enums/mfa_method.rs` has three variants accepted by the challenge flow:

- `Totp` → authenticator app
- `Email` → email OTP
- `RecoveryCode` → recovery codes

`ChallengeMfaMethodRule` validates `method` in `VerifyMfaChallengeInput`; any other value (including `passkey`) is rejected as invalid. `MfaMethod::from_str_value` only parses `totp`, `email`, and `recovery_code`.

Passkeys are intentionally **not** part of the MFA challenge flow. They are handled by the `laravel-rust-passkeys` crate below.

### 3. TOTP & Email OTP

TOTP primitives live in `src/support/totp.rs`:

- `generate_totp_secret`, `provisioning_uri`, `qr_svg`
- `verify_totp_code`, `verify_totp_with_replay_guard`
- `generate_recovery_codes`, `generate_numeric_otp`

Secrets are stored encrypted in `two_factor_secret`; recovery codes are encrypted in `two_factor_recovery_codes`.

Actions in `src/actions/mfa/` (each module exposes `run`):

- `enable_totp::run(account)` → returns `TotpSetupData`
- `confirm_totp::run(account, code, locale)` → confirms and enables TOTP
- `disable_totp::run(account, locale)`
- `verify_totp_code::run(account, code)`
- `send_email_otp::run(challenge, account, ...)`, `verify_email_otp::run(challenge, code)`
- `enable_email_otp::run(account, locale)`, `disable_email_otp::run(account, locale)`, `retire_email_otp::run(account, locale)`
- `regenerate_recovery_codes::run(account)`, `consume_recovery_code::run(account, code, locale)`

### 4. Passkeys (WebAuthn)

Passkeys are provided entirely by the **`laravel-rust-passkeys`** crate (v0.4, dependency `laravel-rust-passkeys = "0.4.0"`). There is no hand-written WebAuthn code in this application.

- Provider registration in `src/app.rs`:
  ```rust
  providers.add(laravel_passkeys::Passkeys::<User>::new().redirect("/dashboard"));
  ```
- `User` automatically implements `PasskeyUser` (blanket impl) because it derives `Authenticatable` with an integer key.
- The crate registers its own migration for the `passkeys` table and its own web routes:
  - `GET /user/passkeys/options`, `POST /user/passkeys`, `DELETE /user/passkeys/{passkey}`
  - `GET /passkeys/login/options`, `POST /passkeys/login`
  - `GET /passkeys/confirm/options`, `POST /passkeys/confirm`
- Use `laravel_passkeys::Passkey` for queries; do not define a duplicate app passkey model.
  - `user.has_passkeys_enabled()` / `user.passkeys_count()` in `src/models/user.rs`
  - `Account::delete_passkeys()` in `src/models/account.rs` (called by account/user deletion and `wipe_mfa_factors`)
- Events live in `laravel_passkeys::events`: `PasskeyRegistered<User>`, `PasskeyVerified<User>`, `PasskeyDeleted<User>`.
- Status reports `passkeys_count`; `Account::has_strong_mfa_factor()` includes `has_passkeys_enabled()`.
- Configuration environment variables (read by the crate):
  - `PASSKEYS_RELYING_PARTY_ID` (defaults to the host of `APP_URL`)
  - `PASSKEYS_ALLOWED_ORIGINS` (comma-separated; defaults to the origin of `APP_URL`)
  - `PASSKEYS_USER_HANDLE_SECRET` (defaults to `APP_KEY`)
  - `PASSKEYS_TIMEOUT` (milliseconds, default `60000`)

### 5. Trusted Devices

- Issued with `issue_trusted_device::run(account, device_name, ip_address, user_agent)` after successful MFA
- Stored hashed in `trusted_devices`; listed/deleted via the MFA handlers
- Trusted devices are revoked on password reset/change and account deletion

## Security Conventions

1. **Never log MFA secrets** (TOTP secrets, recovery codes, passkey credentials, trusted device tokens)
2. **Challenge TTL** is configurable via `MfaSettings::challenge_ttl_minutes`
3. **Max attempts** per challenge is configurable via `MfaSettings::max_attempts`
4. **Trusted device days** is configurable via `MfaSettings::trusted_device_days`
5. **Email OTP TTL** is configurable via `MfaSettings::email_otp_ttl_minutes`
6. **Recovery code count** is configurable via `MfaSettings::recovery_code_count`

## Testing MFA & Passkeys

- MFA feature tests cover challenge issuance/verification in `tests/auth/login.rs` and passkey integration in `tests/mfa/passkey_integration.rs`.
- Passkey tests use the shared software P-256 authenticator in `tests/support/passkey.rs` (`Authenticator`, `register()`, `with_origin()`, `sign()`). The `mfa` and `account` test roots declare `mod support;`, and test modules import `crate::support::passkey`.
- Passkey test files are organized by function: `tests/mfa/passkey_registration.rs`, `tests/mfa/passkey_login.rs`, `tests/mfa/passkey_confirmation.rs`, `tests/mfa/passkey_deletion.rs`, `tests/mfa/passkey_integration.rs`, `tests/account/passkey_deletion.rs`.
- The test origin is `app::testing::PASSKEY_ORIGIN` (`http://localhost`, matching `APP_URL` in `.env.testing`).
- Use `acting_as(&user)` for authenticated routes and `with_cookies_from(&options_response)` so the ceremony options stored in the session reach the next request.
