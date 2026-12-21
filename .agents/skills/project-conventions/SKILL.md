---
name: project-conventions
description: Project-specific conventions and best practices for the Laravel for Rust template. Use this when writing, reviewing, or refactoring code in this codebase to ensure consistent patterns, architecture, and style.
---

# Project Conventions & Best Practices

Apply these conventions when writing, reviewing, or refactoring code in this codebase.

## Project Structure

```
src/
├── app.rs                    # Application configuration (providers, auth, routes, middleware)
├── main.rs                   # Entry point
├── lib.rs                    # Library root
├── testing.rs                # Test application factory
├── config/                   # Configuration structs (typed, validated)
├── models/                   # Database models with #[model] derive
├── actions/                  # Business logic organized by domain; one module per action exposing `run`
├── auth/                     # Session/request guards
├── http/
│   ├── handlers/             # HTTP handlers (thin, resource-oriented)
│   │   ├── api/              # User-facing API endpoints
│   │   └── manager/          # Manager/admin API endpoints
│   ├── middleware/           # Request/response middleware
│   ├── requests/             # Validated input structs (Valid<T>)
│   └── resources/            # API response DTOs (serializers)
├── queries/                  # Query specifications, pagination, filtering
├── routes/                   # Route definitions (web, api, manager, channels)
├── events/ & listeners/      # Domain events & listeners
├── mail/                     # Mailable structs
├── support/                  # Shared utilities (TOTP, signed links, operator access, HTTP)
├── rules/                    # Custom validation rules
├── enums/                    # Shared enums
├── data/                     # Internal data transfer structs
├── docs/                     # OpenAPI schemas and Scalar handlers
├── console/                  # Console commands and scheduled tasks
└── exceptions/               # Exception types & rendering
```

Passkeys are provided by the `laravel-rust-passkeys` crate (routes, migrations, model, events); there is no app-level `passkeys.rs` handler or WebAuthn module.

## Handler Conventions

### 1. Resource-Oriented Actions

Use standard CRUD action names:

| Action | HTTP Method | Purpose |
|--------|-------------|---------|
| `index` | GET | List resources (paginated) |
| `show` | GET | Single resource |
| `create` | GET | Show create form (web) |
| `store` | POST | Create resource |
| `edit` | GET | Show edit form (web) |
| `update` | PUT/PATCH | Update resource |
| `destroy` | DELETE | Delete resource |

For non-CRUD operations, create a focused sub-resource handler module:

```
api/
├── account.rs      # /account/* (profile, password, sessions)
├── auth.rs         # /auth/* (register, login, password reset, MFA challenge)
├── mfa.rs          # /account/mfa/* (TOTP, email OTP, recovery codes, trusted devices)
└── verify_email.rs # Web page for email verification link
```

Passkey registration, login, and confirmation routes are registered by the `laravel-rust-passkeys` crate, not by an app handler module.

### 2. Handler Signature Rules

- **One body-reading argument only** (`Valid<T>`, `ValidRequest<T>`, `Json<T>`, or `Request`) — must be **last**
- Use `ValidRequest<T>` when you need both validated input AND the request (headers, IP, etc.)
- Prefer `Valid<T>` for simple validation-only handlers
- Use `Authenticated<User>` / `Authenticated<Manager>` for protected routes
- Use `Params<T>` for route parameters
- Use `Query<T>` for query string parsing

```rust
// Correct: ValidRequest as last argument
pub async fn update_profile(
    user: Authenticated<User>,
    input: ValidRequest<UpdateUserProfileInput>,
) -> laravel::Result<Response>

// Correct: Valid only (no request needed)
pub async fn confirm_totp(
    user: Authenticated<User>,
    input: Valid<ConfirmTotpInput>,
) -> laravel::Result<Response>

// Wrong: Request + Valid together (both read body)
pub async fn bad_handler(
    request: Request,
    input: Valid<Input>,
) -> Result  // Compile error!
```

### 3. Response Format

All API responses use `ApiResource<T>` for consistent envelopes:

