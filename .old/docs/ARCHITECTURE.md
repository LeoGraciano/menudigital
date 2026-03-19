# Arquitetura do Sistema - Menu Digital

**Versao:** 1.2
**Data:** 14/01/2026
**Status:** Em Desenvolvimento Avancado

---

## 1. Visao Geral

O Menu Digital utiliza uma arquitetura **100% Rust** com Dioxus 0.7 Fullstack, permitindo:

- Compartilhamento de tipos entre backend e frontend
- Binario unico para deploy
- SSR para paginas publicas (SEO + performance)
- Server Functions para comunicacao type-safe
- KDS real-time via broadcast channels internos

---

## 2. Diagrama de Arquitetura

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              CLIENTES                                        │
├──────────────────────┬──────────────────────┬───────────────────────────────┤
│                      │                      │                               │
│   ┌──────────────┐   │   ┌──────────────┐   │   ┌──────────────┐           │
│   │  Browser     │   │   │  App Android │   │   │  App iOS     │           │
│   │  (Cliente)   │   │   │  (Futuro)    │   │   │  (Futuro)    │           │
│   └──────┬───────┘   │   └──────┬───────┘   │   └──────┬───────┘           │
│          │           │          │           │          │                    │
│          │ SSR       │          │ Server    │          │ Server             │
│          │           │          │ Functions │          │ Functions          │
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
│  │   SSR Engine    │  │ Server Functions│  │  KDS Broadcast  │             │
│  │                 │  │                 │  │                 │             │
│  │ - Cardapio      │  │ - Auth          │  │ - NewOrder      │             │
│  │ - Meta tags     │  │ - Menu          │  │ - StatusChanged │             │
│  │ - Hydration     │  │ - Orders        │  │ - ItemReady     │             │
│  │                 │  │ - Tables        │  │                 │             │
│  └─────────────────┘  └─────────────────┘  └─────────────────┘             │
│           │                    │                    │                        │
│           └────────────────────┼────────────────────┘                        │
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
│                           PostgreSQL 18+                                     │
│                                                                              │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌─────────────┐           │
│  │   Tenants   │ │    Units    │ │    Users    │ │   Tables    │           │
│  └─────────────┘ └─────────────┘ └─────────────┘ └─────────────┘           │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌─────────────┐           │
│  │  Sessions   │ │    Tabs     │ │   Orders    │ │ Order Items │           │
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
#[server]
pub async fn create_order(
    tab_id: String,
    items: Vec<CreateOrderItemInput>,
) -> Result<OrderResponse, ServerFnError> {
    // Acesso ao estado do servidor
    let pool = get_pool();
    let user = extract_authenticated_user().await?;

    // Validacoes
    if items.is_empty() {
        return Err(ServerFnError::new("Pedido deve ter ao menos 1 item"));
    }

    // Logica de negocio
    let order = OrderService::create_order(&pool, tab_id, items, user.id).await?;

    // Broadcast evento para paineis KDS (via canal interno)
    KdsBroadcast::new_order(&order).await;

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

---

## 4. Arquitetura KDS (Kitchen Display System)

O KDS utiliza **polling com Server Functions** para atualizacoes em tempo real. Esta abordagem foi escolhida por sua simplicidade e robustez.

```
┌──────────────────────────────────────────────────────────────────────────────┐
│                           KDS - POLLING ARCHITECTURE                          │
└──────────────────────────────────────────────────────────────────────────────┘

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
        │                           │                           │
        └───────────────────────────┼───────────────────────────┘
                                    │
                        ┌───────────▼───────────┐
                        │   Server Functions    │
                        │                       │
                        │  get_kds_orders()     │
                        │  update_item_status() │
                        │  update_order_status()│
                        └───────────────────────┘
```

### Fluxo de Atualizacao KDS

```rust
// Componente KDS com polling
#[component]
pub fn KdsPanel(station: KdsStation) -> Element {
    let orders = use_signal(Vec::new);
    
    // Polling a cada 3 segundos
    use_effect(move || {
        spawn(async move {
            loop {
                if let Ok(new_orders) = get_kds_orders(station.id).await {
                    orders.set(new_orders);
                }
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        });
    });
    
    rsx! {
        // Renderizar orders...
    }
}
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
├── src/                          # Dioxus Fullstack (unico binario)
│   ├── main.rs                   # Entry point
│   ├── app.rs                    # App component
│   ├── router.rs                 # Rotas tipadas
│   │
│   ├── server/                   # Codigo server-only
│   │   ├── mod.rs                # Modulo principal
│   │   ├── db.rs                 # Pool de conexoes PostgreSQL
│   │   ├── error.rs              # AppError, AppResult
│   │   │
│   │   ├── config/               # Configuracao
│   │   │   └── mod.rs            # Config, JwtExpirationConfig
│   │   │
│   │   ├── middleware/           # Middleware layer
│   │   │   ├── mod.rs
│   │   │   ├── auth.rs           # AuthUser extractor, JWT verification
│   │   │   ├── permissions.rs    # RBAC (15+ metodos)
│   │   │   ├── tenant.rs         # TenantContext
│   │   │   └── idempotency.rs    # Protecao anti-duplicatas
│   │   │
│   │   ├── models/               # DTOs e entidades (17 arquivos)
│   │   │   ├── mod.rs
│   │   │   ├── user.rs           # User, LoginRequest
│   │   │   ├── order.rs          # Order, OrderFilter
│   │   │   ├── table.rs          # Table, TableFilters
│   │   │   ├── tab.rs            # Tab, TabFilter
│   │   │   ├── kds.rs            # KdsEvent, KdsOrderResponse
│   │   │   └── ...               # outros models
│   │   │
│   │   ├── repositories/         # Data Access Layer (16 arquivos)
│   │   │   ├── mod.rs
│   │   │   ├── user_repository.rs
│   │   │   ├── order_repository.rs
│   │   │   ├── table_repository.rs
│   │   │   └── ...               # outros repos
│   │   │
│   │   ├── services/             # Business Logic Layer (16 arquivos)
│   │   │   ├── mod.rs
│   │   │   ├── auth_service.rs   # Login, password (Argon2)
│   │   │   ├── jwt_service.rs    # Token management
│   │   │   ├── order_service.rs
│   │   │   └── ...               # outros services
│   │   │
│   │   └── functions/            # Server Functions (RPC)
│   │       ├── mod.rs
│   │       ├── auth.rs           # Login, Logout, RefreshToken
│   │       ├── menu.rs           # GetPublicCategories, GetPublicMenuItems
│   │       ├── tables.rs         # GetTables, OpenTableSession
│   │       └── orders.rs         # GetTabOrders, CreateOrder
│   │
│   ├── shared/                   # Tipos compartilhados client/server
│   │   ├── mod.rs
│   │   └── models/               # DTOs publicos
│   │
│   ├── stores/                   # State management (Signals)
│   │   ├── mod.rs
│   │   ├── auth.rs
│   │   ├── menu.rs
│   │   ├── orders.rs
│   │   └── kds.rs
│   │
│   ├── hooks/                    # Custom hooks
│   │   ├── mod.rs
│   │   └── use_auth_guard.rs
│   │
│   ├── components/               # Componentes reutilizaveis
│   │   ├── mod.rs
│   │   ├── ui/                   # Design system
│   │   │   ├── button.rs
│   │   │   ├── card.rs
│   │   │   ├── badge.rs
│   │   │   ├── modal.rs
│   │   │   └── skeleton.rs
│   │   ├── layout/               # Layouts
│   │   │   ├── header.rs
│   │   │   ├── sidebar.rs
│   │   │   └── authenticated_layout.rs
│   │   ├── menu/                 # Componentes de cardapio
│   │   ├── orders/               # Componentes de pedidos
│   │   └── kds/                  # Componentes KDS
│   │
│   └── pages/                    # Paginas/Views
│       ├── mod.rs
│       ├── public/               # SSR - Cardapio cliente
│       │   └── menu.rs
│       ├── auth/
│       │   └── login.rs
│       ├── dashboard/
│       ├── tables/
│       ├── orders/
│       ├── kds/
│       └── admin/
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
       │  login(email, password)           │                              │
       │  (Server Function)                │                              │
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
       │  get_orders()                     │                              │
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
       │   Result<Vec<Order>>              │                              │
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
                    │  Staff Admin    │  Plataforma (sem bypass de tenant)
                    └────────┬────────┘
                             │
                    ┌────────▼────────┐
                    │  Tenant Admin   │  Acesso ao tenant
                    └────────┬────────┘
                             │
          ┌──────────────────┼──────────────────┐
          │                  │                  │
┌─────────▼─────────┐ ┌──────▼──────┐ ┌─────────▼─────────┐
│     Manager       │ │  Employee   │ │   Tenant Staff    │
│   (Gerente)       │ │(Funcionario)│ │  (Suporte Admin)  │
└───────────────────┘ └─────────────┘ └───────────────────┘
```

---

## 8. Deploy

### Binario Unico

O Dioxus Fullstack gera um unico binario que serve:
- Frontend (SSR + hydration)
- Server Functions
- Assets estaticos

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
| Atualizacao KDS | < 3s | Polling interval |
| Bundle size | < 500KB | Code splitting |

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
   └── Verificacao em cada Server Function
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
- [Dioxus Documentation](https://dioxuslabs.com/learn/0.7/)
