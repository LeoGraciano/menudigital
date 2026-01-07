# Arquitetura do Sistema - Menu Digital

**Versao:** 1.0
**Data:** 31/12/2024
**Status:** Em Desenvolvimento

---

## 1. Visao Geral

O Menu Digital utiliza uma arquitetura **100% Rust** com Dioxus 0.7 Fullstack, permitindo:

- Compartilhamento de tipos entre backend e frontend
- Binario unico para deploy
- SSR para paginas publicas (SEO + performance)
- Server Functions para comunicacao type-safe
- API REST para apps mobile e integracoes

---

## 2. Diagrama de Arquitetura

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              CLIENTES                                        │
├──────────────────────┬──────────────────────┬───────────────────────────────┤
│                      │                      │                               │
│   ┌──────────────┐   │   ┌──────────────┐   │   ┌──────────────┐           │
│   │  Browser     │   │   │  App Android │   │   │  App iOS     │           │
│   │  (Cliente)   │   │   │  (Func.)     │   │   │  (Func.)     │           │
│   └──────┬───────┘   │   └──────┬───────┘   │   └──────┬───────┘           │
│          │           │          │           │          │                    │
│          │ SSR       │          │ REST      │          │ REST               │
│          │           │          │           │          │                    │
│   ┌──────────────┐   │   ┌──────────────────┴──────────┴───────┐           │
│   │  Browser     │   │   │                                      │           │
│   │  (Backoffice)│   │   │          Dioxus Mobile               │           │
│   └──────┬───────┘   │   │          (WASM nativo)               │           │
│          │           │   │                                      │           │
│          │ Server    │   └──────────────────────────────────────┘           │
│          │ Functions │                                                       │
└──────────┼───────────┴──────────────────────────────────────────────────────┘
           │
           ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                        DIOXUS FULLSTACK SERVER                               │
