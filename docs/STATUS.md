# Status do Projeto - Menu Digital

**Atualizado em:** 28/12/2024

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

### Pendente de Implementacao

| Componente | Status | Prioridade | Descricao |
|------------|--------|------------|-----------|
| **Orders** | Planejado | Alta | Sistema de pedidos |
| **Order Items** | Planejado | Alta | Itens dos pedidos |
| **KDS** | Planejado | Alta | Kitchen Display System + WebSocket |
| **Payments** | Nao iniciado | Media | Gestao de pagamentos |
| **Reports** | Nao iniciado | Baixa | Relatorios e analytics |

### Infraestrutura

| Item | Status |
|------|--------|
| Migrations | OK |
| Fixtures | OK |
| Docker Compose | OK (dev + test) |
| Domain Events | Parcial |
| TESTING_GUIDELINES.md | OK |
| DEVELOPMENT_GUIDELINES.md | OK |
| PRD.md | OK |

### Documentacao

| Documento | Status | Descricao |
|-----------|--------|-----------|
| PRD.md | OK | Product Requirements Document |
| flows/sessions-tabs-orders.md | OK | Fluxos operacionais |
| api/tenants.md | OK | API de Tenants |
| api/units.md | OK | API de Units |
| api/qr-codes.md | OK | API de QR Codes |
| api/sessions.md | OK | API de Sessions |
| api/tabs.md | OK | API de Tabs |
| api/orders.md | OK | API de Orders |
| api/kds.md | OK | API de KDS |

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

---

## Proximos Passos

### Fase 1: QR Codes ✅ CONCLUIDO
- [x] Migration create_qr_codes.sql
- [x] Model qr_code.rs
- [x] Repository, Service, Controller
- [x] Testes HTTP (34 testes)
- [x] Soft delete com deleted_at

### Fase 2: Sessions e Tabs ✅ CONCLUIDO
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

### Fase 3: Orders
- [ ] Migration (ajustar existente)
- [ ] Models, Repositories, Services
- [ ] Testes HTTP

### Fase 4: Operacoes Avancadas
- [ ] Split/Merge/Transfer
- [ ] Tabelas de historico
- [ ] Testes HTTP

### Fase 5: KDS e WebSocket
- [ ] KDS Service e Controller
- [ ] WebSocket setup
- [ ] Eventos real-time

---

## Comandos Uteis

```bash
# Formatar codigo
cargo fmt

# Verificar lint
cargo clippy

# Compilar
cargo build

# Rodar testes (requer PostgreSQL)
docker-compose -f docker-compose.test.yml up -d postgres
cargo test

# Rodar teste especifico
cargo test category_http_tests

# Rodar com output
cargo test -- --nocapture
```

---

## Arquitetura de Modulos

Cada modulo segue o padrao de 5 camadas:
1. **Models** (`src/models/`) - Entities, DTOs, Filters
2. **Repositories** (`src/repositories/`) - Acesso ao banco
3. **Services** (`src/services/`) - Logica de negocio
4. **Controllers** (`src/controllers/`) - Handlers HTTP
5. **Routes** (`src/routes/`) - Definicao de endpoints

---

## Links Uteis

- [PRD - Product Requirements Document](./PRD.md)
- [Fluxos de Sessoes, Comandas e Pedidos](./flows/sessions-tabs-orders.md)
- [Regras de Desenvolvimento](./DEVELOPMENT_GUIDELINES.md)
- [Regras de Testes](../backend/tests/TESTING_GUIDELINES.md)