```json
// Single resource
{
  "data": { "id": 1, "name": "Ada" },
  "meta": { "resource": "users" }
}

// Collection
{
  "data": [{ "id": 1 }, { "id": 2 }],
  "meta": { "resource": "users", "pagination": { ... } }
}

// Error
{
  "message": "Validation failed",
  "code": "validation_error",
  "errors": { "email": ["The email field is required."] },
  "request_id": "uuid"
}
```

### 4. Status Codes

| Scenario | Status | Method |
|----------|--------|--------|
| Success (GET, PUT, PATCH) | 200 | `ApiResource::make(data)` |
| Created (POST) | 201 | `ApiResource::created(data)` |
| No Content (DELETE) | 204 | `(StatusCode::NO_CONTENT, ()).into_response()` |
| Accepted (async) | 202 | `(StatusCode::ACCEPTED, ()).into_response()` |
| Validation Error | 422 | Automatic via `Valid<T>` |
| Unauthorized | 401 | `ApiException::unauthorized(...)` |
| Forbidden | 403 | `ApiException::forbidden(...)` |
| Not Found | 404 | `ApiException::not_found(...)` |
| Conflict | 409 | `ApiException::conflict(...)` |
| Too Many Requests | 429 | Automatic via throttle middleware |

## Request Validation Conventions

### 1. Input Structs

Place in `src/http/requests/{domain}_req.rs`:

```rust
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, Sometimes};

#[laravel::input]                    // Marks as input struct (enables #[validate])
#[validate(anyone)]                  // Authentication is enforced by route middleware
pub struct CreateUserInput {
    #[validate(required, max_length(255))]
    pub name: String,

    #[validate(required, email, max_length(255), UniqueActiveEmail::for_users(None))]
    pub email: String,

    #[validate(required, password, confirmed)]  // password + password_confirmation
    pub password: Password,
}
```

### 2. Authentication & Input Access

Authentication belongs on route middleware (`Authenticate::via::<UserApiGuard>()`, `Authenticate::via::<ManagerApiGuard>()`, or `Authenticate::via::<UserRefreshGuard>()` for refresh tokens). Input structs use `#[validate(anyone)]` so the route middleware decides who can reach the handler; don't duplicate auth checks in `#[validate(authenticated)]` or `ValidatesRequest::authorize`.

```rust
route
    .prefix("/account")
    .middleware(Authenticate::via::<UserApiGuard>())
    .group(|route| {
        route.patch("/profile", account::update_profile);
    });
```

### 3. Conditional Validation

Use `Sometimes<T>` for optional fields that validate when present:

```rust
pub struct UpdateProfileInput {
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,    // Validate only if provided

    #[validate(required, email, max_length(255))]
    pub email: Sometimes<String>,   // Validate only if provided
}
```

### 4. Complex Validation (`rules = Self::rules`)

For cross-field or context-dependent rules, add `rules = Self::rules` to the input's `#[validate(anyone, ...)]` attribute and define an inherent `rules` method:

```rust
#[laravel::input]
#[validate(anyone, rules = Self::rules)]
pub struct UpdateUserProfileInput {
    #[validate(required, email, max_length(255))]
    pub email: Sometimes<String>,
}

impl UpdateUserProfileInput {
    async fn rules(&self, request: &Request, mut rules: Rules) -> laravel::Result<Rules> {
        let user = request.user::<User>().await?.expect("authenticated by middleware");

        // Add uniqueness rule only if email changed
        if let Some(email) = self.email.present().filter(|e| e != &user.email) {
            rules = rules.field("email", [Rule::custom(UniqueActiveEmail::for_users(Some(user.id)))]);
            rules = rules.field("current_password", [Rule::required(), Rule::current_password()]);
        }
        Ok(rules)
    }
}
```

## Response Resource Conventions

### 1. Resource Structs

Place in `src/http/resources/{domain}_res.rs`:

```rust
use crate::http::resources::api_resource::{format_timestamp, format_opt_timestamp};
use crate::models::User;

#[derive(Debug, Clone, Serialize)]
pub struct UserResource {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&User> for UserResource {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            email_verified_at: format_opt_timestamp(user.email_verified_at),
            created_at: format_timestamp(user.created_at),
            updated_at: format_timestamp(user.updated_at),
        }
    }
}
```

### 2. Conditional Field Selection

