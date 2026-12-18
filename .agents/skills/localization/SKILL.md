---
name: localization
description: Implements internationalization (i18n), locale resolution, and localized error messages in Laravel for Rust. Use when working on language support, Accept-Language parsing, or localized user-facing strings.
---

# Localization (i18n)

This project supports multiple locales with structured translation keys.

## 1. Locale Definition

`src/lang.rs` defines:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    #[default]
    En,
    Ja,
}
```

### Supported Locales

- `en` → English (default)
- `ja` → Japanese

To add a new locale:
1. Add the variant to the `Locale` enum
2. Add its code to `Locale::SUPPORTED`
3. Add translation entries to all translation keys
4. Update the `Locale::parse` match arm
5. Update `Locale::from_accept_language` if needed

## 2. Locale Resolution

Locale is resolved per-request via `set_locale` middleware:

```rust
// In src/http/middleware/set_locale.rs
pub async fn set_locale(request: Request, next: Next) -> Result<Response> {
    let locale = Locale::from_accept_language(
        request.headers().get("accept-language").map(|v| v.to_str().unwrap_or("")),
        Locale::default(),
    );
    // ...
}
```

### Accept-Language Parsing

`Locale::from_accept_language(header, fallback)`:
- Parses `Accept-Language` header (e.g., `ja,en;q=0.9` or `fr-FR,fr;q=0.9,en;q=0.8`)
- Respects quality values (`q=0.9`)
- Falls back to `Locale::default()` if no supported locale matches

### Locale from Request

Access the resolved locale in handlers:

```rust
pub async fn some_handler(request: Request) -> Response {
    let locale = request.locale().copied().unwrap_or(Locale::default());
    // ...
}
```

## 3. Translation Keys

Use structured translation keys with `lang::text()`:

```rust
// Format: {module}.{entity}.{field}
lang::text(locale, "auth_notifications.verify_email.subject", &[])
lang::text(locale, "mfa.email_otp.subject", &[])
lang::text(locale, "auth_errors.invalid_credentials", &[])

// With parameters
lang::text(locale, "auth_notifications.verify_email.expire", &[("minutes", "60")])
```

### Key Structure

| Prefix | Purpose | Examples |
|--------|---------|----------|
| `auth_notifications` | Email notifications | `verify_email`, `reset_password`, `email_change_requested` |
| `auth_errors` | Auth error messages | `invalid_credentials`, `account_disabled`, `email_not_verified` |
| `account_errors` | Account error messages | `email_taken`, `email_change_expired` |
| `mfa` | MFA-related messages | `email_otp.subject`, `email_otp.intro`, `totp.setup` |
| `mfa_alerts` | Security alerts | `new_device`, `password_change` |
| `manager_errors` | Manager-specific errors | `last_active_super_manager` |

## 4. Adding New Translations

### 1. Define the translation struct

```rust
// src/lang.rs
pub struct AuthNotifications {
    pub verify_email_subject: &'static str,
    pub verify_email_intro: &'static str,
    // ...
}
```

### 2. Add locale-specific values

```rust
impl AuthNotifications {
    pub fn for_locale(locale: Locale) -> Self {
        match locale {
            Locale::En => Self {
                verify_email_subject: "Verify your email address",
                verify_email_intro: "Click the link below to verify your email.",
                // ...
            },
            Locale::Ja => Self {
                verify_email_subject: "メールアドレスの確認",
                verify_email_intro: "以下のリンクをクリックしてメールアドレスを確認してください。",
                // ...
            },
        }
    }
}
```

### 3. Use in code

```rust
let messages = AuthNotifications::for_locale(locale);
let subject = messages.verify_email_subject.to_owned();
```

## 5. Localized Error Messages

`ApiException` supports localized messages:

```rust
// In src/exceptions/api_exception.rs
pub fn localized(code: &'static str, status: u16) -> Self {
    let locale = Locale::default();
    let key = format!("{}_errors.{}", code.split('.').next(), code.split('.').last().unwrap_or(""));
    Self {
        code,
        status,
        message: lang::text(locale, &key, &[]),
    }
}
```

When throwing exceptions, the message is localized at resolution time:

```rust
// In handlers
Err(ApiException::unauthorized("auth.email_not_verified", lang::text(locale, "auth_errors.email_not_verified", &[])))
```

## 6. Mailable Localization

Mailables accept a `locale` parameter:

```rust
pub struct VerifyEmailMail {
    pub locale: Locale,
    pub verification_url: String,
    pub expire_minutes: u64,
}

impl Mailable for VerifyEmailMail {
    fn build(&self) -> laravel::Result<Message> {
        let subject = lang::text(self.locale, "auth_notifications.verify_email.subject", &[]);
        let intro = lang::text(self.locale, "auth_notifications.verify_email.intro", &[]);
        // ...
        Ok(Message::new().subject(subject).html(html).text(text))
    }
}
```

## 7. Conventions

1. **Never hardcode user-facing strings** — always use `lang::text` or localized structs
2. **Keep translation keys consistent** — use the `{module}.{entity}.{field}` pattern
3. **Default locale is `En`** — use it as fallback for all missing translations
4. **Localize error messages** at the point where the exception is thrown, not at construction
5. **Support all supported locales** when adding new translation keys
6. **Test locale resolution** with different `Accept-Language` headers

## 8. Testing Localization

```rust
#[laravel::test]
async fn request_uses_japanese_locale(app: Application) {
    let user = User::factory().create().await.expect("create user");
    let bearer = create_token(&user, TokenAbility::AccessApi).await;

    app.get("/api/account/profile")
        .header("Authorization", format!("Bearer {}", bearer))
        .header("accept-language", "ja")
        .await
        .assert_ok();
}
```
