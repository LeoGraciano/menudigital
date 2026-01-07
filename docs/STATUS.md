# Status do Projeto - Menu Digital

**Atualizado em:** 05/01/2026

---

## Visao Geral

| Camada | Tecnologia | Status |
|--------|------------|--------|
| **Aplicacao Fullstack** | Dioxus 0.7 Fullstack | EM DESENVOLVIMENTO AVANCADO |
| **Frontend Mobile** | Dioxus 0.7 Mobile | PLANEJADO |
| **Banco de Dados** | PostgreSQL 18 | COMPLETO |

> **IMPORTANTE - Arquitetura Unificada (Janeiro 2026)**
>
> O projeto foi refatorado para usar **Dioxus Fullstack** como unico servidor.
> Nao existe mais backend Axum separado - tudo roda no Dioxus:
> - Server Functions acessam o banco diretamente via sqlx
> - SSR para paginas publicas (SEO)
> - API REST para mobile/desktop via Server Functions
> - WebSocket para KDS real-time

---

## Arquitetura Atual

```
┌─────────────────────────────────────────────────────────────────┐
│                    Dioxus Fullstack Server                       │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    Server Functions                       │   │
│  │  (auth.rs, menu.rs, tables.rs, orders.rs)                │   │
│  │                                                          │   │
│  │  ┌────────────────────────────────────────────────────┐  │   │
│  │  │  Services (logica de negocio)                      │  │   │
│  │  │  - auth_service, order_service, kds_service, etc.  │  │   │
│  │  └────────────────────────────────────────────────────┘  │   │
│  │  ┌────────────────────────────────────────────────────┐  │   │
│  │  │  Repositories (acesso ao banco via sqlx)           │  │   │
│  │  │  - user_repository, table_repository, etc.         │  │   │
│  │  └────────────────────────────────────────────────────┘  │   │
│  └──────────────────────────────────────────────────────────┘   │
│                              │                                   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    Middleware Layer                       │   │
│  │  - AuthUser (autenticacao via JWT)                       │   │
│  │  - Permissions (RBAC por role)                           │   │
│  │  - TenantContext (isolamento multi-tenant)               │   │
│  │  - Idempotency (protecao contra duplicatas)              │   │
│  └──────────────────────────────────────────────────────────┘   │
│                              │                                   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    SSR Engine                             │   │
│  │  - Cardapio publico (SEO)                                │   │
│  │  - Backoffice (WASM + Hydration)                         │   │
│  └──────────────────────────────────────────────────────────┘   │
│                              │                                   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    WebSocket (KDS)                        │   │
│  │  - KdsHub (gerenciamento de conexoes)                    │   │
│  │  - Events (broadcast por unit_id)                        │   │
│  └──────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
                     ┌─────────────────┐
                     │   PostgreSQL    │
                     └─────────────────┘
```

### Como Mobile/Desktop Acessam

Clientes nativos (Android, iOS, Desktop) chamam o mesmo servidor Dioxus:

```rust
// No cliente mobile/desktop, configurar URL do servidor
dioxus::fullstack::set_server_url("https://menu.empresa.com");

// Depois, chamar server functions normalmente
let user = login("email@test.com", "password").await?;
```

---

## Estrutura do Codigo Server-Side

A camada server (`frontend/src/server/`) foi completamente implementada:

### Modulos Implementados

| Modulo | Arquivos | Descricao | Status |
|--------|----------|-----------|--------|
| **config** | 1 | Configuracao (JWT, DB, env vars) | ✅ COMPLETO |
| **middleware** | 4 | Auth, Permissions, Tenant, Idempotency | ✅ COMPLETO |
| **models** | 22 | DTOs e entidades de dominio | ✅ COMPLETO |
| **repositories** | 20 | Data Access Layer (sqlx) | ✅ COMPLETO |
| **services** | 18 | Business Logic Layer | ✅ COMPLETO |
| **websocket** | 3 | KDS real-time (events, hub, handler) | ✅ COMPLETO |
| **functions** | 4 | Server Functions (auth, menu, tables, orders) | ✅ COMPLETO |
| **db.rs** | 1 | Pool de conexoes PostgreSQL | ✅ COMPLETO |
| **error.rs** | 1 | Tratamento de erros (AppError) | ✅ COMPLETO |

