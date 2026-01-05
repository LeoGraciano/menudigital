# Status do Projeto - Menu Digital

**Atualizado em:** 04/01/2026

---

## Visao Geral

| Camada | Tecnologia | Status |
|--------|------------|--------|
| **Backend** | Rust + Axum 0.8 | COMPLETO |
| **Frontend Web** | Dioxus 0.7 Fullstack | EM DESENVOLVIMENTO AVANCADO |
| **Frontend Mobile** | Dioxus 0.7 Mobile | PLANEJADO |
| **Banco de Dados** | PostgreSQL 18 | COMPLETO |

---

## Backend (Rust + Axum) - COMPLETO

### Modulos Implementados

| Componente | Model | Repository | Service | Controller | Routes | Testes |
|------------|-------|------------|---------|------------|--------|--------|
| **Tenants** | OK | OK | OK | OK | OK | OK |
| **Units** | OK | OK | OK | OK | OK | OK |
| **Users** | OK | OK | OK | OK | OK | OK |
| **Auth (JWT)** | OK | - | OK | OK | OK | OK |
| **Tables** | OK | OK | OK | OK | OK | OK |
| **Areas** | OK | OK | OK | OK | OK | OK |
| **Categories** | OK | OK | OK | OK | OK | OK |
| **Menu Items** | OK | OK | OK | OK | OK | OK |
| **Tags** | OK | OK | OK | OK | OK | OK |
| **Invites** | OK | OK | OK | OK | OK | OK |
| **Personas** | OK | OK | OK | OK | OK | OK |
| **QR Codes** | OK | OK | OK | OK | OK | OK |
| **Table Sessions** | OK | OK | OK | OK | OK | OK |
| **Tabs** | OK | OK | OK | OK | OK | OK |
| **Orders** | OK | OK | OK | OK | OK | OK |
| **Order Items** | OK | OK | OK | OK | OK | OK |
| **KDS Stations** | OK | OK | OK | OK | OK | OK |
| **KDS View** | OK | OK | OK | OK | OK | OK |
| **Print Jobs** | OK | OK | OK | OK | OK | OK |
| **WebSocket** | OK | - | OK | OK | OK | OK |

### Cobertura de Testes - 100%

| Modulo | CRUD | Isolamento Multi-Tenant | Permissoes | Autenticacao | Validacao | Erros |
|--------|------|-------------------------|------------|--------------|-----------|-------|
| Tenants | OK | N/A (Super Admin) | OK | OK | OK | OK |
| Units | OK | OK | OK | OK | OK | OK |
| Users | OK | OK | OK | OK | OK | OK |
| Auth | OK | N/A | N/A | OK | OK | OK |
| Tables | OK | OK | OK | OK | OK | OK |
| Areas | OK | OK | OK | OK | OK | OK |
| Categories | OK | OK | OK | OK | OK | OK |
| Menu Items | OK | OK | OK | OK | OK | OK |
| Tags | OK | OK | OK | OK | OK | OK |
| Invites | OK | OK | OK | OK | OK | OK |
| Personas | OK | OK | OK | OK | OK | OK |
| QR Codes | OK | OK | OK | OK | OK | OK |
| Table Sessions | OK | OK | OK | OK | OK | OK |
| Tabs | OK | OK | OK | OK | OK | OK |
| Orders | OK | OK | OK | OK | OK | OK |
| Tab Operations | OK | OK | OK | OK | OK | OK |
| KDS Stations | OK | OK | OK | OK | OK | OK |
| KDS View | OK | OK | OK | OK | OK | OK |
| Print Jobs | OK | OK | OK | OK | OK | OK |
| WebSocket | OK | OK | OK | OK | OK | OK |
| State Transitions | OK | OK | OK | OK | OK | OK |

### Arquivos de Teste (30+ arquivos)