Support `?fields=` query parameter via `ValidatedQuery`:

```rust
pub fn serialize_user(user: &User, query: Option<&ValidatedQuery>) -> Value {
    let mut map = Map::new();
    let keep = |field| query.is_none_or(|q| q.field_selected("users", field));

    map.insert("id".into(), json!(user.id));
    if keep("email") { map.insert("email".into(), json!(user.email)); }
    Value::Object(map)
}
```

### 3. Pagination

Use `PaginationMeta` enum (Page / Cursor / Simple):

```rust
let pagination = PaginationMeta::from_total(page, per_page, total);
ApiResource::collection_paginated(items, pagination)
```

## Query & Filtering Conventions

### 1. Query Specifications

Define allowed filters/sorts in `src/queries/entities.rs`:

```rust
pub static USER_QUERY_SPEC: QuerySpec = QuerySpec {
    allowed_filters: &[
        ("id", &[Operator::Eq, Operator::In]),
        ("email", &[Operator::Eq, Operator::Like]),
        ("name", &[Operator::Like]),
        ("status", &[Operator::Eq, Operator::In]),
        ("created_at", &[Operator::Gte, Operator::Lte]),
    ],
    allowed_sorts: &["id", "email", "name", "created_at"],
    default_sort: "-id",
    includes: Vec::new(),
    max_per_page: 100,
};
```

### 2. Validating Requests

```rust
use crate::queries::{QuerySpec, validate_request, ValidatedQuery};

pub async fn index(
    user: Authenticated<User>,
    request: Request,
) -> laravel::Result<Response> {
    let query = validate_request(&request, &USER_QUERY_SPEC, validate_user_status_filter)?;

    let (users, page_meta) = User::query()
        .apply_query(&query)
        .paginate(query.page, query.per_page)
        .await?;

    let resources: Vec<_> = users.iter().map(UserResource::from).collect();
    Ok(ApiResource::collection_paginated(resources, PaginationMeta::from_page_meta(page_meta)).into_response())
}
```

## Testing Conventions

### 1. Test Organization

```
tests/
├── account.rs               # Cargo test target declaring account modules
├── account/                 # Account feature tests
│   ├── passkey_deletion.rs
│   └── profile.rs
├── auth.rs
├── auth/                    # Auth flow tests
│   ├── login.rs
│   ├── registration.rs
│   └── token_lifecycle.rs
├── core.rs
├── core/                    # API, resource, mail, and welcome tests
│   ├── api.rs
│   ├── api_exception.rs
│   ├── api_resource.rs
│   ├── mail.rs
│   └── welcome.rs
├── managers.rs
├── managers/                # Manager/admin tests
│   └── management.rs
├── mfa.rs
├── mfa/                     # Passkey feature tests
│   ├── passkey_confirmation.rs
│   ├── passkey_deletion.rs
│   ├── passkey_integration.rs
│   ├── passkey_login.rs
│   └── passkey_registration.rs
├── query.rs
├── query/                   # Query parsing and validation tests
│   ├── params.rs
│   └── validation.rs
└── support/                 # Shared helpers (not a test target)
    ├── mod.rs
    └── passkey.rs           # Software authenticator
```

Each `<domain>.rs` root is a Cargo test target that declares its feature modules with `#[path = "<domain>/<feature>.rs"] mod <feature>;`.

### 2. Feature Test Pattern

```rust
use laravel::testing::prelude::*;
use crate::models::User;

#[laravel::test]
async fn user_can_register(app: Application) {
    let response = app
        .post("/api/auth/register")
        .json(&json!({
            "name": "Ada",
            "email": "ada@example.com",
            "password": "password123",
            "password_confirmation": "password123",
        }))
        .await
        .assert_ok()
        .assert_json_contains(json!({
            "data": { "name": "Ada", "email": "ada@example.com" }
        }));

    let user = User::query()
        .filter(User::email.eq("ada@example.com"))
        .first()
        .await?
        .expect("user created");
    assert!(user.has_verified_email() == false);
}
```

### 3. Authenticated Test Helpers

