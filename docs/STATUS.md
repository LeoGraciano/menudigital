# Status do Projeto - Menu Digital

**Atualizado em:** 13/01/2026

## Backend (Rust + Axum)

### Implementado e Funcionando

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

### Pendente de Implementacao

| Componente | Status | Prioridade | Descricao |
|------------|--------|------------|-----------|
| **Tab Operations** | OK | Alta | transfer-items, split-item, merge |
| **KDS Operations** | OK | Alta | Painel cozinha/cumim com WebSocket |
| **Payments** | Nao iniciado | Media | Gestao de pagamentos |
| **Reports** | Nao iniciado | Baixa | Relatorios e analytics |

### Infraestrutura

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

### Documentacao

| Documento | Status | Descricao |
|-----------|--------|-----------|
| PRD.md | OK | Product Requirements Document |
| flows/sessions-tabs-orders.md | OK | Fluxos operacionais |
| kds-architecture.md | OK | Arquitetura KDS com WebSocket |
| api/tenants.md | OK | API de Tenants |
| api/units.md | OK | API de Units |
| api/qr-codes.md | OK | API de QR Codes |
| api/sessions.md | OK | API de Sessions |
| api/tabs.md | OK | API de Tabs |
| api/orders.md | OK | API de Orders |
| api/kds.md | OK | API de KDS (REST + WebSocket) |

### Cobertura de Testes por Modulo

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

## Proximos Passos

### Fase 1: QR Codes - CONCLUIDO
- [x] Migration create_qr_codes.sql
- [x] Model qr_code.rs
- [x] Repository, Service, Controller
- [x] Testes HTTP (34 testes)
- [x] Soft delete com deleted_at

### Fase 2: Sessions e Tabs - CONCLUIDO
- [x] Migration update_table_sessions.sql
- [x] Migration create_session_table_transfers.sql
- [x] Table Sessions (Model, Repository, Service, Controller, Routes)
- [x] 25 Testes HTTP Table Sessions (100% pass rate)
- [x] Migration update_tabs.sql
- [x] Migration create_tab_history_tables.sql
- [x] Tabs (Model, Repository, Service, Controller, Routes)
- [x] 32 Testes HTTP Tabs (100% pass rate)
- [x] Fixtures para 3 tenants (Restaurant, Pub, Hybrid)
- [x] Suporte a session tabs (restaurante) e standalone tabs (bar/pub)

### Fase 3: Orders - CONCLUIDO
- [x] Models (Order, OrderItem, DTOs)
- [x] Repositories (OrderRepository, OrderItemRepository)
- [x] Service (OrderService)
- [x] Controller (OrderController)
- [x] Routes (/tabs/:id/orders, /orders/:id)
- [x] Fixtures (010_orders.sql, 011_order_items.sql)
- [x] 30 Testes HTTP (100% pass rate)

### Fase 4: Operacoes Avancadas - CONCLUIDO
- [x] POST /tabs/:id/transfer-items (transferir itens entre tabs)
- [x] POST /tabs/:id/split-item (dividir item entre tabs)
- [x] POST /tabs/:id/merge (absorver outras tabs)
- [x] Testes HTTP para operacoes (tab_operations_http_tests.rs)

### Fase 5: KDS - CONCLUIDO
- [x] Models (KdsStation, PrintJob)
- [x] Repositories (KdsStationRepository, PrintJobRepository)
- [x] Service (KdsService)
- [x] Controller (KdsController)
- [x] Routes (/kds/stations, /kds/print-jobs)
- [x] Migration (20251227000012_create_kds_print.sql)
- [x] Fixtures (012_kds.sql)
- [x] Testes HTTP (kds_http_tests.rs) - CRUD, multi-tenant, permissoes

### Fase 6: KDS Operations - CONCLUIDO
- [x] Migration (20251230000001_add_kds_time_config.sql) - campos kds_warning/critical
- [x] Models (kds_view.rs) - DTOs, eventos WebSocket, helpers
- [x] Repository (kds_view_repository.rs) - queries otimizadas para display
- [x] Service expandido - get_orders_for_station, expedition, config cascata
- [x] Controller expandido - endpoints de visualizacao KDS
- [x] Routes expandidas - /stations/:id/orders, /config, /expedition/orders
- [x] Transicao reversa (ready -> preparing) para correcao de erros
- [x] Color index automatico para preparo em lote
- [x] Testes HTTP expandidos (kds_http_tests.rs)
- [x] Documentacao (kds-architecture.md)