**Total: 74 arquivos server-side implementados**

### Detalhamento por Modulo

#### Config (`config/mod.rs`)
- `Config`: Carregamento de variaveis de ambiente
- `JwtExpirationConfig`: Expiracao diferenciada por role/persona
  - Admin/Manager: 15min access + 7 dias refresh
  - Waiter/Cashier: 8h access + 7 dias refresh
  - KDS (kitchen/bar): 24h access + 30 dias refresh

#### Middleware (`middleware/`)
- `auth.rs`: AuthUser extractor, verificacao JWT, validacao tenant ativo
- `permissions.rs`: RBAC com 15+ metodos de permissao
- `tenant.rs`: TenantContext para operacoes especificas
- `idempotency.rs`: Cache de requisicoes idempotentes (24h TTL)

#### Models (`models/`)
22 modelos implementados incluindo:
- User, Tenant, Unit
- Order, OrderItem, Tab, TableSession
- MenuItem, Category, Tag, Area
- KdsStation, KdsView, PrintJob
- QrCode, TenantConfig, TenantPersona, UserPersona, UserInvite

#### Repositories (`repositories/`)
20 repositorios com CRUD e operacoes especificas:
- Queries tipadas com sqlx::query_as!
- Isolamento multi-tenant em todas as queries
- Suporte a filtros e paginacao

#### Services (`services/`)
18 servicos de logica de negocio:
- `auth_service`: Login, logout, refresh tokens (Argon2)
- `jwt_service`: Geracao e verificacao JWT
- `order_service`: Fluxo de pedidos
- `kds_service`: Operacoes KDS
- `validation`: Validacoes de negocio

#### WebSocket (`websocket/`)
- `events.rs`: KdsServerEvent e KdsClientEvent
- `kds_hub.rs`: Gerenciamento de conexoes por unit
- `handler.rs`: Upgrade WebSocket, autenticacao, processamento

#### Server Functions (`functions/`)
- `auth.rs`: Login, Logout, GetCurrentUser, RefreshToken, ChangePassword
- `menu.rs`: GetTenantBySlug, GetPublicCategories, GetPublicMenuItems, SearchPublicMenuItems
- `tables.rs`: GetTables, GetTable, OpenTableSession, CloseTableSession, FreeTable, GetTableTab
- `orders.rs`: GetTabOrders, GetActiveOrders, GetOrder, CreateOrder, UpdateOrderStatus

---

## Frontend Dioxus - EM DESENVOLVIMENTO AVANCADO

> **NOTA:** O frontend esta muito mais avancado que o planejado inicialmente.
> 52+ arquivos .rs ja foram criados na estrutura do frontend.

### Fase 0: Documentacao - COMPLETO
- [x] Atualizar PRD.md com arquitetura Dioxus
- [x] Atualizar DEVELOPMENT_GUIDELINES.md
- [x] Atualizar STATUS.md
- [x] Criar guidelines Dioxus

### Fase 1: Reorganizacao do Projeto - COMPLETO
- [x] Criar Cargo.toml workspace
- [x] Criar crate `shared/` com tipos compartilhados
- [x] Estrutura de pastas organizada

### Fase 2: Setup Dioxus - COMPLETO
- [x] Criar projeto Dioxus fullstack
- [x] Configurar Tailwind CSS
- [x] Router basico (router.rs)
- [x] Componentes UI base (button, card, badge, input, modal, skeleton)

### Fase 3: Autenticacao - COMPLETO
- [x] Server Function: login/logout (server/functions/auth.rs)
- [x] AuthStore (stores/auth.rs)
- [x] Pagina Login (pages/auth/login.rs)
- [x] AuthGuard component
- [x] JWT com expiracao por role/persona

### Fase 4: Cardapio Publico (SSR) - COMPLETO
- [x] Server Function: get_menu_items (server/functions/menu.rs)
- [x] Pagina PublicMenu (pages/public/menu.rs)
- [x] CategoryList, MenuItemCard
- [x] SearchBar, SearchOverlay
- [x] MenuHeader
- [x] Acesso real ao banco via repositories

