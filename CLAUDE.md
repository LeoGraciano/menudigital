# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Menu Digital is a restaurant/bar management system built 100% in Rust using Dioxus 0.7 Fullstack. The system provides digital menu, table management, order processing, and Kitchen Display System (KDS) functionality.

## Tech Stack

- **Rust** Edition 2024 (nightly) — `rust-toolchain.toml` pins nightly + `wasm32-unknown-unknown` target
- **Dioxus** 0.7.3 Fullstack (SSR + WASM hydration)
- **SQLx** 0.8 for PostgreSQL (compile-time query verification)
- **Tokio** 1.49 async runtime
- **Tailwind CSS** 4.x
- **PostgreSQL** 18

## Workspace Structure

```
menudigital/
├── packages/
│   ├── api/       # Backend: server functions, services, repos, models, middleware
│   ├── ui/        # Frontend: components, pages, stores, hooks, shared DTOs
│   ├── web/       # Web app entry point (main.rs + router)
│   ├── desktop/   # Desktop app (placeholder)
│   └── mobile/    # Mobile app (placeholder)
├── migrations/    # PostgreSQL migrations (SQLx — applied automatically on startup)
└── fixtures/      # Test data SQL fixtures
```

## Development Commands

```bash
# Local development (requires running PostgreSQL)
cd packages/web && dx serve               # Dioxus dev server with hot reload

# Build
cd packages/web && dx build --release

# Quality
cargo fmt --all
cargo clippy --workspace
cargo test --workspace
cargo test -p api --lib                   # Unit tests for api package only
cargo test --test integration_tests       # Integration tests only

# Docker-based development (recommended)
./scripts/start-dev.sh                    # Start all services
./scripts/start-dev.sh --with-fixtures    # Start with test data loaded
./scripts/start-dev.sh --db-only          # PostgreSQL only
./scripts/start-dev.sh --stop
./scripts/test.sh                         # Run all tests in isolated Docker env
./scripts/test.sh --unit
./scripts/test.sh --integration
```

## Architecture

### Dioxus Fullstack Compilation

Code is conditionally compiled for two targets:
- **Server** (`cfg(feature = "server")`): async I/O, database, auth — compiles to binary
- **Client** (WASM via `wasm32-unknown-unknown`): calls server functions via RPC, no DB access

Initial page load is server-side rendered (SSR). The WASM bundle hydrates in the browser for interactivity. Public routes (`/`, `/menu/:slug`) are SSR for SEO; protected routes are rendered client-side post-auth.

### Package Responsibilities

- **`api`**: All backend logic. Server functions (`#[server]` macro) are the only RPC boundary. Layered as `functions → services → repositories → models`. Shared DTOs live in `api::shared` and are re-exported by `ui`.
- **`ui`**: Components, pages, stores (Dioxus Signals), and the `Route` enum. Imports `api::shared` for types.
- **`web`**: Entry point only. Mounts context providers and the router; wires up the DB pool on the server side.

### Server Function Pattern

```rust
#[server]
pub async fn my_function(arg: String) -> Result<MyResponse, ServerFnError> {
    let auth = extract_auth().await?;          // reads `session` cookie, validates JWT, checks DB
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    // enforce multi-tenancy:
    let tenant_id = auth.require_tenant()?;
    // query via repository, apply business logic in service layer
    Ok(response)
}
```

### Auth Pattern

Authentication uses cookie-based sessions — no localStorage, no token-in-URL:
- `login()` sets a `session` cookie (SameSite=Lax, HttpOnly) via `set_session_cookie()`
- `extract_auth()` in `middleware/auth.rs` reads the cookie, validates the JWT, and checks `active_sessions` table for revocation
- `AuthContext` carries `user_id`, `tenant_id`, `unit_id`, `role`, and `personas`
- JWT TTL varies by role: platform/tenant admins get 15 min; waiters/cashiers 8 h; KDS personas (kitchen/bar/expeditor) 24 h

### Multi-Tenancy

Every protected server function must enforce tenant isolation. Always verify `auth.require_tenant()?` matches the resource's `tenant_id`. Platform admins have no `tenant_id` and bypass this check.

### Roles & Personas

Roles: `platform_admin`, `tenant_admin`, `tenant_staff`, `manager`, `employee`
Personas (sub-roles assigned per unit): `waiter`, `reception`, `cashier`, `kitchen`, `bar`, `expeditor`

Use `auth.has_persona("kitchen")` or `auth.has_any_persona(&["kitchen", "bar"])` for feature-level access control.

### State Management (Frontend)

Context providers mounted in `web/src/main.rs`:
- `AuthProvider` — authentication state (`AuthStatus`)
- `UnitContextProvider` — selected unit/establishment
- `CartProvider` — shopping cart
- `OrdersProvider` — order tracking for staff
- `ToastStore` — notifications

### Error Handling

`AppError` (in `api/src/error.rs`) maps to HTTP status codes and converts to `ServerFnError` via `From`. Use `AppResult<T>` as the return type in services and repositories. `user_message()` returns a safe client-facing message while logging the sensitive detail server-side.

## Database

- Migrations run automatically on startup from `migrations/`
- Fixtures loaded with `--with-fixtures` flag (via `fixtures/` SQL files)
- Connection: `postgresql://menudigital:menudigital@localhost:5432/menudigital` (`DATABASE_URL` env var)
- Pool: max 10 connections (singleton via `OnceCell`, accessed via `get_pool()`)

## Test Users (with fixtures)

| Role | Email | Password | Tenant |
|------|-------|----------|--------|
| platform_admin | admin@menudigital.com | Test@123 | — |
| tenant_admin | joao@bomsabor.com | Test@123 | Bom Sabor |
| tenant_staff | sofia@bomsabor.com | Test@123 | Bom Sabor |
| employee (waiter) | pedro@bomsabor.com | Test@123 | Bom Sabor |
| employee (kitchen) | cozinha@bomsabor.com | Test@123 | Bom Sabor |

## Environment Variables

| Variable | Required | Default | Notes |
|----------|----------|---------|-------|
| `DATABASE_URL` | yes | — | PostgreSQL connection string |
| `JWT_SECRET` | yes | — | Min 32 bytes |
| `JWT_ACCESS_EXPIRES_IN` | no | 900s | Access token TTL (overridden per role) |
| `JWT_REFRESH_EXPIRES_IN` | no | 604800s | Refresh token TTL |
