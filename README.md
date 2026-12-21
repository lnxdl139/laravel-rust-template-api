<p align="center">
  <h1 align="center">Laravel for Rust Template API</h1>
  <p align="center">A robust, full-stack template API built with Laravel for Rust, Axum, Inertia, React, TypeScript, and Tailwind CSS.</p>
</p>

---

## About The Project

This is a full-stack template application powered by **Laravel for Rust**, featuring:
- **Comprehensive API & Management endpoints** (Auth, MFA via TOTP/Email OTP, Account Management, User & Manager CRUD, Sessions, Trusted Devices).
- **Passkeys (WebAuthn)** handled by the `laravel-rust-passkeys` crate: passkey registration, passwordless login, and password confirmation.
- **Auto-generated OpenAPI 3.1 & Scalar Documentation** (`/api/docs`).
- **Modern Frontend** using Inertia v3, React, TypeScript, and Tailwind CSS.
- **Robust Testing Suite** with HTTP feature tests and subsystem fakes.

---

## Project Structure

- `src/app.rs` — Application configuration, migrations, auth, routing, middleware, and the `laravel-rust-passkeys` provider.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `manager.rs`, `channels.rs`). Passkey routes (`/user/passkeys/*`, `/passkeys/login/*`, `/passkeys/confirm/*`) are registered by the `laravel-rust-passkeys` crate.
- `src/http/handlers/` — Resource-oriented request handlers organized by domain (`api/`, `manager/`).
- `src/actions/` — Business logic organized by domain (`auth`, `mfa`, `account`, `users`, `managers`).
- `src/models/` — Database models and factories.
- `src/console/` — Console commands and scheduled tasks (logic in `tasks.rs`, scheduling in `mod.rs`).
- `src/docs/` — OpenAPI schemas and Scalar UI handlers.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and unit tests (`#[laravel::test]`), including passkey feature tests using the shared `tests/passkey_support.rs` software authenticator.

---

## Getting Started

### Prerequisites

- Rust (latest stable)
- Node.js & npm (for frontend assets)
- PostgreSQL (or SQLite/MySQL configured in `.env`)
- `laravel` CLI or `cargo run`

### Installation & Running

1. **Clone the repository**:
   ```bash
   git clone <repository-url>
   cd laravel-rust-template-api
   ```

2. **Configure environment**:
   Copy `.env.example` to `.env` and configure your database credentials.
   Passkeys default to the host of `APP_URL`; optionally set `PASSKEYS_RELYING_PARTY_ID`, `PASSKEYS_ALLOWED_ORIGINS` (comma-separated), `PASSKEYS_USER_HANDLE_SECRET`, and `PASSKEYS_TIMEOUT` (milliseconds).

3. **Run migrations**:
   ```bash
   laravel migrate
   # or cargo run -- migrate
   ```

4. **Build frontend assets**:
   ```bash
   npm install
   npm run build
   ```

5. **Start the application**:
   ```bash
   cargo run
   ```

---

## Running with Docker

If you prefer using Docker and Docker Compose (recommended for easy database and service orchestration):

1. **Start containers**:
   ```bash
   docker compose up -d --build
   ```

2. **Run migrations & seed database**:
   ```bash
   docker compose exec app ./server migrate:fresh --seed
   ```

3. **Seed database only**:
   ```bash
   docker compose exec app ./server db:seed
   ```

4. **Stop containers**:
   ```bash
   docker compose down
   ```

---

## Passkeys

WebAuthn passkeys are provided by [`laravel-rust-passkeys`](https://crates.io/crates/laravel-rust-passkeys) and registered in `src/app.rs` with `Passkeys::<User>::new().redirect("/dashboard")`. The crate owns the passkey migration, `Passkey` model (re-exported via `app::models::User` implementing `PasskeyUser`), routes, and events.

| Method | Route | Purpose |
| --- | --- | --- |
| `GET` | `/user/passkeys/options` | Registration options (authenticated) |
| `POST` | `/user/passkeys` | Store a newly registered passkey (authenticated) |
| `DELETE` | `/user/passkeys/{passkey}` | Delete one of the user's passkeys (authenticated) |
| `GET` | `/passkeys/login/options` | Login options (guest) |
| `POST` | `/passkeys/login` | Sign in with a passkey (guest) |
| `GET` | `/passkeys/confirm/options` | Password-confirmation options (authenticated) |
| `POST` | `/passkeys/confirm` | Confirm the user's password with a passkey (authenticated) |

Passkeys are separate from the API MFA challenge flow (`totp`, `email`, `recovery_code`); deleting an account or wiping MFA factors removes the user's passkeys.

---

## API Documentation & Scalar UI

Once the application is running, you can access the interactive API documentation powered by **Scalar** at:
- **Scalar UI**: `http://localhost:8000/api/docs`
- **OpenAPI JSON Spec**: `http://localhost:8000/api/docs/openapi.json`

---

## Testing & Quality Assurance

- **Run Rust tests**:
  ```bash
  cargo test
  ```
- Passkey tests use a software P-256 authenticator in `tests/passkey_support.rs` and exercise the real HTTP routes end to end (`tests/passkey_registration_test.rs`, `tests/passkey_login_test.rs`, `tests/passkey_confirmation_test.rs`, `tests/passkey_deletion_test.rs`, `tests/mfa_passkey_test.rs`, `tests/account_passkey_deletion_test.rs`).
- **Lint Rust code (Clippy)**:
  ```bash
  cargo clippy --all-targets
  ```
- **Frontend Typecheck & Lint**:
  ```bash
  npm run types:check
  npm run check
  ```

---

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