### Fase 5: Painel Garcom - COMPLETO
- [x] TableMap (components/tables/table_map.rs)
- [x] TableCard (components/tables/table_card.rs)
- [x] TableStatusBadge (components/tables/table_status_badge.rs)
- [x] TableFilter (components/tables/table_filter.rs)
- [x] ViewToggle (components/tables/view_toggle.rs)
- [x] OrderCard (components/orders/order_card.rs)
- [x] OrderItem (components/orders/order_item.rs)
- [x] OrderStatusBadge (components/orders/order_status_badge.rs)
- [x] Server Functions: tables.rs, orders.rs
- [x] Acesso real ao banco via repositories
- [ ] Gestao completa de sessoes/comandas (UI)
- [ ] Criar pedidos workflow (UI)

### Fase 6: Unificacao Backend/Frontend - COMPLETO
- [x] Mover models do backend para frontend/src/server/models
- [x] Mover repositories do backend para frontend/src/server/repositories
- [x] Mover services do backend para frontend/src/server/services
- [x] Criar camada de middleware (auth, permissions, tenant, idempotency)
- [x] Atualizar server functions para usar repositories diretamente
- [x] Remover container backend do Docker
- [x] Atualizar Dockerfiles

### Fase 7: KDS Real-time - PARCIAL
- [x] Pagina KDS criada (pages/kds/)
- [x] Models e repositories copiados
- [x] WebSocket events definidos
- [x] KdsHub implementado
- [x] WebSocket handler implementado
- [ ] WebSocket client no frontend
- [ ] KDS Store
- [ ] Painel Cozinha funcional
- [ ] Painel Expedicao funcional

### Fase 8: Caixa - PARCIAL
- [x] Pagina Cashier criada (pages/cashier/)
- [ ] Lista de comandas funcional
- [ ] Fechamento de conta

### Fase 9: Admin - PARCIAL
- [x] Pagina Admin criada (pages/admin/)
- [ ] CRUD menu items
- [ ] CRUD categorias
- [ ] Gestao usuarios

### Fase 10: Mobile - PENDENTE
- [ ] Build Android
- [ ] Build iOS
- [ ] Testes em dispositivos

---

## Componentes Frontend Existentes

### UI Components (`components/ui/`)
- button.rs, card.rs, badge.rs, input.rs, modal.rs, skeleton.rs

### Layout Components (`components/layout/`)
- main_layout.rs, header.rs, sidebar.rs, mobile_nav.rs

### Menu Components (`components/menu/`)
- category_list.rs, menu_item_card.rs, menu_header.rs, search_bar.rs, search_overlay.rs

### Tables Components (`components/tables/`)
- table_map.rs, table_card.rs, table_status_badge.rs, table_filter.rs, view_toggle.rs

### Orders Components (`components/orders/`)
- order_card.rs, order_item.rs, order_status_badge.rs

### Server Functions (`server/functions/`)
- auth.rs - Login, logout, refresh token, change password
- menu.rs - Cardapio publico, categorias, itens
- tables.rs - Mesas, sessoes, summary
- orders.rs - Pedidos, itens, status

### Server Repositories (`server/repositories/`)
- 20 arquivos implementados
- user_repository, table_repository, order_repository, etc.

### Server Services (`server/services/`)
- 18 arquivos implementados
- auth_service, jwt_service, table_service, etc.

### Stores (`stores/`)
- auth.rs

### Pages (`pages/`)
- public/menu.rs
- auth/login.rs
- dashboard/
- tables/
- orders/
- kds/
- cashier/
- admin/

---

## Seguranca Implementada

| Recurso | Status | Descricao |
|---------|--------|-----------|
| **JWT com expiracao por role** | ✅ | Diferentes tempos por tipo de usuario |
| **Password hashing (Argon2)** | ✅ | Hash seguro de senhas |
| **Verificacao tenant ativo** | ✅ | Retorna 404 generico para tenants inativos |
| **RBAC** | ✅ | Hierarquia de roles com 15+ permissoes |
| **Idempotencia** | ✅ | Protecao contra requisicoes duplicadas |
| **Isolamento multi-tenant** | ✅ | Todas as queries filtram por tenant_id |
| **Validacao de input** | ✅ | Validator crate com derives |

---

## Backend (Codigo Legado) - REFERENCIA

> **NOTA:** O backend Axum separado foi mantido como **referencia**.
> Seu codigo foi copiado para `frontend/src/server/`.
> Nao e mais usado em producao - apenas para consulta.

