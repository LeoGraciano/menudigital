# Status do Projeto - Menu Digital

**Atualizado em:** 07/01/2026

---

## Visao Geral

| Camada | Tecnologia | Status |
|--------|------------|--------|
| **Aplicacao Fullstack** | Dioxus 0.7 Fullstack | EM DESENVOLVIMENTO AVANCADO |
| **Frontend Mobile** | Dioxus 0.7 Mobile | PLANEJADO |
| **Banco de Dados** | PostgreSQL 16+ | COMPLETO |

> **IMPORTANTE - Arquitetura Unificada (Janeiro 2026)**
>
> O projeto foi refatorado para usar **Dioxus Fullstack** como unico servidor.
> Nao existe mais backend Axum separado - tudo roda no Dioxus:
> - Server Functions acessam o banco diretamente via sqlx
> - SSR para paginas publicas (SEO)
> - KDS real-time via Server Functions com broadcast interno

---

## Arquitetura Atual

```
┌─────────────────────────────────────────────────────────────────┐
│                    Dioxus Fullstack Server                       │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    Server Functions                       │   │
│  │  auth.rs, menu.rs, tables.rs, orders.rs, kds.rs          │   │
│  │                                                          │   │
│  │  ┌────────────────────────────────────────────────────┐  │   │
│  │  │  Services (logica de negocio) - 16 arquivos        │  │   │
│  │  │  auth_service, order_service, tab_service, etc.    │  │   │
│  │  └────────────────────────────────────────────────────┘  │   │
│  │  ┌────────────────────────────────────────────────────┐  │   │
│  │  │  Repositories (acesso ao banco) - 16 arquivos      │  │   │
│  │  │  user_repository, table_repository, etc.           │  │   │
│  │  └────────────────────────────────────────────────────┘  │   │
│  └──────────────────────────────────────────────────────────┘   │
│                              │                                   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    Middleware Layer                       │   │
│  │  - AuthUser (autenticacao via JWT)                       │   │
│  │  - Permissions (RBAC por role)                           │   │
│  │  - TenantContext (isolamento multi-tenant)               │   │
│  └──────────────────────────────────────────────────────────┘   │
│                              │                                   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    SSR Engine                             │   │
│  │  - Cardapio publico (SEO)                                │   │
│  │  - Backoffice (WASM + Hydration)                         │   │
│  └──────────────────────────────────────────────────────────┘   │
│                              │                                   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                 KDS Real-time (Broadcast)                 │   │
│  │  - Server Functions com tokio::broadcast                 │   │
│  │  - Eventos por unit_id                                   │   │
│  └──────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
                     ┌─────────────────┐
                     │   PostgreSQL    │
                     └─────────────────┘
```

---

## Estrutura do Codigo Server-Side

### Modulos Implementados

| Modulo | Arquivos | Descricao | Status |
|--------|----------|-----------|--------|
| **config** | 1 | Configuracao (JWT, DB, env vars) | ✅ COMPLETO |
| **middleware** | 4 | Auth, Permissions, Tenant, Idempotency | ✅ COMPLETO |
| **models** | 17 | DTOs e entidades de dominio | ✅ COMPLETO |
| **repositories** | 16 | Data Access Layer (sqlx) | ✅ COMPLETO |
| **services** | 16 | Business Logic Layer | ✅ COMPLETO |
| **functions** | 5 | Server Functions (auth, menu, tables, orders, kds) | ✅ COMPLETO |
| **session** | 1 | Session types e helpers | ✅ COMPLETO |
| **db.rs** | 1 | Pool de conexoes PostgreSQL | ✅ COMPLETO |
| **error.rs** | 1 | Tratamento de erros (AppError) | ✅ COMPLETO |

**Total: ~60 arquivos server-side implementados**

### Server Functions (`functions/`)
- `auth.rs`: Login, Logout, GetCurrentUser, RefreshToken, ChangePassword, GetSessionUserInfo
- `menu.rs`: GetTenantBySlug, GetPublicCategories, GetPublicMenuItems, GetPublicMenuItem, SearchPublicMenuItems
- `tables.rs`: GetTables, GetTable, OpenTableSession, CloseTableSession, FreeTable, GetTableTab, GetTablesSummary
- `orders.rs`: GetTabOrders, GetActiveOrders, GetOrder, CreateOrder, UpdateOrderStatus, GetTabOrdersSummary, GetOrdersSummary
- `kds.rs`: SubscribeKds, GetKdsOrders, KdsStartPrep, KdsMarkReady, KdsMarkDelivered, KdsBackToPrep, KdsMarkItemReady

### Services (`services/`) - 16 arquivos
- auth_service, jwt_service, order_service, tab_service
- table_service, table_session_service, menu_item_service
- category_service, tag_service, area_service
- tenant_service, unit_service, user_service
- persona_service, invite_service, qr_code_service, validation