```rust
async fn acting_as(app: &Application, user: &User) -> TestRequest {
    let token = PersonalAccessToken::create_token(user, "test", TokenAbility::AccessApi).await?;
    app.with_header("Authorization", format!("Bearer {}", token.plaintext))
}

#[laravel::test]
async fn authenticated_user_can_update_profile(app: Application) {
    let user = User::factory().create().await?;
    let response = acting_as(&app, &user)
        .await
        .patch("/api/account/profile")
        .json(&json!({ "name": "New Name" }))
        .await
        .assert_ok();
}
```

### 4. Faking Subsystems

```rust
use laravel::testing::prelude::*;

#[laravel::test]
async fn registration_queues_welcome_email(app: Application) {
    laravel::mail::fake();
    laravel::queue::fake();

    app.post("/api/auth/register").json(&valid_registration()).await.assert_ok();

    laravel::mail::assert_queued(VerifyEmailMail);
    laravel::queue::assert_pushed(SendWelcomeEmailJob);
}
```

## Error Handling Conventions

### 1. ApiException

All API errors use `ApiException` with structured codes:

```rust
use crate::exceptions::{ApiException, AuthException};

// Domain-specific exceptions
AuthException::invalid_credentials()
AuthException::account_disabled()
AuthException::invalid_reset_token()
AccountException::email_change_link_invalid()
```

### 2. Error Codes Naming

Format: `{domain}.{action}.{reason}`

| Domain | Examples |
|--------|----------|
| `auth` | `auth.invalid_credentials`, `auth.account_disabled` |
| `account` | `account.email_taken`, `account.email_change_expired` |
| `mfa` | `mfa.invalid_code`, `mfa.challenge_expired` |
| `validation` | `validation.required`, `validation.unique` |

### 3. Validation Errors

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

## Database & Model Conventions

### 1. Model Definition

```rust
#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[default]
    pub status: UserStatus,
    #[serde(skip)]
    pub two_factor_secret: Option<Encrypted<String>>,
}
```

### 2. Factory

```rust
#[factory]
impl User {
    fn definition(faker: &Faker) -> Self {
        Self {
            name: faker.name(),
            email: faker.unique().email(),
            password: PasswordHash::make("password").await.unwrap(),
            status: UserStatus::Active,
        }
    }
}
```

### 3. Relationships

```rust
impl User {
    pub fn trusted_devices(&self) -> HasMany<TrustedDevice> {
        self.has_many()
    }
}
```

Passkeys are stored by the `laravel-rust-passkeys` crate's `Passkey` model and queried with `laravel_passkeys::Passkey` rather than an app-defined relationship.

## Middleware Conventions

### 1. Throttle Middleware

Use dedicated throttle functions per endpoint group:

```rust
// Defined in src/http/middleware/throttle.rs
pub async fn throttle_api(request: Request, next: Next) -> Result<Response>
pub async fn throttle_auth(request: Request, next: Next) -> Result<Response>
pub async fn throttle_otp(request: Request, next: Next) -> Result<Response>
```

### 2. Route Grouping

Apply middleware at the group level:

```rust
route
    .middleware(Authenticate::via::<UserApiGuard>())
    .group(|route| {
        route.get("/profile", account::show_profile);
        route.patch("/profile", account::update_profile);
    });
```

## Security Conventions

1. **Never log sensitive data** (passwords, tokens, recovery codes)
2. **Use constant-time comparison** for tokens/secrets (`subtle::ConstantTimeEq`)
3. **Hash tokens before storage** (`PersonalAccessToken::hash_token`)
4. **Validate email uniqueness** with `UniqueActiveEmail` rule
5. **Enforce email verification** via `ensure_email_is_verified` middleware
6. **Rate limit auth endpoints** (login, register, password reset, MFA)
7. **Use signed links** for email verification / password reset (`SignedLink`)
8. **Consume replay codes** for TOTP/email OTP via cache

## Frontend (Inertia + React + TypeScript) Conventions

- Pages in `resources/js/pages/{Domain}/*.tsx`
- Shared components in `resources/js/components/`
- Types in `resources/js/types/`
- Use `laravel-vite-plugin` for asset building
- Form handling via `useForm` hook (Inertia React)

## CI/CD Checklist

Before merging, ensure:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
```
