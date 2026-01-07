# Regras de Desenvolvimento - Menu Digital

Este documento define as regras, convencoes e boas praticas para o desenvolvimento do projeto.

---

## IMPORTANTE: Versoes das Tecnologias

**SEMPRE consulte a documentacao das versoes EXATAS listadas abaixo. NAO use informacoes de versoes anteriores.**

### Stack Unica (100% Rust + Dioxus Fullstack)

| Tecnologia | Versao | Documentacao |
|------------|--------|--------------|
| **Rust** | Edition 2024 (1.92+) | https://doc.rust-lang.org/edition-guide/rust-2024/ |
| **Dioxus** | 0.7 | https://dioxuslabs.com/learn/0.7/ |
| **Axum** | 0.8 (integrado) | https://docs.rs/axum/0.8 |
| **SQLx** | 0.8 | https://docs.rs/sqlx/0.8 |
| **Tokio** | 1.48 | https://docs.rs/tokio/1.48 |
| **server_fn** | (via Dioxus) | Integrado no Dioxus 0.7 |
| **Serde** | 1.0 | https://docs.rs/serde/1.0 |
| **jsonwebtoken** | 10 | https://docs.rs/jsonwebtoken/10 |
| **validator** | 0.20 | https://docs.rs/validator/0.20 |
| **chrono** | 0.4 | https://docs.rs/chrono/0.4 |
| **uuid** | 1.x | https://docs.rs/uuid/1 |
| **thiserror** | 2.x | https://docs.rs/thiserror/2 |
| **Tailwind CSS** | 4.x | https://tailwindcss.com/docs |

---

## Arquitetura: Dioxus Fullstack + Server Functions

O sistema utiliza **Dioxus 0.7 Fullstack** como unico backend para TODAS as plataformas:

```
┌─────────────────────────────────────────────────────────────────┐
│                        CLIENTES                                  │
├─────────────────┬─────────────────┬─────────────────────────────┤
│  Web Browser    │  App Android    │  Desktop (Windows/Mac/Linux)│
│  (WASM + SSR)   │  (APK Dioxus)   │  (Binario Dioxus)           │
└────────┬────────┴────────┬────────┴────────┬────────────────────┘
         │                 │                 │
         │                 │                 │
         └─────────────────┼─────────────────┘
                           │
                    Server Functions
                     (RPC type-safe)
                           │
                           ▼
┌─────────────────────────────────────────────────────────────────┐
│                   DIOXUS FULLSTACK SERVER                        │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │               Server Functions (24 funções)               │   │
│  │     Auth (5) | Menu (5) | Tables (7) | Orders (7)        │   │
│  └──────────────────────────────────────────────────────────┘   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                     WebSocket (KDS)                       │   │
│  │              Real-time por unit_id                        │   │
│  └──────────────────────────────────────────────────────────┘   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                  Business Logic                           │   │
│  │      Services (18) | Repositories (20) | Models (22)     │   │
│  └──────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                        PostgreSQL 16                             │
└─────────────────────────────────────────────────────────────────┘
```

### Por que Server Functions e NAO REST?

| Aspecto | Server Functions | REST API |
|---------|------------------|----------|
| **Type-safety** | ✅ Compile-time | ❌ Runtime errors |
| **Boilerplate** | ✅ Minimo | ❌ Muito codigo |
| **Serializacao** | ✅ Automatica | ❌ Manual |
| **Cross-platform** | ✅ Web/Mobile/Desktop | ✅ Universal |
| **Streaming** | ✅ SSE, WebSocket | ⚠️ Complexo |
| **Bundle size** | ✅ Code splitting | N/A |

**Server Functions funcionam em TODAS as plataformas Dioxus:**
- Web (WASM + SSR)
- Android (APK)
- iOS (IPA)
- Desktop (Windows, macOS, Linux)

### Camadas e Responsabilidades

