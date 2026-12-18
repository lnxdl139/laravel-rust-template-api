---
name: mfa-and-passkeys
description: Implements multi-factor authentication (MFA) flows, TOTP, email OTP, WebAuthn passkeys, recovery codes, and trusted device management in Laravel for Rust. Use when working on MFA, two-factor authentication, passkeys, recovery codes, trusted devices, or challenge-based auth flows.
---

# MFA, TOTP, WebAuthn & Recovery Codes

Consult the installed framework docs and this project's conventions for the MFA module. This module is large (~940 lines in `src/actions/mfa.rs`) and covers:

## MFA Architecture

### 1. Challenge-based Flow

All MFA operations use a **challenge pattern**:

```
1. Create challenge (send_email_code, mfa_passkey_options)
2. Verify challenge (verify_challenge, verify_mfa_passkey)
3. Complete challenge → issue trusted device token
```

Key functions in `src/actions/mfa.rs`:
- `create_mfa_challenge(account, methods)` → creates a challenge row with TTL
- `find_challenge_for_guard(guard, account)` → retrieves active challenge
- `ensure_challenge_open(challenge)` → validates TTL + attempts
- `reserve_attempt(challenge, max_attempts)` → increments attempt counter
- `lock_challenge(challenge)` → marks challenge as completed
- `verify_and_complete_challenge(challenge, verify_fn)` → verifies and issues trusted device
- `complete_challenge(account, plain_token, trusted_device_days)` → final step

### 2. MFA Methods

`MfaMethod` enum defines:
- `Email` → email OTP
- `Totp` → TOTP app (TOTP)
- `Passkey` → WebAuthn passkey

Each method has:
- `enable_*` (e.g., `enable_email_otp`, `enable_totp`, `register_passkey`)
- `disable_*` (e.g., `disable_email_otp`, `destroy_totp`, `delete_passkey`)
- `verify_*` (e.g., `verify_email_otp`, `verify_totp_code`, `verify_mfa_passkey_and_complete`)

### 3. TOTP Conventions

TOTP is handled in `src/support/totp.rs`:
- Use `TOTP::new(secret)` to create/verify TOTP
- Secrets are stored encrypted in `two_factor_secret` field
- Use `verify_totp_with_replay_guard(secret, code, cache_key, ttl)` to prevent replay attacks
- Confirm TOTP before enabling: require user to submit a valid code

### 4. WebAuthn / Passkeys

WebAuthn is handled in `src/support/webauthn.rs`:
- Use `generate_passkey_registration_options(user)` → returns `PasskeyRegistrationOptions`
- Use `register_passkey(user, response)` → stores credential
- Use `generate_mfa_passkey_options(user, challenge)` → returns `PasskeyLoginOptions`
- Use `verify_mfa_passkey_and_complete(user, credential, challenge, auth)` → verifies and completes
- Use `login_with_passkey(credential, challenge, auth)` → login flow
- Use `delete_passkey(user, passkey)` → removes credential

Passkey credentials are stored in `passkeys` table with `user_id`, `credential_id`, `public_key`, `sign_count`, `last_used_at`.

### 5. Recovery Codes

- Generated when MFA is enabled: `regenerate_recovery_codes(account)`
- Each code is used once: `consume_recovery_code(account, code, locale)`
- Codes are stored encrypted in `two_factor_recovery_codes`
- Display codes to user once, then invalidate the display

### 6. Trusted Devices

- After successful MFA completion, issue a trusted device: `issue_trusted_device(account, plain_token, days)`
- Trusted devices are stored in `trusted_devices` table
- List: `list_trusted_devices(user)` → returns active trusted devices
- Destroy: `destroy_trusted_device(user, trusted_device_id)`

### 7. MFA Status

- `get_mfa_status(account)` → returns `MfaStatusData` with:
  - `enabled_methods: Vec<MfaMethod>`
  - `recovery_codes_available: bool`
  - `trusted_devices_count: u32`

## Security Conventions

1. **Never log MFA secrets** (TOTP, recovery codes, passkey credentials)
2. **Challenge TTL** is configurable via `MfaSettings::challenge_ttl_minutes`
3. **Max attempts** per challenge is configurable via `MfaSettings::max_attempts`
4. **Trusted device days** is configurable via `MfaSettings::trusted_device_days`
5. **Email OTP TTL** is configurable via `MfaSettings::email_otp_ttl_minutes`
6. **Recovery code count** is configurable via `MfaSettings::recovery_code_count`

## Testing MFA

- Fake the challenge flow by creating challenge rows directly in the database
- Use `app.travel(...)` to control time for TTL expiration tests
- Verify trusted device issuance by checking the `trusted_devices` table
- Test recovery code consumption by generating codes and verifying they are invalidated
