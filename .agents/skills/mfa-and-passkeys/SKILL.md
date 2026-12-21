---
name: mfa-and-passkeys
description: Implements multi-factor authentication (MFA) flows, TOTP, email OTP, recovery codes, trusted devices, and WebAuthn passkeys in Laravel for Rust. Use when working on MFA, two-factor authentication, passkeys, recovery codes, trusted devices, or challenge-based auth flows.
---

# MFA, TOTP, Recovery Codes & Passkeys

Consult the installed framework docs and this project's conventions for the MFA module. The MFA challenge logic lives in `src/actions/mfa.rs`; passkey cryptography and routes are provided by the `laravel-rust-passkeys` crate.

## MFA Architecture

### 1. Challenge-based Flow

API MFA operations use a **challenge pattern**:

```
1. Start a challenge by logging in with a password (or `POST /api/auth/mfa/email/send`)
2. Verify the challenge (`POST /api/auth/mfa/verify`)
3. Complete the challenge → issue tokens and optionally a trusted device token
```

Key functions in `src/actions/mfa.rs`:

- `challenge_gate(account, trusted_device_token)` → returns `Option<MfaChallenge>` when MFA is required
- `create_mfa_challenge(account, methods)` → creates a challenge row with a TTL
- `find_challenge_for_guard(guard, plain_token)` → retrieves the challenge and account
- `ensure_challenge_open(challenge, account, method)` → validates TTL, attempts, and available method
- `reserve_attempt(challenge, account, method)` → atomically increments attempts
- `lock_challenge(guard, challenge_id)` → loads and reserves the attempt for verification
- `verify_and_complete_challenge(...)` → verifies TOTP/email/recovery code, issues a trusted device, returns `MfaLoginResultData`
- `complete_challenge(...)` → final token issuance
- `issue_trusted_device(...)` → stores a hashed trusted device token
- `get_mfa_status(account)` → returns `MfaStatusData` (`enabled`, `methods`, `totp_enabled`, `totp_confirmed`, `email_otp_enabled`, `passkeys_count`, `recovery_codes_remaining`, `trusted_devices_count`)
- `wipe_mfa_factors(account)` → disables TOTP/email OTP, deletes passkeys, revokes trusted devices, invalidates challenges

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

Actions in `src/actions/mfa.rs`:

- `enable_totp(account)` → returns `TotpSetupData`
- `confirm_totp(account, code, locale)` → confirms and enables TOTP
- `disable_totp(account, locale)`
- `verify_totp_code(account, code)`
- `send_email_otp(challenge, account, ...)`, `verify_email_otp(challenge, code)`
- `enable_email_otp(account, locale)`, `disable_email_otp(account, locale)`, `retire_email_otp(account, locale)`
- `regenerate_recovery_codes(account)`, `consume_recovery_code(account, code, locale)`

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

- Issued with `issue_trusted_device(account, device_name, ip_address, user_agent)` after successful MFA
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

- MFA feature tests cover challenge issuance/verification in `tests/auth_registration_login_test.rs` and passkey integration in `tests/mfa_passkey_test.rs`.
- Passkey tests use the shared software P-256 authenticator in `tests/passkey_support.rs` (`Authenticator`, `register()`, `with_origin()`, `sign()`). Each test file declares `mod passkey_support;`.
- Passkey test files are organized by function: `tests/passkey_registration_test.rs`, `tests/passkey_login_test.rs`, `tests/passkey_confirmation_test.rs`, `tests/passkey_deletion_test.rs`, `tests/account_passkey_deletion_test.rs`.
- The test origin is `app::testing::PASSKEY_ORIGIN` (`http://localhost`, matching `APP_URL` in `.env.testing`).
- Use `acting_as(&user)` for authenticated routes and `with_cookies_from(&options_response)` so the ceremony options stored in the session reach the next request.