O backend ainda contem:
- Migrations (usadas pelo frontend via sqlx::migrate!)
- Fixtures de dados
- Arquivos de teste HTTP (para referencia de endpoints)
- Documentacao de API

---

## Docker

| Arquivo | Proposito | Status |
|---------|-----------|--------|
| `docker-compose.yml` | Producao (Dioxus + Postgres) | OK |
| `docker-compose.dev.yml` | Desenvolvimento (hot reload) | OK |
| `docker-compose.test.yml` | Testes isolados | OK |
| `frontend/Dockerfile` | Build producao Dioxus Fullstack | OK |
| `frontend/Dockerfile.dev` | Dev com dx serve | OK |

### Comandos Docker

```bash
# Desenvolvimento (Dioxus Fullstack + Postgres)
docker-compose -f docker-compose.dev.yml up

# Producao
docker-compose up -d

# Testes (backend legado - referencia)
docker-compose -f docker-compose.test.yml up --build backend-test
```

---

## Infraestrutura

| Item | Status |
|------|--------|
| Migrations | OK (em backend/migrations, usadas pelo frontend) |
| Fixtures | OK (com upsert ON CONFLICT) |
| Docker Compose | OK (prod/dev) |
| Domain Events | Parcial (a ser implementado no frontend) |
| WebSocket (tokio-tungstenite) | OK (backend implementado) |
| TESTING_GUIDELINES.md | OK |
| DEVELOPMENT_GUIDELINES.md | OK |
| PRD.md | OK |

---

## Documentacao

| Documento | Status | Descricao |
|-----------|--------|-----------|
| PRD.md | OK | Product Requirements Document (v3.0 - Dioxus) |
| ARCHITECTURE.md | OK | Arquitetura do sistema |
| DEVELOPMENT_GUIDELINES.md | OK | Regras de desenvolvimento |
| STATUS.md | OK | Este documento |
| flows/sessions-tabs-orders.md | OK | Fluxos operacionais |
| kds-architecture.md | OK | Arquitetura KDS com WebSocket |
| api/tenants.md | OK | API de Tenants |
| api/units.md | OK | API de Units |
| api/qr-codes.md | OK | API de QR Codes |
| api/sessions.md | OK | API de Sessions |
| api/tabs.md | OK | API de Tabs |
| api/orders.md | OK | API de Orders |
| api/kds.md | OK | API de KDS (REST + WebSocket) |

---

## Modulos Pendentes (Futuro)

| Modulo | Status | Impacto |
|--------|--------|---------|
| **Payments** | Nao implementado | Bloqueia: pagamento parcial, consumo minimo, fechamento automatico |
| **Analytics** | Nao implementado | Relatorios e metricas |
| **Notifications** | Parcial | Alertas sonoros/visuais KDS |
| **WebSocket Frontend** | Pendente | KDS real-time no frontend |

---

## Proximos Passos

1. **KDS Frontend**: Implementar cliente WebSocket e store para KDS
2. **UI Pedidos**: Workflow de criacao de pedidos no painel do garcom
3. **Caixa**: Fechamento de comandas
4. **Admin**: CRUDs de menu, categorias, usuarios
5. **Mobile**: Builds Android/iOS

---

## Comandos Uteis

```bash
# Frontend Dioxus (desenvolvimento local)
cd frontend
dx serve                            # Desenvolvimento com hot reload

# Frontend Dioxus (Docker)
docker-compose -f docker-compose.dev.yml up

# Build producao
dx build --release --platform fullstack

# Qualidade
cargo fmt                           # Formatar
cargo clippy                        # Lint
cargo test                          # Testes
```

---

## Links Uteis

- [PRD - Product Requirements Document](./PRD.md)
- [Arquitetura do Sistema](./ARCHITECTURE.md)
- [Arquitetura KDS](./kds-architecture.md)
- [Fluxos de Sessoes, Comandas e Pedidos](./flows/sessions-tabs-orders.md)
- [Regras de Desenvolvimento](./DEVELOPMENT_GUIDELINES.md)
- [Regras de Testes](../backend/tests/TESTING_GUIDELINES.md)
- [Dioxus Documentation](https://dioxuslabs.com/learn/0.7/)
