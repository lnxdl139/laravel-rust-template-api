# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, middleware, and the `laravel-rust-passkeys` provider (`Passkeys::<User>`).
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `manager.rs`, `channels.rs`). Passkey routes are registered by the `laravel-rust-passkeys` crate.
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/actions/` — Business logic organized by domain with one module per action (`<domain>/<action>.rs`) exposing `run`.
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands and scheduled tasks (`mod.rs` declares the schedule; task functions live in `tasks.rs`).
- `src/docs/` — OpenAPI schemas and Scalar documentation handlers.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and unit tests (`#[laravel::test]`) grouped by domain (`account/`, `auth/`, `core/`, `managers/`, `mfa/`, `query/`), with shared helpers in `tests/support/` (including the software passkey authenticator).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Put domain actions under `src/actions/<domain>/<action>.rs` as `pub async fn run(...)` and call them as `actions::<domain>::<action>::run(...)`.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.
- Passkeys are provided by the `laravel-rust-passkeys` crate: use `laravel_passkeys::Passkey`, `PasskeyUser`, its routes/handlers, and its events. Do not add hand-written WebAuthn code or duplicate passkey models/inputs. Passkeys are not part of the API MFA challenge flow (`totp`, `email`, `recovery_code` only).

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `project-conventions` — Project layout, handlers, resources, models, and testing conventions in this template.
- `auth-and-authorization` — Session/request authentication, auth pages, policies, and permission checks.
- `mfa-and-passkeys` — MFA challenges (TOTP, email OTP, recovery codes, trusted devices) and passkeys via `laravel-rust-passkeys`.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `errors-and-exceptions` — Structured API errors, error codes, and exception reporting.
- `localization` — Locale resolution and localized user-facing strings.
- `query-and-filtering` — Query specifications, filtering, sorting, field selection, and pagination.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
