---
name: errors-and-exceptions
description: Defines and handles structured API errors, error codes, and exception reporting in Laravel for Rust. Use when creating custom exceptions, error responses, or configuring error reporting.
---

# Error Handling & Exceptions

All API errors use `ApiException` with structured codes. This ensures consistent error responses and easy localization.

## 1. ApiException Structure

`src/exceptions/api_exception.rs` defines:

```rust
pub struct ApiException {
    pub code: &'static str,      // e.g., "auth.invalid_credentials"
    pub status: u16,             // HTTP status code
    pub message: String,         // Human-readable message
}
```

### Convenience Constructors

```rust
// Domain-specific
AuthException::invalid_credentials()
AuthException::account_disabled()
AuthException::invalid_refresh_token()
AuthException::email_not_verified()

AccountException::email_change_link_invalid()
AccountException::email_taken()

ManagerException::last_active_super_manager()

MfaException::challenge_expired()
MfaException::invalid_code()
```

### Generic Constructors

```rust
ApiException::bad_request(code, msg)
ApiException::unauthorized(code, msg)
ApiException::forbidden(code, msg)
ApiException::not_found(code, msg)
ApiException::conflict(code, msg)
ApiException::too_many_requests(code, msg)
ApiException::service_unavailable(code, msg)
```

## 2. Error Code Naming Convention

Format: `{domain}.{action}.{reason}`

| Domain | Examples |
|--------|----------|
| `auth` | `auth.invalid_credentials`, `auth.account_disabled`, `auth.email_not_verified` |
| `account` | `account.email_taken`, `account.email_change_expired`, `account.no_pending_email_change` |
| `manager` | `manager.last_active_super_manager` |
| `mfa` | `mfa.challenge_expired`, `mfa.invalid_code`, `mfa.method_not_available`, `mfa.too_many_attempts` |
| `validation` | `validation.required`, `validation.unique`, `validation.email` |

## 3. Error Response Format

All errors return JSON with `request_id` for traceability:

```json
{
  "message": "Invalid credentials",
  "code": "auth.invalid_credentials",
  "errors": {},
  "request_id": "uuid"
}
```

- `request_id` is generated per request via `assign_request_id` middleware
- `errors` contains field-level validation errors (empty for non-validation errors)
- `code` is the machine-readable error code

## 4. Localization

Error messages are localized via `src/lang.rs`:

```rust
let message = lang::text(locale, "auth_errors.invalid_credentials", &[]);
```

- `Locale::En` and `Locale::Ja` are supported
- `Locale::from_accept_language(header, fallback)` parses `Accept-Language` header
- Default locale is `Locale::En`

## 5. Validation Errors

Automatic via `Valid<T>` — returns 422 with:

```json
{
  "message": "Validation failed",
  "code": "validation_error",
  "errors": {
    "email": ["The email field is required.", "The email must be a valid email address."],
    "password": ["The password must be at least 8 characters."]
  },
  "request_id": "..."
}
```

## 6. Exception Reporting

`src/exceptions/reporter.rs` implements `laravel::error::Reporter`:

- Logs errors to `tracing` with appropriate level
- Sends to Sentry (if configured) via `Sentry::capture_exception`
- Includes `request_id` in logs for correlation

### When to Report

- **Always report**: 5xx errors, unexpected panics, external service failures
- **Never report**: 4xx errors (client errors like 400, 401, 403, 404, 422)

## 7. Custom Exception Types

Create new exception types in `src/exceptions/api_exception.rs`:

```rust
pub struct BillingException;

impl BillingException {
    pub fn payment_failed() -> ApiException {
        ApiException::bad_request("billing.payment_failed", "Payment processing failed.")
    }

    pub fn subscription_canceled() -> ApiException {
        ApiException::conflict("billing.subscription_canceled", "Subscription has been canceled.")
    }
}
```

## 8. Throwing Exceptions in Actions

```rust
use crate::exceptions::ApiException;

pub async fn create_subscription(user: &User, plan: &Plan) -> Result<(), ApiException> {
    if user.subscription.is_some() {
        return Err(BillingException::subscription_canceled());
    }

    // ...
}
```

## 9. Testing Exceptions

```rust
#[laravel::test]
async fn user_cannot_access_other_users_profile(app: Application) {
    let owner = User::factory().create().await.expect("create owner");
    let user = User::factory().create().await.expect("create user");
    let bearer = create_token(&user, TokenAbility::AccessApi).await;

    app.get(&format!("/api/account/profile"))
        .header("Authorization", format!("Bearer {}", bearer))
        .await
        .assert_status(404)
        .assert_json_path("code", "account.not_found");
}
```

## 10. Conventions

1. **Always use structured codes** — never generic messages
2. **Prefer 404 over 403** when cross-tenant isolation shouldn't reveal record existence
3. **Include `request_id`** in all error responses for traceability
4. **Localize user-facing messages** via `lang::text`
5. **Report 5xx errors** to Sentry/tracing, but **never log sensitive data**
6. **Use appropriate HTTP status codes** (see status code table in `project-conventions`)
