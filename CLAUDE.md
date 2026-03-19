# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Menu Digital is a restaurant/bar management system built 100% in Rust using Dioxus 0.7 Fullstack. The system provides digital menu, table management, order processing, and Kitchen Display System (KDS) functionality.

## Tech Stack

- **Rust** Edition 2024 (nightly)
- **Dioxus** 0.7.3 Fullstack (SSR + WASM hydration)
- **SQLx** 0.8 for PostgreSQL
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
├── migrations/    # PostgreSQL migrations (SQLx)
└── fixtures/      # Test data SQL fixtures
```

## Development Commands

```bash
# Local development (requires running PostgreSQL)
cd packages/web && dx serve          # Dioxus dev server with hot reload

# Build
cd packages/web && dx build --release

# Quality
cargo fmt --all
cargo clippy --workspace
cargo test --workspace
```

## Architecture

Multi-package Dioxus Fullstack workspace. The `api` package defines server functions and all backend logic. The `ui` package contains frontend components. The `web` package is the entry point.

### Auth Pattern

Authentication uses cookie-based sessions (no localStorage/token-as-param):
- Login sets a `session` cookie via Set-Cookie header
- Server functions extract auth via helper `extract_auth()` which reads the cookie
- No tokens stored in browser localStorage

## Database

- Migrations: `migrations/` directory (run automatically on startup)
- Fixtures: `fixtures/` directory (load with `--with-fixtures`)
- Connection: `postgresql://menudigital:menudigital@localhost:5432/menudigital`

## Test Users (with fixtures)

| Role | Email | Password | Tenant |
|------|-------|----------|--------|
| platform_admin | admin@menudigital.com | Test@123 | — |
| tenant_admin | joao@bomsabor.com | Test@123 | Bom Sabor |
| tenant_staff | sofia@bomsabor.com | Test@123 | Bom Sabor |
| employee (waiter) | pedro@bomsabor.com | Test@123 | Bom Sabor |
| employee (kitchen) | cozinha@bomsabor.com | Test@123 | Bom Sabor |
