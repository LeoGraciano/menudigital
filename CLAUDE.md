# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Menu Digital is a restaurant/bar management system built 100% in Rust using Dioxus 0.7 Fullstack. The system provides digital menu, table management, order processing, and Kitchen Display System (KDS) functionality.

## Tech Stack

- **Rust** Edition 2024 (1.92+)
- **Dioxus** 0.7 Fullstack (SSR + WASM hydration)
- **SQLx** 0.8 for PostgreSQL
- **Tokio** 1.48 async runtime
- **Tailwind CSS** 4.x
- **PostgreSQL** 18

## Development Commands

```bash
# Start development environment (Docker)
./scripts/start-dev.sh                    # Without fixtures
./scripts/start-dev.sh --with-fixtures    # With test data
./scripts/start-dev.sh --build            # Rebuild images
./scripts/start-dev.sh --logs             # View logs
./scripts/start-dev.sh --stop             # Stop all

# Local development (requires running PostgreSQL)
dx serve                                  # Dioxus dev server with hot reload

# Build
dx build --release                        # Production build

# Quality
cargo fmt                                 # Format code
cargo clippy                              # Lint
cargo test                                # Run tests
```

## Architecture

This is a **Dioxus Fullstack** application - there is no separate backend. Everything runs in one binary:

```
src/
├── main.rs                 # Entry point
├── app.rs                  # Root component
├── router.rs               # Typed routes
├── components/             # Reusable UI components
│   ├── ui/                 # Design system (button, card, badge, etc.)
│   ├── layout/             # Layouts (header, sidebar, main_layout)
│   ├── menu/               # Menu components
│   ├── tables/             # Table management components
│   └── orders/             # Order components
├── pages/                  # Page views
│   ├── public/             # SSR pages (menu for SEO)
│   ├── auth/               # Login
│   ├── dashboard/
│   ├── tables/
│   ├── orders/
│   ├── kds/
│   ├── cashier/
│   └── admin/
├── stores/                 # State management (Signals)
├── hooks/                  # Custom hooks
└── server/                 # Server-only code (not compiled to WASM)
    ├── functions/          # Server Functions (RPC endpoints)
    │   ├── auth.rs         # Login, logout, refresh
    │   ├── menu.rs         # Public menu queries
    │   ├── tables.rs       # Table/session management
    │   └── orders.rs       # Order CRUD
    ├── services/           # Business logic (18 services)
    ├── repositories/       # Data access layer (20 repos)
    ├── models/             # DTOs and entities (22 models)
    ├── middleware/         # Auth, permissions, tenant isolation
    ├── websocket/          # KDS real-time (events, hub, handler)
    ├── config/             # Configuration
    ├── db.rs               # PostgreSQL connection pool
    └── error.rs            # Error types
```

## Key Patterns

### Server Functions (not REST)
All client-server communication uses Dioxus Server Functions for type-safe RPC:

```rust
#[server(CreateOrder)]
pub async fn create_order(tab_id: String, items: Vec<OrderItem>) -> Result<Order, ServerFnError> {
    let pool = get_pool().await?;
    // Business logic here
}
```

### Multi-Tenant Isolation
Every database query MUST include `tenant_id` from the authenticated user's JWT:

```rust
sqlx::query_as!(Order, 
    "SELECT * FROM orders WHERE id = $1 AND tenant_id = $2",
    id, tenant_id  // Always filter by tenant
)
```

### SSR for Public Pages
Public menu pages use SSR for SEO. Use `use_server_future` for data fetching:

```rust
let menu = use_server_future(|| async { get_public_menu_items(slug).await })?;
```

### Conditional Compilation
Server-only code is gated with `#[cfg(not(target_arch = "wasm32"))]` in Cargo.toml dependencies. The `src/server/` module only compiles for the server target.

## Database

- Migrations: `migrations/` directory (run automatically on startup)
- Fixtures: `fixtures/` directory (load with `--with-fixtures`)
- Connection: `postgresql://menudigital:menudigital@localhost:5432/menudigital`

## Test Users (with fixtures)

| Role | Email | Password |
|------|-------|----------|
| Super Admin | admin@menudigital.com | Test@123 |
| Restaurant | joao@bomsabor.com | Test@123 |
| Pub | patrick@pubirlandes.com | Test@123 |

## URLs (Development)

- **App**: http://localhost:8080
- **PostgreSQL**: localhost:5432

## MCP Servers Available

- `postgres`: Direct database access for queries
- `rust-docs`: Documentation for dioxus, axum, sqlx crates

## Documentation References

- `docs/DEVELOPMENT_GUIDELINES.md` - Coding conventions and patterns
- `docs/ARCHITECTURE.md` - System architecture diagrams
- `docs/STATUS.md` - Current implementation status
- `docs/flows/sessions-tabs-orders.md` - Business flow documentation
- `docs/kds-architecture.md` - KDS WebSocket architecture