| Camada | Localizacao | Responsabilidade |
|--------|-------------|------------------|
| **Pages** | `frontend/src/pages/` | Views e paginas |
| **Components** | `frontend/src/components/` | UI reutilizavel |
| **Stores** | `frontend/src/stores/` | State (Signals) |
| **Hooks** | `frontend/src/hooks/` | Logic reutilizavel |
| **Server Functions** | `frontend/src/server/functions/` | RPC endpoints |
| **Services** | `frontend/src/server/services/` | Business logic |
| **Repositories** | `frontend/src/server/repositories/` | Data access |
| **Models** | `frontend/src/server/models/` | DTOs e entidades |
| **Middleware** | `frontend/src/server/middleware/` | Auth, RBAC, Tenant |
| **WebSocket** | `frontend/src/server/websocket/` | KDS real-time |
| **Shared** | `shared/src/` | Tipos client+server |

---

## Indice

1. [Fluxo de Trabalho](#1-fluxo-de-trabalho)
2. [Regras de Commit e Branch](#2-regras-de-commit-e-branch)
3. [Server Functions](#3-server-functions)
4. [Componentes e Pages](#4-componentes-e-pages)
5. [State Management](#5-state-management)
6. [Testes](#6-testes)
7. [Banco de Dados](#7-banco-de-dados)
8. [Build e Deploy](#8-build-e-deploy)
9. [Code Review](#9-code-review)
10. [MCP (Model Context Protocol)](#10-mcp-model-context-protocol)

---

## 1. Fluxo de Trabalho

### Regra de Ouro: Uma Feature, Uma Branch, Um Commit

```bash
# Fluxo correto
git checkout -b feat/order-tracking
# ... desenvolve ...
git add .
git commit -m "feat(orders): add real-time order tracking"
git push origin feat/order-tracking
# Abre PR, merge
git checkout main && git pull

# Proximo modulo
git checkout -b feat/kds-improvements
```

### Ordem de Implementacao

Para cada nova feature, seguir esta ordem:

1. **Shared Types** - Tipos em `shared/src/models/` (usado por client e server)
2. **Server Model** - DTOs em `frontend/src/server/models/`
3. **Repository** - Data access em `frontend/src/server/repositories/`
4. **Service** - Business logic em `frontend/src/server/services/`
5. **Server Function** - RPC em `frontend/src/server/functions/`
6. **Store** - State management em `frontend/src/stores/`
7. **Components** - UI em `frontend/src/components/`
8. **Page** - View em `frontend/src/pages/`
9. **Testes** - Seguindo TESTING_GUIDELINES.md

### Checklist Antes do Commit

- [ ] Codigo compila (`dx build`)
- [ ] Lint passa (`cargo clippy`)
- [ ] Formatado (`cargo fmt`)
- [ ] Testes passam (`cargo test`)
- [ ] Server Functions funcionam em dev (`dx serve`)

---

## 2. Regras de Commit e Branch

### Nomenclatura de Branches

```
feat/<feature>      # Nova feature
fix/<bug>           # Correcao de bug
refactor/<area>     # Refatoracao
docs/<assunto>      # Documentacao
test/<modulo>       # Testes
chore/<tarefa>      # Manutencao
```

### Formato de Commits (Conventional Commits)

```
<tipo>(<escopo>): <descricao>
```

**Tipos:** `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`

**Exemplos:**
```
feat(orders): add CreateOrder server function
fix(auth): handle token refresh correctly
refactor(kds): extract websocket handler
test(tables): add tenant isolation tests
```

---

## 3. Server Functions

### Anatomia de uma Server Function

```rust
// frontend/src/server/functions/orders.rs

use dioxus::prelude::*;
use crate::server::{
    db::get_pool,
    middleware::auth::extract_authenticated_user,
    services::OrderService,
    models::{CreateOrderInput, OrderResponse},
    error::AppError,
};

/// Criar novo pedido para uma tab
#[server(CreateOrder)]
pub async fn create_order(
    tab_id: String,
    items: Vec<CreateOrderItemInput>,
) -> Result<OrderResponse, ServerFnError> {
    // 1. Extrair usuario autenticado
    let user = extract_authenticated_user().await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    
    // 2. Validar inputs
    if items.is_empty() {
        return Err(ServerFnError::new("Pedido deve ter ao menos 1 item"));
    }
    
    // 3. Obter pool e chamar service
    let pool = get_pool().await?;
    let service = OrderService::new(pool);
    
    let order = service
        .create_order(user.tenant_id, tab_id, items, user.id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    
    Ok(order)
}
```

### Regras para Server Functions

1. **Sempre autenticar** - Usar `extract_authenticated_user()` em rotas protegidas
2. **Validar inputs** - Antes de processar
3. **Mapear erros** - `AppError` → `ServerFnError`
4. **Tenant isolation** - Sempre passar `tenant_id` para services

### Server Functions Implementadas (24)

| Modulo | Functions |
|--------|-----------|
| **Auth** | Login, Logout, GetCurrentUser, RefreshToken, ChangePassword |
| **Menu** | GetTenantBySlug, GetPublicCategories, GetPublicMenuItems, GetPublicMenuItem, SearchPublicMenuItems |
| **Tables** | GetTables, GetTable, OpenTableSession, CloseTableSession, FreeTable, GetTableTab, GetTablesSummary |
| **Orders** | GetTabOrders, GetActiveOrders, GetOrder, CreateOrder, UpdateOrderStatus, GetTabOrdersSummary, GetOrdersSummary |

### Chamando Server Functions no Cliente

```rust
#[component]
pub fn OrderPage(tab_id: String) -> Element {
    let mut order_result = use_signal(|| None::<Result<OrderResponse, ServerFnError>>);
    
    let submit_order = move |items: Vec<CreateOrderItemInput>| {
        let tab = tab_id.clone();
        spawn(async move {
            let result = create_order(tab, items).await;
            order_result.set(Some(result));
        });
    };
    
    rsx! {
        // UI...
    }
}
```

---

## 4. Componentes e Pages

### Estrutura de Componentes

```
frontend/src/components/
├── mod.rs
├── ui/                   # Design system
│   ├── button.rs
│   ├── card.rs
│   ├── badge.rs
│   ├── modal.rs
│   └── skeleton.rs
├── layout/               # Layouts
│   ├── header.rs
│   ├── sidebar.rs
│   └── authenticated_layout.rs
├── menu/                 # Componentes de cardapio
├── orders/               # Componentes de pedidos
└── kds/                  # Componentes KDS
```

### Convencoes de Nomenclatura

| Elemento | Convencao | Exemplo |
|----------|-----------|---------|
| Arquivos | snake_case | `order_card.rs` |
| Componentes | PascalCase | `fn OrderCard` |
| Props | PascalCase | `struct OrderCardProps` |
| Hooks | snake_case com use_ | `fn use_auth()` |

### RSX Padrao

```rust
#[component]
pub fn OrderCard(
    order: OrderResponse,
    #[props(default = false)] compact: bool,
) -> Element {
    let status_class = match order.status {
        OrderStatus::Pending => "bg-yellow-100",
        OrderStatus::Preparing => "bg-blue-100",
        OrderStatus::Ready => "bg-green-100",
        _ => "bg-gray-100",
    };
    
    rsx! {
        div { class: "p-4 rounded-lg border {status_class}",
            // Header
            div { class: "flex justify-between items-center",
                h3 { class: "font-bold text-lg",
                    "Pedido #{order.order_number}"
                }
                Badge { variant: order.status.to_string() }
            }
            
            // Items
            if !compact {
                ul { class: "mt-2 space-y-1",
                    for item in &order.items {
                        li { "{item.quantity}x {item.name}" }
                    }
                }
            }
        }
    }
}
```

### Pages com Server Future

```rust
#[component]
pub fn TablesPage() -> Element {
    // Server future para SSR + client
    let tables = use_server_future(|| async {
        get_tables().await
    })?;
    
    match tables.value().read().as_ref() {
        Some(Ok(data)) => rsx! {
            div { class: "grid grid-cols-2 md:grid-cols-4 gap-4",
                for table in data {
                    TableCard { table: table.clone() }
                }
            }
        },
        Some(Err(e)) => rsx! { ErrorMessage { message: e.to_string() } },
        None => rsx! { LoadingSkeleton {} },
    }
}
```

### Router Tipado

```rust
#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    // Publico (SSR para SEO)
    #[route("/menu/:tenant_slug")]
    PublicMenu { tenant_slug: String },
    
    // Auth
    #[route("/login")]
    Login {},
    
    // Autenticado
    #[layout(AuthenticatedLayout)]
        #[route("/")]
        Dashboard {},
        
        #[route("/tables")]
        Tables {},
        
        #[route("/orders")]
        Orders {},
        
        #[route("/kds")]
        KdsPanel {},
        
        #[nest("/admin")]
            #[route("/menu")]
            AdminMenu {},
            #[route("/users")]
            AdminUsers {},
        #[end_nest]
    #[end_layout]
    
    #[route("/:..route")]
    NotFound { route: Vec<String> },
}
```

---

## 5. State Management

### Signals e Context

```rust
// frontend/src/stores/auth.rs

#[derive(Clone, Default)]
pub struct AuthState {
    pub user: Option<UserResponse>,
    pub is_loading: bool,
    pub error: Option<String>,
}

// Provider no App
pub fn use_auth_provider() {
    use_context_provider(|| Signal::new(AuthState::default()));
}

// Hook para consumir
pub fn use_auth() -> Signal<AuthState> {
    use_context::<Signal<AuthState>>()
}

// Uso em componentes
#[component]
pub fn Header() -> Element {
    let auth = use_auth();
    
    rsx! {
        nav {
            if let Some(user) = &auth.read().user {
                span { class: "font-medium", "Ola, {user.name}" }
                button { 
                    onclick: move |_| { /* logout */ },
                    "Sair" 
                }
            } else {
                Link { to: Route::Login {}, "Entrar" }
            }
        }
    }
}
```

### Stores Disponiveis

| Store | Arquivo | Estado |
|-------|---------|--------|
| Auth | `stores/auth.rs` | Usuario logado, loading |
| Menu | `stores/menu.rs` | Items do cardapio |
| Orders | `stores/orders.rs` | Pedidos ativos |
| KDS | `stores/kds.rs` | Estado do KDS |

---

## 6. Testes

### Referencia Principal

**[backend/tests/TESTING_GUIDELINES.md](../backend/tests/TESTING_GUIDELINES.md)**

### Arquivos de Teste Existentes (29)

```
backend/tests/
├── common/                       # Fixtures e helpers
│   └── mod.rs
├── *_http_tests.rs              # Testes HTTP (15 arquivos)
├── *_tests.rs                   # Testes unitarios (10 arquivos)
├── state_transition_tests.rs    # Transicoes de estado
├── validation_edge_cases_tests.rs
└── websocket_tests.rs
```

### Regras Obrigatorias

Todo modulo DEVE ter testes que cobrem:

1. **CRUD Completo** - Create, Read, Update, Delete
2. **Isolamento Multi-Tenant** - Tenant A ≠ Tenant B
3. **Permissoes por Role** - RBAC enforced
4. **Autenticacao** - Token obrigatorio
5. **Validacao de Input** - Campos invalidos = erro
6. **Transicoes de Estado** - Entidades dependentes

### Testes de Server Functions (NOVO)

Para testar Server Functions, use o padrao:

```rust
// tests/server_function_tests.rs

#[tokio::test]
async fn test_create_order_server_function() {
    let app = TestApp::new().await;
    
    // Setup: Login e obter token
    let token = app.login_as_restaurant_waiter().await;
    
    // Chamar Server Function via HTTP (internamente)
    let response = app
        .post_json_with_auth("/api/create_order", json!({
            "tab_id": fixtures::TAB_OPEN,
            "items": [{"menu_item_id": fixtures::ITEM_PICANHA, "quantity": 1}]
        }), &token)
        .await;
    
    assert_eq!(response.status, StatusCode::OK);
}
```

### Comandos de Teste

```bash
# Todos os testes
cargo test

# Teste especifico
cargo test order_http_tests

# Com output
cargo test -- --nocapture

# Apenas testes de integracao
cargo test --test '*_http_tests'
```

---

## 7. Banco de Dados

### Migrations

```bash
sqlx migrate add create_orders
sqlx migrate run
sqlx migrate revert
```

### Nomenclatura

| Elemento | Convencao | Exemplo |
|----------|-----------|---------|
| Tabelas | snake_case plural | `orders`, `order_items` |
| Colunas | snake_case | `customer_name` |
| PKs | `id` | `id UUID PRIMARY KEY` |
| FKs | `<tabela>_id` | `tenant_id`, `order_id` |
| Timestamps | `_at` | `created_at`, `delivered_at` |
| Booleans | `is_` ou `has_` | `is_active`, `has_paid` |

### Isolamento Multi-Tenant

```rust
// SEMPRE filtrar por tenant_id
pub async fn find_by_id(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Order>> {
    sqlx::query_as!(
        Order,
        "SELECT * FROM orders WHERE id = $1 AND tenant_id = $2",
        id,
        tenant_id  // OBRIGATORIO
    )
    .fetch_optional(&self.pool)
    .await
}
```

---

## 8. Build e Deploy

### Desenvolvimento

```bash
# Web (SSR + WASM)
dx serve

# Com hot-reload de Rust (Dioxus 0.7)
dx serve --hot-reload

# Android
dx serve --platform android

# iOS
dx serve --platform ios

# Desktop
dx serve --platform desktop
```

### Build de Producao

```bash
# Web
dx build --release

# Android APK
dx bundle --platform android --release

# iOS IPA
dx bundle --platform ios --release

# Desktop
dx bundle --platform desktop --release
```

### Docker

```bash
# Build
docker build -t menudigital ./frontend

# Run
docker-compose up -d
```

---

## 9. Code Review

### Checklist

#### Server Functions
- [ ] Autenticacao verificada
- [ ] Inputs validados
- [ ] Tenant isolation enforced
- [ ] Erros mapeados corretamente

#### Componentes
- [ ] Props tipados
- [ ] Loading states
- [ ] Error handling
- [ ] Touch targets >= 44px

#### Geral
- [ ] `cargo clippy` passa
- [ ] `cargo fmt` aplicado
- [ ] Testes passam
- [ ] Sem `unwrap()` em producao

### Regras de Merge

1. **1 aprovacao** obrigatoria
2. **CI deve passar** - Build, lint, testes
3. **Sem conflitos**
4. **Squash commits** - 1 commit por feature

---

## 10. MCP (Model Context Protocol)

### Configuracao (.mcp.json)

```json
{
  "mcpServers": {
    "postgres": {
      "command": "uvx",
      "args": ["postgres-mcp", "--access-mode=unrestricted"],
      "env": {
        "DATABASE_URI": "postgresql://menudigital:menudigital@localhost:5432/menudigital_dev"
      }
    },
    "rust-docs": {
      "command": "npx",
      "args": ["-y", "docs-rs-mcp"]
    }
  }
}
```

### Uso

| Servidor | Uso |
|----------|-----|
| **postgres** | Queries, schema, dados dev |
| **rust-docs** | Docs de dioxus, axum, sqlx |

---

## Links Uteis

- [PRD - Product Requirements](./PRD.md)
- [Arquitetura](./ARCHITECTURE.md)
- [Status do Projeto](./STATUS.md)
- [Regras de Testes](../backend/tests/TESTING_GUIDELINES.md)
- [Dioxus 0.7 Docs](https://dioxuslabs.com/learn/0.7/)
- [Dioxus Server Functions](https://dioxuslabs.com/learn/0.7/essentials/fullstack/server_functions)
