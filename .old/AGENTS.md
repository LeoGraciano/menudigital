# AGENTS.md - Guidelines for AI Coding Agents

This file provides guidance for AI coding agents working in this repository.

## Project Overview

Menu Digital is a restaurant/bar management system built in Rust using Dioxus 0.7 Fullstack (SSR + WASM). The system provides digital menu, table management, order processing, and Kitchen Display System (KDS) functionality.

## Tech Stack

- **Rust** Edition 2024 (1.92+)
- **Dioxus** 0.7 Fullstack (SSR + WASM hydration)
- **SQLx** 0.8 for PostgreSQL
- **Tokio** async runtime
- **Tailwind CSS** 4.x

---

## Build/Lint/Test Commands

### Development
```bash
# Start development environment (Docker with PostgreSQL)
./scripts/start-dev.sh                    # Without fixtures
./scripts/start-dev.sh --with-fixtures    # With test data
./scripts/start-dev.sh --build            # Rebuild images
./scripts/start-dev.sh --logs             # View logs
./scripts/start-dev.sh --stop             # Stop all

# Local development (requires running PostgreSQL)
dx serve                                  # Dioxus dev server with hot reload
```

### Build
```bash
dx build --release                        # Production build
```

### Quality Checks
```bash
cargo fmt                                 # Format code
cargo clippy                              # Lint with warnings
cargo clippy -- -D warnings              # Lint as errors
cargo test                               # Run all tests
```

### Running Specific Tests
```bash
cargo test <test_name>                   # Run specific test by name
cargo test --test <test_file>            # Run specific test file
cargo test <module_name>                 # Run all tests in a module
cargo test -- --nocapture                # Show print output
cargo test -- --test-threads=1           # Run tests sequentially
```

---

## Code Style Guidelines

### File Naming
- Files: `snake_case.rs` (e.g., `order_service.rs`, `auth_context.rs`)
- Components: `PascalCase` component name (e.g., `fn OrderCard` in `order_card.rs`)

### Module Structure
```
src/
├── components/ui/       # Design system components
├── components/layout/   # Layout components
├── pages/              # Page views
├── stores/             # State (Signals)
├── hooks/             # Custom hooks
├── server/            # Server-only code
│   ├── functions/     # Server Functions (RPC)
│   ├── services/      # Business logic
│   ├── repositories/  # Data access
│   ├── models/       # DTOs and entities
│   └── middleware/   # Auth, permissions
└── shared/            # Types shared client+server
```

### Imports

**Standard library ordering:**
1. `use dioxus::prelude::*;` (for Dioxus components)
2. `use crate::server::...` (project modules)
3. `use crate::shared::...` (shared types)
4. `use serde::{Deserialize, Serialize};`
5. `use std::...`

**Server functions should import dependencies inside the function when possible:**
```rust
#[server]
pub async fn login(email: String, password: String) -> Result<LoginResponse, ServerFnError> {
    use chrono::Utc;
    use sha2::{Digest, Sha256};
    use uuid::Uuid;
    use crate::server::{db::get_pool, services::auth_service};
    // ...
}
```

### Types and Derives

**Models and DTOs:**
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub user: AuthUser,
    pub access_token: String,
    pub refresh_token: String,
}
```

**Enums for variants:**
```rust
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Danger,
}
```

### Error Handling

**Use `AppError` for server-side errors:**
```rust
use crate::server::error::{AppError, AppResult};

// Service layer returns AppResult
pub async fn create_order(...) -> AppResult<OrderResponse> {
    if items.is_empty() {
        return Err(AppError::BadRequest("Order must have items".to_string()));
    }
    // ...
}

