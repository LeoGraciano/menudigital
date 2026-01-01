# Status do Projeto - Menu Digital

**Atualizado em:** 31/12/2024

---

## Visao Geral

| Camada | Tecnologia | Status |
|--------|------------|--------|
| **Backend** | Rust + Axum | COMPLETO |
| **Frontend Web** | Dioxus 0.7 Fullstack | EM DESENVOLVIMENTO |
| **Frontend Mobile** | Dioxus 0.7 Mobile | PLANEJADO |
| **Banco de Dados** | PostgreSQL | COMPLETO |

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

### Cobertura de Testes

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

---

## Frontend Dioxus - EM DESENVOLVIMENTO

### Fase 0: Documentacao - EM ANDAMENTO
- [x] Atualizar PRD.md com arquitetura Dioxus
- [x] Atualizar DEVELOPMENT_GUIDELINES.md
- [x] Atualizar STATUS.md
- [ ] Criar ARCHITECTURE.md

### Fase 1: Reorganizacao do Projeto
- [ ] Mover frontend Next.js para `_archive/frontend-nextjs/`
- [ ] Criar Cargo.toml workspace
- [ ] Criar crate `shared/` com tipos compartilhados
- [ ] Atualizar backend para importar de shared

### Fase 2: Setup Dioxus
- [ ] Criar projeto Dioxus fullstack
- [ ] Configurar Tailwind CSS
- [ ] Router basico
- [ ] Componentes UI base

### Fase 3: Autenticacao
- [ ] Server Function: login/logout
- [ ] AuthStore (signals)
- [ ] Pagina Login
- [ ] AuthenticatedLayout

### Fase 4: Cardapio Publico (SSR)
- [ ] Server Function: get_menu_items
- [ ] Pagina PublicMenu com SSR
- [ ] CategoryList, MenuItemCard
- [ ] SEO meta tags

### Fase 5: Painel Garcom
- [ ] Mapa de mesas
- [ ] Gestao de sessoes/comandas
- [ ] Criar pedidos

### Fase 6: KDS Real-time
- [ ] WebSocket client
- [ ] KDS Store
- [ ] Painel Cozinha
- [ ] Painel Expedicao

### Fase 7: Caixa
- [ ] Lista de comandas
- [ ] Fechamento de conta

### Fase 8: Admin
- [ ] CRUD menu items
- [ ] CRUD categorias
- [ ] Gestao usuarios

### Fase 9: Mobile
- [ ] Build Android
- [ ] Build iOS
- [ ] Testes em dispositivos

---

## Frontend Next.js - ARQUIVADO

> **NOTA:** O frontend Next.js foi movido para `_archive/frontend-nextjs/` para consulta.
> O projeto agora utiliza **Dioxus 0.7 Fullstack** (100% Rust).

---

## Infraestrutura

| Item | Status |
|------|--------|
| Migrations | OK |
| Fixtures | OK (com upsert ON CONFLICT) |
| Docker Compose | OK (dev + test standalone) |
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
# Backend (testes)
./scripts/run-tests.sh              # Linux/Mac
./scripts/run-tests-windows.sh      # Windows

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