- `auth_http_tests.rs` - Autenticacao (login, logout, refresh)
- `user_http_tests.rs` - CRUD usuarios, roles, status
- `order_http_tests.rs` - CRUD pedidos, status, items (PATCH/DELETE)
- `tab_http_tests.rs` - CRUD comandas, status, fees
- `tab_operations_http_tests.rs` - merge, split, transfer-items, split-item
- `menu_item_http_tests.rs` - CRUD itens do menu
- `category_http_tests.rs` - CRUD categorias
- `table_http_tests.rs` - CRUD mesas
- `table_session_http_tests.rs` - lifecycle sessoes, active lookup
- `area_http_tests.rs` - CRUD areas
- `tag_tests.rs` - CRUD tags
- `qr_code_http_tests.rs` - CRUD QR codes, bind/unbind
- `invite_http_tests.rs` - CRUD convites
- `persona_http_tests.rs` - CRUD personas
- `unit_http_tests.rs` - CRUD units, count, admin endpoints
- `tenant_isolation_http_tests.rs` - isolamento cross-tenant
- `kds_http_tests.rs` - stations, print-jobs, order-items status
- `websocket_tests.rs` - WebSocket KDS real-time
- `validation_edge_cases_tests.rs` - casos extremos
- `state_transition_tests.rs` - transicoes de estado

---

## Frontend Dioxus - EM DESENVOLVIMENTO AVANCADO

> **NOTA:** O frontend esta muito mais avancado que o planejado inicialmente.
> 52 arquivos .rs ja foram criados na estrutura do frontend.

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

### Fase 4: Cardapio Publico (SSR) - COMPLETO
- [x] Server Function: get_menu_items (server/functions/menu.rs)
- [x] Pagina PublicMenu (pages/public/menu.rs)
- [x] CategoryList, MenuItemCard
- [x] SearchBar, SearchOverlay
- [x] MenuHeader

### Fase 5: Painel Garcom - PARCIAL
- [x] TableMap (components/tables/table_map.rs)
- [x] TableCard (components/tables/table_card.rs)
- [x] TableStatusBadge (components/tables/table_status_badge.rs)
- [x] TableFilter (components/tables/table_filter.rs)
- [x] ViewToggle (components/tables/view_toggle.rs)
- [x] OrderCard (components/orders/order_card.rs)
- [x] OrderItem (components/orders/order_item.rs)
- [x] OrderStatusBadge (components/orders/order_status_badge.rs)
- [x] Server Functions: tables.rs, orders.rs
- [ ] Gestao completa de sessoes/comandas
- [ ] Criar pedidos workflow

### Fase 6: KDS Real-time - PARCIAL
- [x] Pagina KDS criada (pages/kds/)
- [ ] WebSocket client
- [ ] KDS Store
- [ ] Painel Cozinha funcional
- [ ] Painel Expedicao funcional

### Fase 7: Caixa - PARCIAL
- [x] Pagina Cashier criada (pages/cashier/)
- [ ] Lista de comandas funcional
- [ ] Fechamento de conta

### Fase 8: Admin - PARCIAL
- [x] Pagina Admin criada (pages/admin/)
- [ ] CRUD menu items
- [ ] CRUD categorias
- [ ] Gestao usuarios

### Fase 9: Mobile - PENDENTE
- [ ] Build Android
- [ ] Build iOS
- [ ] Testes em dispositivos

### Componentes Frontend Existentes

**UI Components (`components/ui/`):**
- button.rs, card.rs, badge.rs, input.rs, modal.rs, skeleton.rs

**Layout Components (`components/layout/`):**
- main_layout.rs, header.rs, sidebar.rs, mobile_nav.rs

**Menu Components (`components/menu/`):**
- category_list.rs, menu_item_card.rs, menu_header.rs, search_bar.rs, search_overlay.rs

**Tables Components (`components/tables/`):**
- table_map.rs, table_card.rs, table_status_badge.rs, table_filter.rs, view_toggle.rs

**Orders Components (`components/orders/`):**
- order_card.rs, order_item.rs, order_status_badge.rs

**Server Functions (`server/functions/`):**
- auth.rs, menu.rs, tables.rs, orders.rs

**Stores (`stores/`):**
- auth.rs

**Pages (`pages/`):**
- public/menu.rs
- auth/login.rs
- dashboard/
- tables/
- orders/
- kds/
- cashier/
- admin/

