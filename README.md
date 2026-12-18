<p align="center">
  <h1 align="center">Laravel for Rust Template API</h1>
  <p align="center">A robust, full-stack template API built with Laravel for Rust, Axum, Inertia, React, TypeScript, and Tailwind CSS.</p>
</p>

---

## About The Project

This is a full-stack template application powered by **Laravel for Rust**, featuring:
- **Comprehensive API & Management endpoints** (Auth, MFA via TOTP/Email OTP/Passkeys, Account Management, User & Manager CRUD, Sessions, Trusted Devices).
- **Auto-generated OpenAPI 3.1 & Scalar Documentation** (`/api/docs`).
- **Modern Frontend** using Inertia v3, React, TypeScript, and Tailwind CSS.
- **Robust Testing Suite** with HTTP feature tests and subsystem fakes.

---

## Project Structure

- `src/app.rs` — Application configuration, migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Resource-oriented request handlers organized by domain (`api/`, `manager/`).
- `src/models/` — Database models and factories.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and unit tests (`#[laravel::test]`).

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