### Fase 7: WebSocket (Real-time) - CONCLUIDO
- [x] Modulo websocket (mod.rs, events.rs, kds_hub.rs, handler.rs)
- [x] KdsHub para gerenciamento de conexoes por unit_id (rooms)
- [x] Eventos server->client (order:new, order:status_changed, etc.)
- [x] Eventos client->server (order:start_prep, order:mark_ready, etc.)
- [x] Autenticacao JWT via query param
- [x] Integracao com AppState
- [x] Documentacao WebSocket em api/kds.md
- [x] Testes WebSocket (websocket_tests.rs) - conexao, eventos, hub

### Fase 7.1: Cobertura de Testes 100% TESTING_GUIDELINES - CONCLUIDO
- [x] state_transition_tests.rs - Secao 9 completa (tags, categorias, usuarios, unidades, mesas)
- [x] websocket_tests.rs - Testes de conexao, eventos, serializacao, hub
- [x] validation_edge_cases_tests.rs - UUID invalido, token expirado, super_admin, tamanho de campos
- [x] Helpers login_as_restaurant_kitchen e login_as_restaurant_cashier
- [x] Cobertura 100% das TESTING_GUIDELINES.md

### Fase 8: Debitos Tecnicos - EM PLANEJAMENTO
- [x] Analise completa de debitos tecnicos
- [x] Criacao do plano detalhado (TECHNICAL_DEBT_PLAN.md)
- [ ] Fase 1: Testes de Integracao Tab-Orders (1-2 dias)
- [ ] Fase 2: Modulo Payments (5-7 dias)
- [ ] Fase 3: Fechamento Automatico de Sessao (2-3 dias)
- [ ] Fase 4: Testes de Robustez (3-4 dias)
- [ ] Fase 5: Otimizacoes (4-5 dias)
- [ ] Fase 6: Observabilidade (3-4 dias)

**Progresso:** 0/6 fases concluidas
**Debitos Identificados:** 15 items
**Debitos Criticos:** 5 items

---

## Debitos Tecnicos

### Status Resumido

| Categoria | Total | Resolvidos | Pendentes |
|-----------|-------|------------|-----------|
| Prioridade 1 (Critico) | 5 | 0 | 5 |
| Prioridade 2 (Alto) | 5 | 0 | 5 |
| Prioridade 3 (Medio) | 5 | 0 | 5 |
| **TOTAL** | **15** | **0** | **15** |

### Proxima Acao

**Iniciar Fase 1:** Testes de Integracao Tab-Orders
- Branch: `feat/tab-order-integration`
- Arquivo: `backend/tests/tab_order_integration_tests.rs`
- Duração: 1-2 dias
- Resolve: DT-001 (transfer items), DT-002 (split item)

Veja [TECHNICAL_DEBT_PLAN.md](./TECHNICAL_DEBT_PLAN.md) para detalhes completos.

---

## Comandos Uteis

```bash
# Rodar testes (via Docker - recomendado)
./scripts/run-tests.sh

# Rodar testes no Windows
./scripts/run-tests-windows.sh

# Formatar codigo
cargo fmt

# Verificar lint
cargo clippy

# Compilar
cargo build
```

---

## Arquitetura de Modulos

Cada modulo segue o padrao de 5 camadas:
1. **Models** (`src/models/`) - Entities, DTOs, Filters
2. **Repositories** (`src/repositories/`) - Acesso ao banco
3. **Services** (`src/services/`) - Logica de negocio
4. **Controllers** (`src/controllers/`) - Handlers HTTP
5. **Routes** (`src/routes/`) - Definicao de endpoints

### WebSocket
O modulo WebSocket (`src/websocket/`) segue estrutura propria:
- **events.rs** - Tipos de eventos (server->client, client->server)
- **kds_hub.rs** - Gerenciador de conexoes por unidade (rooms)
- **handler.rs** - Handler de upgrade e processamento de mensagens

---

## Links Uteis

- [PRD - Product Requirements Document](./PRD.md)
- [Arquitetura KDS](./kds-architecture.md)
- [Fluxos de Sessoes, Comandas e Pedidos](./flows/sessions-tabs-orders.md)
- [Regras de Desenvolvimento](./DEVELOPMENT_GUIDELINES.md)
- [Regras de Testes](../backend/tests/TESTING_GUIDELINES.md)