// Server functions convert to ServerFnError
#[server]
pub async fn create_order(...) -> Result<OrderResponse, ServerFnError> {
    let order = OrderService::create_order(...).await?;
    Ok(order)
    // AppError auto-converts to ServerFnError
}
```

**Error enum variants:**
- `AppError::Unauthorized(String)` - 401
- `AppError::Forbidden(String)` - 403
- `AppError::NotFound(String)` - 404
- `AppError::BadRequest(String)` - 400
- `AppError::Validation(String)` - 422
- `AppError::Internal(String)` - 500

### Database Queries

**Always include `tenant_id` for multi-tenant isolation:**
```rust
sqlx::query_as!(
    Order,
    "SELECT * FROM orders WHERE id = $1 AND tenant_id = $2",
    id,
    tenant_id  // ALWAYS filter by tenant
)
```

**Use parameterized queries to prevent SQL injection:**
```rust
sqlx::query_as::<_, Order>(
    "SELECT * FROM orders WHERE status = $1 LIMIT $2"
)
.bind(status)
.bind(limit)
```

### Server Functions

**Anatomy of a server function:**
```rust
#[server]
pub async fn create_order(
    tab_id: String,
    items: Vec<CreateOrderItemInput>,
) -> Result<OrderResponse, ServerFnError> {
    // 1. Validate inputs
    if items.is_empty() {
        return Err(ServerFnError::new("Pedido deve ter ao menos 1 item"));
    }
    
    // 2. Get authenticated user (if needed)
    let user = extract_authenticated_user().await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    
    // 3. Get pool and call service
    let pool = get_pool().await?;
    let order = OrderService::create_order(&pool, user.tenant_id, tab_id, items)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    
    Ok(order)
}
```

**Rules:**
- Use `#[server]` (NOT `#[server(Name)]`)
- Always validate inputs before processing
- Include `tenant_id` in all tenant-scoped operations
- Map `AppError` → `ServerFnError` for client communication

### Components (Dioxus)

**Props with defaults:**
```rust
#[derive(Props, Clone, PartialEq)]
pub struct ButtonProps {
    children: Element,
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(default = false)]
    disabled: bool,
}
```

**RSX patterns:**
```rust
rsx! {
    div { class: "p-4 rounded-lg",
        if condition {
            span { "Loading..." }
        }
        for item in &items {
            OrderItem { key: "{item.id}", item: item.clone() }
        }
    }
}
```

### Naming Conventions

| Element | Convention | Example |
|---------|------------|---------|
| Files | snake_case | `order_card.rs` |
| Components | PascalCase | `fn OrderCard` |
| Props struct | PascalCase | `struct OrderCardProps` |
| Enums | PascalCase | `OrderStatus::Pending` |
| Functions | snake_case | `create_order()` |
| Modules | snake_case | `mod order_service` |
| Constants | SCREAMING_SNAKE | `MAX_RETRY_ATTEMPTS` |
| Database tables | snake_case plural | `orders`, `order_items` |
| Database columns | snake_case | `created_at`, `tenant_id` |

### Testing Guidelines

**Test file location:** `tests/` in project root

**Test structure:**
```rust
#[cfg(feature = "server")]
mod server_tests {
    use menudigital::server::services::order_service::OrderService;
    
    #[tokio::test]
    async fn test_create_order_valid() {
        let pool = create_test_pool().await.expect("Should connect to database");
        // Test implementation
    }
}
```

**Run tests:**
```bash
cargo test --features server
```

---

## Key Architectural Patterns

1. **Server Functions** - Type-safe RPC between client and server (not REST)
2. **Multi-tenant Isolation** - Every query MUST include `tenant_id`
3. **SSR for Public Pages** - Use `use_server_future` for public SEO pages
4. **Conditional Compilation** - Server-only code in `target.'cfg(not(target_arch = "wasm32"))'`
5. **Feature Flags** - Server tests gated with `#[cfg(feature = "server")]`

## Documentation

- `docs/DEVELOPMENT_GUIDELINES.md` - Full development conventions
- `docs/ARCHITECTURE.md` - System architecture
- `docs/flows/sessions-tabs-orders.md` - Business flows
- `docs/kds-architecture.md` - KDS WebSocket architecture

## Database

- Migrations: `migrations/` directory (auto-run on startup)
- Fixtures: `fixtures/` directory (load with `--with-fixtures`)
- Connection: `postgresql://menudigital:menudigital@localhost:5432/menudigital`

## Test Users (with fixtures)

| Role | Email | Password |
|------|-------|----------|
| Super Admin | admin@menudigital.com | Test@123 |
| Restaurant | joao@bomsabor.com | Test@123 |
| Pub | patrick@pubirlandes.com | Test@123 |