│                                                                              │
│  ┌────────────────────────────────────────────────────────────────────────┐ │
│  │                         ROUTER (Axum)                                   │ │
│  └────────────────────────────────────────────────────────────────────────┘ │
│           │                    │                    │                        │
│           ▼                    ▼                    ▼                        │
│  ┌─────────────────┐  ┌─────────────────┐  ┌─────────────────┐             │
│  │   SSR Engine    │  │ Server Functions│  │   API REST      │             │
│  │                 │  │                 │  │                 │             │
│  │ - Cardapio      │  │ - Auth          │  │ - /api/auth/*   │             │
│  │ - Meta tags     │  │ - Menu          │  │ - /api/menu/*   │             │
│  │ - Hydration     │  │ - Orders        │  │ - /api/orders/* │             │
│  │                 │  │ - KDS           │  │ - /api/kds/*    │             │
│  └─────────────────┘  └─────────────────┘  └─────────────────┘             │
│           │                    │                    │                        │
│           └────────────────────┼────────────────────┘                        │
│                                ▼                                             │
│  ┌────────────────────────────────────────────────────────────────────────┐ │
│  │                        WebSocket Hub                                    │ │
│  │                   (KDS real-time por unit_id)                          │ │
│  └────────────────────────────────────────────────────────────────────────┘ │
│                                │                                             │
│                                ▼                                             │
│  ┌────────────────────────────────────────────────────────────────────────┐ │
│  │                     Business Logic Layer                                │ │
│  │              (Services, Repositories, Domain Events)                   │ │
│  └────────────────────────────────────────────────────────────────────────┘ │
│                                │                                             │
└────────────────────────────────┼─────────────────────────────────────────────┘
                                 │
                                 ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                           PostgreSQL 16                                      │
│                                                                              │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌─────────────┐           │
│  │   Tenants   │ │    Units    │ │    Users    │ │   Tables    │           │
│  └─────────────┘ └─────────────┘ └─────────────┘ └─────────────┘           │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌─────────────┐           │
│  │  Sessions   │ │    Tabs     │ │   Orders    │ │     KDS     │           │
│  └─────────────┘ └─────────────┘ └─────────────┘ └─────────────┘           │
│                                                                              │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## 3. Estrategias de Renderizacao

### 3.1 SSR (Server-Side Rendering)

**Uso:** Cardapio publico (cliente)

**Beneficios:**
- SEO otimizado (meta tags, conteudo indexavel)
- Performance (First Contentful Paint < 1.5s)
- Funciona sem JavaScript (graceful degradation)

**Fluxo:**
```
┌──────────┐      ┌──────────────┐      ┌──────────────┐      ┌──────────┐
│  Cliente │ ──── │   Browser    │ ──── │    Server    │ ──── │    DB    │
│  (User)  │      │              │      │   (Dioxus)   │      │          │
└──────────┘      └──────────────┘      └──────────────┘      └──────────┘
     │                   │                     │                    │
     │  GET /menu/slug   │                     │                    │
     │ ─────────────────>│                     │                    │
     │                   │   GET /menu/slug    │                    │
     │                   │ ───────────────────>│                    │
     │                   │                     │   Query menu_items │
     │                   │                     │ ──────────────────>│
     │                   │                     │                    │
     │                   │                     │   Return items     │
     │                   │                     │ <──────────────────│
     │                   │                     │                    │
     │                   │   HTML Completo     │                    │
     │                   │   (pre-renderizado) │                    │
     │                   │ <───────────────────│                    │
     │                   │                     │                    │
     │   Pagina pronta   │                     │                    │
     │ <─────────────────│                     │                    │
     │                   │                     │                    │
     │                   │   Hydration (WASM)  │                    │
     │                   │ <───────────────────│                    │
     │                   │                     │                    │
     │   Interatividade  │                     │                    │
     │ <─────────────────│                     │                    │
```

**Codigo:**
```rust
// src/pages/public/menu.rs
#[component]
pub fn PublicMenu(tenant_slug: String) -> Element {
    // use_server_future garante SSR
    let menu = use_server_future(move || {
        let slug = tenant_slug.clone();
        async move { get_menu_by_tenant(slug).await }
    })?;

    match menu.value().read().as_ref() {
        Some(Ok(items)) => rsx! {
            // Meta tags para SEO
            Head {
                Title { "{items.tenant_name} - Cardapio" }
                Meta { name: "description", content: "Veja nosso cardapio..." }
            }
            // Conteudo
            div { class: "container mx-auto",
                for item in items {
                    MenuItemCard { item: item.clone() }
                }
            }
        },
        Some(Err(e)) => rsx! { ErrorPage { error: e.to_string() } },
        None => rsx! { LoadingSkeleton {} },
    }
}
```

### 3.2 Server Functions (RPC Type-Safe)

**Uso:** Backoffice web (garcom, caixa, admin, KDS)

**Beneficios:**
- Type-safe entre frontend e backend
- Sem necessidade de definir endpoints manualmente
- Serialização automatica
- Validacao em tempo de compilacao

**Fluxo:**
```
┌──────────────┐                    ┌──────────────┐                ┌──────────┐
│   Browser    │                    │    Server    │                │    DB    │
│   (WASM)     │                    │   (Dioxus)   │                │          │
└──────────────┘                    └──────────────┘                └──────────┘
       │                                   │                              │
       │  create_order(tab_id, items)      │                              │
       │ ─────────────────────────────────>│                              │
       │                                   │                              │
       │                                   │   INSERT orders, items       │
       │                                   │ ────────────────────────────>│
       │                                   │                              │
       │                                   │   Return order               │
       │                                   │ <────────────────────────────│
       │                                   │                              │
       │   Result<OrderResponse>           │                              │
       │ <─────────────────────────────────│                              │
       │                                   │                              │
       │   UI atualiza com Signal          │                              │
       │                                   │                              │
```

**Codigo:**
```rust
// src/server/functions/orders.rs
#[server(CreateOrder)]
pub async fn create_order(
    tab_id: String,
    items: Vec<CreateOrderItemInput>,
) -> Result<OrderResponse, ServerFnError> {
    // Acesso ao estado do servidor
    let state = extract::<State<AppState>>().await?;
    let user = extract_authenticated_user().await?;

    // Validacoes
    if items.is_empty() {
        return Err(ServerFnError::new("Pedido deve ter ao menos 1 item"));
    }

    // Logica de negocio
    let order = state.order_service
        .create_order(tab_id, items, user.id)
        .await?;

    // Emitir evento WebSocket
    state.kds_hub
        .broadcast_new_order(&order)
        .await;

    Ok(order)
}

// src/pages/orders/new_order.rs
#[component]
fn NewOrderPage(tab_id: String) -> Element {
    let mut items = use_signal(Vec::new);

    let submit = move |_| async move {
        // Chamada type-safe - sem endpoint manual!
        match create_order(tab_id.clone(), items()).await {
            Ok(order) => {
                navigator().push(Route::OrderDetail { id: order.id });
            }
            Err(e) => {
                show_toast_error(e.to_string());
            }
        }
    };

    rsx! {
        // UI do formulario...
    }
}
```

### 3.3 API REST

**Uso:** Apps mobile (Dioxus Mobile) e integracoes externas

**Beneficios:**
- Padrao universal
- Suporte offline-first no mobile
- Integracoes com sistemas terceiros

**Fluxo:**
```
┌──────────────┐                    ┌──────────────┐                ┌──────────┐
│  App Mobile  │                    │    Server    │                │    DB    │
│   (Dioxus)   │                    │   (Axum)     │                │          │
└──────────────┘                    └──────────────┘                └──────────┘
       │                                   │                              │
       │  POST /api/tabs/:id/orders        │                              │
       │  Authorization: Bearer <token>    │                              │
       │  Body: { items: [...] }           │                              │
       │ ─────────────────────────────────>│                              │
       │                                   │                              │
       │                                   │   Validate JWT               │
       │                                   │   INSERT orders              │
       │                                   │ ────────────────────────────>│
       │                                   │                              │
       │                                   │   Return order               │
       │                                   │ <────────────────────────────│
       │                                   │                              │
       │   200 OK                          │                              │
       │   { order: {...} }                │                              │
       │ <─────────────────────────────────│                              │
       │                                   │                              │
       │   Atualiza cache local            │                              │
       │                                   │                              │
```

**Codigo:**
```rust
// src/server/api/routes.rs
pub fn api_routes(state: AppState) -> Router {
    Router::new()
        // Auth
        .route("/api/auth/login", post(login_handler))
        .route("/api/auth/refresh", post(refresh_handler))

        // Orders
        .route("/api/tabs/:tab_id/orders", post(create_order_handler))
        .route("/api/orders/:id", get(get_order_handler))
        .route("/api/orders/:id/status", patch(update_order_status))

        // KDS
        .route("/api/kds/stations/:id/orders", get(list_kds_orders))
        .route("/api/kds/orders/:id/status", patch(update_kds_status))

        // Middleware de autenticacao
        .layer(middleware::from_fn_with_state(state.clone(), auth_middleware))
        .with_state(state)
}

// Handler REST tradicional
async fn create_order_handler(
    State(state): State<AppState>,
    Path(tab_id): Path<Uuid>,
    AuthUser(user): AuthUser,
    Json(input): Json<CreateOrderRequest>,
) -> Result<Json<OrderResponse>, ApiError> {
    let order = state.order_service
        .create_order(tab_id, input.items, user.id)
        .await?;

    Ok(Json(order))
}
```

---

## 4. Fluxo KDS Real-Time

```
┌──────────────────────────────────────────────────────────────────────────────┐
│                                KDS HUB                                        │
│                         (WebSocket por unit_id)                              │
└──────────────────────────────────────────────────────────────────────────────┘
                                    │
        ┌───────────────────────────┼───────────────────────────┐
        │                           │                           │
        ▼                           ▼                           ▼
┌───────────────┐           ┌───────────────┐           ┌───────────────┐
│  Cozinha      │           │     Bar       │           │   Expedicao   │
│  (kitchen)    │           │    (bar)      │           │  (expedition) │
│               │           │               │           │               │
│ ┌───────────┐ │           │ ┌───────────┐ │           │ ┌───────────┐ │
│ │ Mesa 05   │ │           │ │ Mesa 05   │ │           │ │ Mesa 05   │ │
│ │ ────────  │ │           │ │ ────────  │ │           │ │ ────────  │ │
│ │ File mig. │ │           │ │ Caipirinha│ │           │ │ File (ok) │ │
│ │ Arroz     │ │           │ │ Cerveja   │ │           │ │ Caip (ok) │ │
│ │ Timer: 5m │ │           │ │ Timer: 2m │ │           │ │ Cerveja   │ │
│ └───────────┘ │           │ └───────────┘ │           │ └───────────┘ │
│               │           │               │           │               │
│ ┌───────────┐ │           │               │           │               │
│ │ Mesa 08   │ │           │               │           │               │
│ │ ────────  │ │           │               │           │               │
│ │ Picanha   │ │           │               │           │               │
│ │ Timer: 12m│ │           │               │           │               │
│ │ [WARNING] │ │           │               │           │               │
│ └───────────┘ │           │               │           │               │
└───────────────┘           └───────────────┘           └───────────────┘

Eventos WebSocket:
─────────────────
→ server_event::NewOrder { order_id, items, table, destination }
→ server_event::OrderUpdated { order_id, status, items_changed }
→ server_event::ItemStatusChanged { item_id, status }
← client_event::UpdateItemStatus { item_id, new_status }
← client_event::UpdateOrderStatus { order_id, new_status }
```

### Fluxo de Status

```
                    PEDIDO
                      │
                      ▼
               ┌──────────────┐
               │   pending    │  Pedido criado
               └──────┬───────┘
                      │ Garcom confirma
                      ▼
               ┌──────────────┐
               │  confirmed   │  Entrou na fila KDS
               └──────┬───────┘
                      │ Cozinha inicia
                      ▼
               ┌──────────────┐
               │  preparing   │  Em preparo
               └──────┬───────┘
                      │ Cozinha finaliza
                      ▼
               ┌──────────────┐
               │    ready     │  Pronto para entrega
               └──────┬───────┘
                      │ Cumim entrega
                      ▼
               ┌──────────────┐
               │  delivered   │  Entregue ao cliente
               └──────────────┘

Transicao reversa permitida:
ready -> preparing (item retornou para preparo)
```

---

## 5. Estrutura do Projeto

```
menudigital/
│
├── Cargo.toml                    # Workspace Rust
│
├── shared/                       # Crate: Tipos compartilhados
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── models/
│       │   ├── mod.rs
│       │   ├── user.rs           # UserRole, UserResponse
│       │   ├── order.rs          # OrderStatus, OrderResponse
│       │   ├── menu_item.rs      # MenuItem, ItemDestination
│       │   ├── table.rs          # TableStatus, TableResponse
│       │   ├── tab.rs            # TabStatus, TabType
│       │   ├── session.rs        # SessionStatus
│       │   └── kds.rs            # TimeStatus, KdsOrderResponse
│       └── websocket/
│           ├── mod.rs
│           └── events.rs         # KdsServerEvent, KdsClientEvent
│
├── frontend/                     # Crate: Dioxus Fullstack
│   ├── Cargo.toml
│   ├── Dioxus.toml
│   ├── assets/
│   │   ├── tailwind.css
│   │   └── images/
│   └── src/
│       ├── main.rs               # Entry point
│       ├── app.rs                # App component
│       ├── router.rs             # Rotas tipadas
│       │
│       ├── server/               # Codigo server-only (74 arquivos)
│       │   ├── mod.rs            # Modulo principal
│       │   ├── db.rs             # Pool de conexoes PostgreSQL
│       │   ├── error.rs          # AppError, AppResult
│       │   │
│       │   ├── config/           # Configuracao
│       │   │   └── mod.rs        # Config, JwtExpirationConfig
│       │   │
│       │   ├── middleware/       # Middleware layer
│       │   │   ├── mod.rs
│       │   │   ├── auth.rs       # AuthUser extractor, JWT verification
│       │   │   ├── permissions.rs # RBAC (15+ metodos)
│       │   │   ├── tenant.rs     # TenantContext
│       │   │   └── idempotency.rs # Protecao anti-duplicatas
│       │   │
│       │   ├── models/           # DTOs e entidades (22 arquivos)
│       │   │   ├── mod.rs
│       │   │   ├── user.rs       # User, LoginRequest
│       │   │   ├── order.rs      # Order, OrderFilter
│       │   │   ├── table.rs      # Table, TableFilters
│       │   │   ├── tab.rs        # Tab, TabFilter
│       │   │   └── ...           # 18+ outros models
│       │   │
│       │   ├── repositories/     # Data Access Layer (20 arquivos)
│       │   │   ├── mod.rs
│       │   │   ├── user_repository.rs
│       │   │   ├── order_repository.rs
│       │   │   ├── table_repository.rs
│       │   │   └── ...           # 17+ outros repos
│       │   │
│       │   ├── services/         # Business Logic Layer (18 arquivos)
│       │   │   ├── mod.rs
│       │   │   ├── auth_service.rs   # Login, password (Argon2)
│       │   │   ├── jwt_service.rs    # Token management
│       │   │   ├── order_service.rs
│       │   │   ├── kds_service.rs
│       │   │   └── ...               # 14+ outros services
│       │   │
│       │   ├── websocket/        # KDS real-time
│       │   │   ├── mod.rs
│       │   │   ├── events.rs     # KdsServerEvent, KdsClientEvent
│       │   │   ├── kds_hub.rs    # Gerenciamento de conexoes
│       │   │   └── handler.rs    # WebSocket upgrade/processing
│       │   │
│       │   └── functions/        # Server Functions (RPC)
│       │       ├── mod.rs
│       │       ├── auth.rs       # Login, Logout, RefreshToken
│       │       ├── menu.rs       # GetPublicCategories, GetPublicMenuItems
│       │       ├── tables.rs     # GetTables, OpenTableSession
│       │       └── orders.rs     # GetTabOrders, CreateOrder
│       │
│       ├── stores/               # State management (Signals)
│       │   ├── mod.rs
│       │   ├── auth.rs
│       │   ├── menu.rs
│       │   ├── orders.rs
│       │   └── kds.rs
│       │
│       ├── hooks/                # Custom hooks
│       │   ├── mod.rs
│       │   ├── use_auth.rs
│       │   └── use_websocket.rs
│       │
│       ├── components/           # Componentes reutilizaveis
│       │   ├── mod.rs
│       │   ├── ui/               # Design system
│       │   │   ├── button.rs
│       │   │   ├── card.rs
│       │   │   ├── badge.rs
│       │   │   ├── modal.rs
│       │   │   └── skeleton.rs
│       │   ├── layout/           # Layouts
│       │   │   ├── header.rs
│       │   │   ├── sidebar.rs
│       │   │   └── authenticated_layout.rs
│       │   ├── menu/             # Componentes de cardapio
│       │   ├── orders/           # Componentes de pedidos
│       │   └── kds/              # Componentes KDS
│       │
│       └── pages/                # Paginas/Views
│           ├── mod.rs
│           ├── public/           # SSR - Cardapio cliente
│           │   └── menu.rs
│           ├── auth/
│           │   └── login.rs
│           ├── dashboard/
│           ├── tables/
│           ├── orders/
│           ├── kds/
│           └── admin/
│
├── backend/                      # Crate: Backend legado (referencia)
│   └── ...
│
├── _archive/                     # Codigo antigo (consulta)
│   └── frontend-nextjs/
│
└── docs/
    ├── PRD.md
    ├── ARCHITECTURE.md           # Este documento
    ├── DEVELOPMENT_GUIDELINES.md
    ├── STATUS.md
    └── ...
```

---

## 6. Fluxo de Autenticacao

```
┌───────────────────────────────────────────────────────────────────────────────┐
│                            FLUXO DE LOGIN                                      │
└───────────────────────────────────────────────────────────────────────────────┘

┌──────────────┐                    ┌──────────────┐                ┌──────────┐
│   Cliente    │                    │    Server    │                │    DB    │
└──────────────┘                    └──────────────┘                └──────────┘
       │                                   │                              │
       │  POST /api/auth/login             │                              │
       │  { email, password }              │                              │
       │ ─────────────────────────────────>│                              │
       │                                   │                              │
       │                                   │   Verify credentials         │
       │                                   │ ────────────────────────────>│
       │                                   │                              │
       │                                   │   User found, valid pass     │
       │                                   │ <────────────────────────────│
       │                                   │                              │
       │   200 OK                          │                              │
       │   Set-Cookie: auth_token=<JWT>    │                              │
       │   { user: {...} }                 │                              │
       │ <─────────────────────────────────│                              │
       │                                   │                              │

┌───────────────────────────────────────────────────────────────────────────────┐
│                         FLUXO DE REQUISICAO AUTENTICADA                        │
└───────────────────────────────────────────────────────────────────────────────┘

┌──────────────┐                    ┌──────────────┐                ┌──────────┐
│   Cliente    │                    │    Server    │                │    DB    │
└──────────────┘                    └──────────────┘                └──────────┘
       │                                   │                              │
       │  GET /api/orders                  │                              │
       │  Cookie: auth_token=<JWT>         │                              │
       │ ─────────────────────────────────>│                              │
       │                                   │                              │
       │                                   │   Validate JWT               │
       │                                   │   Extract user_id, tenant_id │
       │                                   │                              │
       │                                   │   Query with tenant scope    │
       │                                   │ ────────────────────────────>│
       │                                   │                              │
       │                                   │   Return orders              │
       │                                   │ <────────────────────────────│
       │                                   │                              │
       │   200 OK                          │                              │
       │   { orders: [...] }               │                              │
       │ <─────────────────────────────────│                              │
```

### JWT Claims

```rust
#[derive(Debug, Serialize, Deserialize)]
pub struct JwtClaims {
    pub sub: Uuid,           // user_id
    pub tenant_id: Uuid,
    pub unit_id: Option<Uuid>,
    pub role: UserRole,
    pub exp: i64,            // Expiration timestamp
    pub iat: i64,            // Issued at
}
```

---

## 7. Multi-Tenancy

### Isolamento de Dados

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                          ISOLAMENTO POR TENANT                               │
└─────────────────────────────────────────────────────────────────────────────┘

Toda query inclui tenant_id no escopo:

SELECT * FROM orders
WHERE tenant_id = $1           -- Do JWT
  AND unit_id = $2             -- Do JWT ou parametro
  AND deleted_at IS NULL;

┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
│  Tenant A       │     │  Tenant B       │     │  Tenant C       │
│  (Bar do Ze)    │     │  (Restaurante)  │     │  (Pub)          │
├─────────────────┤     ├─────────────────┤     ├─────────────────┤
│ Unit 1 (Centro) │     │ Unit 1 (Matriz) │     │ Unit 1 (Unica)  │
│ Unit 2 (Praia)  │     │ Unit 2 (Filial) │     │                 │
├─────────────────┤     ├─────────────────┤     ├─────────────────┤
│ Users           │     │ Users           │     │ Users           │
│ Tables          │     │ Tables          │     │ Tables          │
│ Orders          │     │ Orders          │     │ Orders          │
│ ...             │     │ ...             │     │ ...             │
└─────────────────┘     └─────────────────┘     └─────────────────┘

        │                       │                       │
        └───────────────────────┴───────────────────────┘
                                │
                    ┌───────────────────────┐
                    │     PostgreSQL        │
                    │   (Banco Unico)       │
                    │                       │
                    │  Isolamento por       │
                    │  tenant_id em todas   │
                    │  as tabelas           │
                    └───────────────────────┘
```

### Hierarquia de Roles

```
                    ┌─────────────────┐
                    │  Super Admin    │  Acesso total (plataforma)
                    └────────┬────────┘
                             │
                    ┌────────▼────────┐
                    │  Tenant Admin   │  Acesso ao tenant
                    └────────┬────────┘
                             │
          ┌──────────────────┼──────────────────┐
          │                  │                  │
┌─────────▼─────────┐ ┌──────▼──────┐ ┌─────────▼─────────┐
│     Manager       │ │   Cashier   │ │      Staff        │
│   (Gerente)       │ │   (Caixa)   │ │    (Garcom)       │
└───────────────────┘ └─────────────┘ └───────────────────┘
```

---

## 8. Deploy

### Binario Unico

O Dioxus Fullstack gera um unico binario que serve:
- Frontend (SSR + hydration)
- Server Functions
- API REST
- WebSocket

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              DEPLOY                                          │
└─────────────────────────────────────────────────────────────────────────────┘

                    ┌─────────────────────────┐
                    │      Docker Image       │
                    │                         │
                    │  ┌───────────────────┐  │
                    │  │   menudigital     │  │  <- Binario Rust
                    │  │   (executable)    │  │
                    │  └───────────────────┘  │
                    │                         │
                    │  ┌───────────────────┐  │
                    │  │   public/         │  │  <- Assets estaticos
                    │  │   ├── assets/     │  │
                    │  │   └── wasm/       │  │
                    │  └───────────────────┘  │
                    │                         │
                    └───────────┬─────────────┘
                                │
                                ▼
                    ┌─────────────────────────┐
                    │      Docker Compose     │
                    │                         │
                    │  ┌───────────────────┐  │
                    │  │   menudigital     │  │ :8080
                    │  │   (fullstack)     │  │
                    │  └───────────────────┘  │
                    │           │             │
                    │  ┌───────────────────┐  │
                    │  │    PostgreSQL     │  │ :5432
                    │  └───────────────────┘  │
                    │                         │
                    └─────────────────────────┘

Comandos:
─────────
# Desenvolvimento
dx serve

# Build producao
dx build --release

# Docker
docker build -t menudigital .
docker-compose up -d
```

---

## 9. Consideracoes de Performance

### SSR (Cardapio Publico)

| Metrica | Target | Estrategia |
|---------|--------|------------|
| FCP (First Contentful Paint) | < 1.5s | SSR completo |
| LCP (Largest Contentful Paint) | < 2.5s | Lazy load imagens |
| TTI (Time to Interactive) | < 3s | Hydration otimizado |
| CLS (Cumulative Layout Shift) | < 0.1 | Skeleton loading |

### Backoffice

| Metrica | Target | Estrategia |
|---------|--------|------------|
| Tempo de resposta | < 100ms | Server Functions locais |
| Atualizacao KDS | < 50ms | WebSocket |
| Bundle size | < 500KB | Code splitting |

### Mobile

| Metrica | Target | Estrategia |
|---------|--------|------------|
| Startup time | < 2s | Binario nativo |
| Offline-first | 100% | Cache local |
| Sync time | < 1s | Delta updates |

---

## 10. Seguranca

### Camadas de Protecao

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                           SEGURANCA                                          │
└─────────────────────────────────────────────────────────────────────────────┘

1. Transporte
   └── HTTPS obrigatorio (TLS 1.3)

2. Autenticacao
   └── JWT em HttpOnly Cookie (CSRF protected)
   └── Refresh token rotation
   └── Expiracao curta (15min access, 7d refresh)

3. Autorizacao
   └── RBAC (Role-Based Access Control)
   └── Verificacao em cada endpoint
   └── Tenant isolation

4. Validacao
   └── Input validation (tipos Rust)
   └── Sanitizacao de strings
   └── Rate limiting

5. Banco de dados
   └── Prepared statements (SQLx)
   └── Tenant scope em todas queries
   └── Soft delete (audit trail)
```

---

## 11. Veja Tambem

- [PRD - Product Requirements Document](./PRD.md)
- [Regras de Desenvolvimento](./DEVELOPMENT_GUIDELINES.md)
- [Status do Projeto](./STATUS.md)
- [Fluxos de Sessoes, Comandas e Pedidos](./flows/sessions-tabs-orders.md)
- [Arquitetura KDS](./kds-architecture.md)
- [Dioxus Documentation](https://dioxuslabs.com/learn/0.7/)