### Repositories (`repositories/`) - 16 arquivos
- user_repository, table_repository, table_session_repository
- order_repository, order_item_repository, tab_repository
- menu_item_repository, category_repository, tag_repository
- area_repository, tenant_repository, tenant_persona_repository
- unit_repository, qr_code_repository, user_invite_repository, user_persona_repository

### Models (`models/`) - 17 arquivos
- user, tenant, tenant_config, tenant_persona, unit
- table, table_session, tab, order, order_item
- menu_item, category, tag, area, qr_code
- user_invite, user_persona

---

## Frontend Dioxus - EM DESENVOLVIMENTO AVANCADO

### Fase 0-2: Setup - COMPLETO ✅
- [x] Estrutura de projeto Dioxus Fullstack
- [x] Tailwind CSS configurado
- [x] Router e componentes base

### Fase 3: Autenticacao - COMPLETO ✅
- [x] Server Functions: login/logout
- [x] AuthStore com JWT
- [x] Pagina Login
- [x] AuthGuard component

### Fase 4: Cardapio Publico (SSR) - COMPLETO ✅
- [x] Server Functions para menu publico
- [x] Pagina PublicMenu com SSR
- [x] Componentes: CategoryList, MenuItemCard, SearchOverlay

### Fase 5: Painel Garcom - COMPLETO ✅
- [x] TableMap, TableCard, TableStatusBadge
- [x] OrderCard, OrderItem, OrderStatusBadge
- [x] Server Functions: tables.rs, orders.rs

### Fase 6: Unificacao Backend/Frontend - COMPLETO ✅
- [x] Models, repositories, services integrados
- [x] Middleware layer completo

### Fase 7: KDS Real-time - COMPLETO ✅
- [x] Server Functions com broadcast (kds.rs)
- [x] Pagina KDS criada
- [x] Eventos: OrderNew, OrderStatusChanged, ItemStatusChanged

### Fase 8: Caixa - MODO CONFERÊNCIA COMPLETO ✅
- [x] Pagina Cashier refatorada
- [x] Server Functions: get_cashier_tabs, confirm_external_payment, reopen_tab, request_payment
- [x] Lista de comandas com filtros (aguardando, abertas, pagas)
- [x] Modal de confirmação de pagamento externo
- [x] Seleção opcional de forma de pagamento (estatísticas)
- [x] Reabrir comanda (até 30 min)
- [x] Fechamento automático de sessão/mesa
- [ ] Modo Completo (processamento interno de pagamentos) - Fase 2

### Fase 9: Admin - PARCIAL
- [x] Pagina Admin criada
- [ ] CRUD menu items
- [ ] CRUD categorias

### Fase 10: Mobile - PENDENTE
- [ ] Build Android/iOS

---

## Seguranca Implementada

| Recurso | Status |
|---------|--------|
| JWT com expiracao por role | ✅ |
| Password hashing (Argon2) | ✅ |
| JWT_SECRET validado (min 32 bytes) | ✅ |
| RBAC com hierarquia de roles | ✅ |
| Isolamento multi-tenant | ✅ |
| SQL Injection Prevention | ✅ |
| Panics removidos (.expect/.unwrap) | ✅ |

---

## Testes

| Categoria | Quantidade | Status |
|-----------|------------|--------|
| **Total de Testes** | 146 | ✅ PASSANDO |
| Shared Models | 47 | ✅ OK |
| JWT Service | 23 | ✅ OK |
| Auth Service | 10 | ✅ OK |
| Permissions | 37 | ✅ OK |
| Idempotency | 11 | ✅ OK |
| Config | 10 | ✅ OK |
| Outros | 8 | ✅ OK |

---

## Comandos Uteis

```bash
# Desenvolvimento
dx serve                            # Hot reload

# Qualidade
cargo fmt                           # Formatar
cargo clippy                        # Lint
cargo test                          # Testes (146 passando)

# Build
dx build --release --platform fullstack
```

---

## Documentacao

| Documento | Status |
|-----------|--------|
| PRD.md | ✅ OK |
| ARCHITECTURE.md | ✅ OK |
| DEVELOPMENT_GUIDELINES.md | ✅ OK |
| STATUS.md | ✅ OK |
| REFACTORING_PLAN.md | ✅ OK |
| flows/sessions-tabs-orders.md | ✅ OK |

---

## Proximos Passos

1. **Caixa Modo Completo**: Processamento interno de pagamentos (Fase 2)
2. **Admin**: CRUDs de menu, categorias, usuarios
3. **Mobile**: Builds Android/iOS
4. **Relatórios**: Dashboard com métricas de vendas