---

## Frontend Next.js - ARQUIVADO

> **NOTA:** O frontend Next.js foi movido para `_archive/frontend-nextjs/` para consulta.
> O projeto agora utiliza **Dioxus 0.7 Fullstack** (100% Rust).

---

## Docker

| Arquivo | Proposito | Status |
|---------|-----------|--------|
| `docker-compose.yml` | Producao | OK |
| `docker-compose.dev.yml` | Desenvolvimento (hot reload) | OK |
| `docker-compose.test.yml` | Testes isolados | OK |
| `backend/Dockerfile` | Build producao | OK |
| `backend/Dockerfile.dev` | Dev com cargo-watch | OK |
| `backend/Dockerfile.test` | Runner de testes | OK |
| `frontend/Dockerfile` | Build producao Dioxus | OK |
| `frontend/Dockerfile.dev` | Dev com dx serve | OK |

### Comandos Docker

```bash
# Desenvolvimento
docker-compose -f docker-compose.dev.yml up

# Producao
docker-compose up -d

# Testes
docker-compose -f docker-compose.test.yml up --build backend-test
```

---

## Infraestrutura

| Item | Status |
|------|--------|
| Migrations | OK |
| Fixtures | OK (com upsert ON CONFLICT) |
| Docker Compose | OK (prod/dev/test) |
| Domain Events | Parcial |
| WebSocket (tokio-tungstenite) | OK |
| TESTING_GUIDELINES.md | OK |
| DEVELOPMENT_GUIDELINES.md | OK |
| PRD.md | OK |

---

## Documentacao

| Documento | Status | Descricao |
|-----------|--------|-----------|
| PRD.md | OK | Product Requirements Document (v3.0 - Dioxus) |
| ARCHITECTURE.md | Pendente | Arquitetura do sistema |
| DEVELOPMENT_GUIDELINES.md | OK | Regras de desenvolvimento |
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

---

## Historico de Fases Concluidas

### Backend

#### Fase 1: QR Codes - CONCLUIDO
- [x] Migration create_qr_codes.sql
- [x] Model qr_code.rs
- [x] Repository, Service, Controller
- [x] Testes HTTP (34 testes)
- [x] Soft delete com deleted_at

#### Fase 2: Sessions e Tabs - CONCLUIDO
- [x] Table Sessions (Model, Repository, Service, Controller, Routes)
- [x] 25 Testes HTTP Table Sessions
- [x] Tabs (Model, Repository, Service, Controller, Routes)
- [x] 32 Testes HTTP Tabs
- [x] Fixtures para 3 tenants

#### Fase 3: Orders - CONCLUIDO
- [x] Models (Order, OrderItem, DTOs)
- [x] Repositories, Service, Controller
- [x] Routes (/tabs/:id/orders, /orders/:id)
- [x] 30 Testes HTTP

#### Fase 4: Operacoes Avancadas - CONCLUIDO
- [x] POST /tabs/:id/transfer-items
- [x] POST /tabs/:id/split-item
- [x] POST /tabs/:id/merge
- [x] Testes HTTP

#### Fase 5: KDS - CONCLUIDO
- [x] Models (KdsStation, PrintJob)
- [x] Repositories, Service, Controller
- [x] Routes (/kds/stations, /kds/print-jobs)
- [x] Testes HTTP

#### Fase 6: KDS Operations - CONCLUIDO
- [x] KDS View com DTOs e helpers
- [x] Endpoints de visualizacao
- [x] Transicao reversa (ready -> preparing)
- [x] Color index automatico

#### Fase 7: WebSocket - CONCLUIDO
- [x] KdsHub para rooms por unit_id
- [x] Eventos server->client e client->server
- [x] Autenticacao JWT
- [x] Testes WebSocket

---

## Comandos Uteis

```bash
# Backend (testes via Docker)
docker-compose -f docker-compose.test.yml up --build backend-test

# Frontend Dioxus
dx serve                            # Desenvolvimento
dx build --release                  # Build producao
dx serve --platform android         # Android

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
