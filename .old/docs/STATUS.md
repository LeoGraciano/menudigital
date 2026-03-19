# Status do Projeto - Menu Digital

**Atualizado em:** 14/01/2026

---

## Visao Geral

| Camada | Tecnologia | Status |
|--------|------------|--------|
| **Aplicacao Fullstack** | Dioxus 0.7 Fullstack | EM DESENVOLVIMENTO AVANCADO |
| **Frontend Mobile** | Dioxus 0.7 Mobile | PLANEJADO |
| **Banco de Dados** | PostgreSQL 18 | COMPLETO |
| **DevSecOps** | CI/CD, Observabilidade, Segurança | COMPLETO |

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
│  │  auth.rs, menu.rs, tables.rs, orders.rs, kds.rs,         │   │
│  │  cashier.rs, admin.rs, health.rs                         │   │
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
│  │  - RateLimiting (proteção contra brute force)            │   │
│  │  - SecurityHeaders (CSP, HSTS, X-Frame-Options)          │   │
│  │  - RequestId (UUID v7 para rastreamento)                 │   │
│  │  - Metrics (Prometheus)                                  │   │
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
| **middleware** | 7 | Auth, Permissions, Tenant, Idempotency, RateLimit, SecurityHeaders, RequestId, Metrics | ✅ COMPLETO |
| **models** | 18 | DTOs e entidades de dominio | ✅ COMPLETO |
| **repositories** | 16 | Data Access Layer (sqlx) | ✅ COMPLETO |
| **services** | 16 | Business Logic Layer | ✅ COMPLETO |
| **functions** | 8 | Server Functions (auth, menu, tables, orders, kds, cashier, admin, health) | ✅ COMPLETO |
| **session** | 1 | Session types e helpers | ✅ COMPLETO |
| **events** | 1 | Sistema de eventos de domínio | ✅ COMPLETO |
| **db.rs** | 1 | Pool de conexoes PostgreSQL | ✅ COMPLETO |
| **error.rs** | 1 | Tratamento de erros (AppError) | ✅ COMPLETO |

**Total: ~66 arquivos server-side implementados**

### Server Functions (`functions/`)
- `auth.rs`: Login, Logout, GetCurrentUser, RefreshToken, ChangePassword, GetSessionUserInfo
- `menu.rs`: GetTenantBySlug, GetPublicCategories, GetPublicMenuItems, GetPublicMenuItem, SearchPublicMenuItems
- `tables.rs`: GetTables, GetTable, OpenTableSession, CloseTableSession, FreeTable, GetTableTab, GetTablesSummary
- `orders.rs`: GetTabOrders, GetActiveOrders, GetOrder, CreateOrder, UpdateOrderStatus, GetTabOrdersSummary, GetOrdersSummary
- `kds.rs`: SubscribeKds, GetKdsOrders, KdsStartPrep, KdsMarkReady, KdsMarkDelivered, KdsBackToPrep, KdsMarkItemReady
- `cashier.rs`: GetCashierTabs, ConfirmExternalPayment, ReopenTab, RequestPayment, ProcessPayment, UpdateTabFees, GetTabPayments, CancelPayment, CloseTabUnpaid
- `admin.rs`: CRUD categorias, CRUD menu items, CRUD usuários, GetUnitSettings, UpdateUnitSettings
- `health.rs`: HealthCheck, ReadinessCheck, GetPrometheusMetrics

### Middleware (`middleware/`) - 7 arquivos
- `auth.rs`: Validação de JWT e extração de contexto
- `permissions.rs`: RBAC com hierarquia de roles
- `tenant.rs`: Isolamento multi-tenant
- `idempotency.rs`: Prevenção de duplicatas
- `rate_limit.rs`: Rate limiting (login 5/min, API 100/min, orders 10/min)
- `security_headers.rs`: CSP, HSTS, X-Frame-Options, X-Content-Type-Options
- `request_id.rs`: UUID v7 para rastreamento de requests
- `metrics.rs`: Coleta de métricas Prometheus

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

### Models (`models/`) - 18 arquivos
- user, tenant, tenant_config, tenant_persona, unit
- table, table_session, tab, order, order_item
- menu_item, category, tag, area, qr_code
- user_invite, user_persona, payment

---

## Frontend Dioxus - COMPLETO ✅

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

### Fase 8: Caixa - COMPLETO ✅
**Modo Conferência:**
- [x] Lista de comandas com filtros (aguardando, abertas, pagas)
- [x] Modal de confirmação de pagamento externo
- [x] Reabrir comanda (até 30 min)
- [x] Fechamento automático de sessão/mesa

**Modo Completo:**
- [x] Múltiplas formas de pagamento (PIX, Crédito, Débito, Dinheiro, Voucher, Cortesia)
- [x] Suporte a parcelamento (1-12x)
- [x] Cálculo automático de troco
- [x] Pagamentos parciais (split payment)
- [x] Ajuste de taxa de serviço e descontos

### Fase 9: Admin - COMPLETO ✅
- [x] AdminCategories: CRUD completo de categorias
- [x] AdminMenu: CRUD completo de itens do cardápio
- [x] AdminUsers: CRUD completo de usuários
- [x] AdminSettings: Configurações da unidade
  - [x] Aba Geral: Nome, telefone, endereço
  - [x] Aba Caixa: Modo (conferência/completo), taxa de serviço
  - [x] Aba Horários: Funcionamento por dia da semana

### Fase 10: Mobile - PENDENTE
- [ ] Build Android/iOS

---

## DevSecOps - COMPLETO ✅

### Observabilidade

| Recurso | Status | Arquivo |
|---------|--------|---------|
| Health Check (`/api/health`) | ✅ | `health.rs` |
| Readiness Check (`/api/ready`) | ✅ | `health.rs` |
| Métricas Prometheus (`/api/metrics`) | ✅ | `metrics.rs` |
| Request ID (UUID v7) | ✅ | `request_id.rs` |
| Logging JSON estruturado | ✅ | `main.rs` |

### Segurança Infraestrutura

| Recurso | Status | Arquivo |
|---------|--------|---------|
| Rate Limiting (login: 5/min) | ✅ | `rate_limit.rs` |
| Rate Limiting (API: 100/min) | ✅ | `rate_limit.rs` |
| Security Headers (CSP, HSTS) | ✅ | `security_headers.rs` |
| Rate Limiting integrado no login | ✅ | `auth.rs` |

### CI/CD

| Recurso | Status | Arquivo |
|---------|--------|---------|
| GitHub Actions workflow | ✅ | `.github/workflows/ci.yml` |
| Lint (cargo fmt, clippy) | ✅ | `ci.yml` |
| Testes com PostgreSQL | ✅ | `ci.yml` |
| Security audit (cargo-audit) | ✅ | `ci.yml` |
| Cache de cargo registry | ✅ | `ci.yml` |

### Produção

| Recurso | Status | Arquivo |
|---------|--------|---------|
| Dockerfile non-root user | ✅ | `Dockerfile` |
| Dockerfile healthcheck | ✅ | `Dockerfile` |
| Dockerfile OCI labels | ✅ | `Dockerfile` |
| Script backup PostgreSQL | ✅ | `scripts/backup-db.sh` |
| Script restore PostgreSQL | ✅ | `scripts/restore-db.sh` |

### Testes de Integração

| Recurso | Status | Arquivo |
|---------|--------|---------|
| Testes de banco de dados | ✅ | `tests/integration/database_tests.rs` |
| Testes de autenticação | ✅ | `tests/integration/auth_tests.rs` |
| Testes de middleware | ✅ | `tests/integration/health_tests.rs` |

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
| Proteção por Role nas páginas | ✅ |
| Proteção por Persona nas páginas | ✅ |
| validate_auth em todas Server Functions | ✅ |
| Rate Limiting (brute force protection) | ✅ |
| Security Headers (CSP, HSTS, etc.) | ✅ |
| Request ID tracking | ✅ |

### Validação de Autenticação em Server Functions

Todas as server functions que requerem autenticação usam `validate_auth()`:

| Arquivo | Funções | Validadas |
|---------|---------|-----------|
| `orders.rs` | 7 | 7 |
| `tables.rs` | 7 | 7 |
| `kds.rs` | 7 | 7 |
| `admin.rs` | 22 | 22 |
| `cashier.rs` | 11 | 11 |
| `health.rs` | 3 | 0 (públicas) |
| `menu.rs` | 5 | 0 (públicas) |

### Guards de Acesso por Página

| Página | Guard | Quem pode acessar |
|--------|-------|-------------------|
| AdminCategories | `with_role("manager")` | Manager+ |
| AdminMenu | `with_role("manager")` | Manager+ |
| AdminUsers | `with_role("tenant_admin")` | TenantAdmin+ |
| AdminSettings | `with_role("tenant_admin")` | TenantAdmin+ |
| Cashier | `with_persona("cashier")` | Persona cashier, Manager+, Admin |
| KdsPanel | `with_personas(["kitchen", "bar"])` | Personas kitchen/bar, Manager+, Admin |
| KdsExpedition | `with_personas(["expeditor", "kitchen", "bar"])` | Personas expeditor/kitchen/bar, Manager+, Admin |
| Tables | `with_personas(["waiter", "reception"])` | Personas waiter/reception, Manager+, Admin |
| Orders | `with_persona("waiter")` | Persona waiter, Manager+, Admin |
| NewOrder | `with_persona("waiter")` | Persona waiter, Manager+, Admin |
| Dashboard | Nenhum adicional | Todos autenticados |

---

## Testes

| Categoria | Quantidade | Status |
|-----------|------------|--------|
| **Total de Testes** | 224 | ✅ PASSANDO |
| Shared Models (order, user, tab, table, cashier) | 77 | ✅ OK |
| Cashier Functions | 22 | ✅ OK |
| JWT Service | 23 | ✅ OK |
| Auth Service (password hashing) | 10 | ✅ OK |
| Permissions/RBAC | 28 | ✅ OK |
| Idempotency | 11 | ✅ OK |
| Config | 11 | ✅ OK |
| Session | 3 | ✅ OK |
| Payment Models | 3 | ✅ OK |
| Persona Access (integração) | 9 | ✅ OK |
| Table Session Isolation | 8 | ✅ OK |
| Rate Limiting | 6 | ✅ OK |
| Integration Tests | 15+ | ✅ OK |

### Cobertura de Testes

| Área | Cobertura | Observação |
|------|-----------|------------|
| Models/Enums (shared) | ✅ Alta | Parsing, serialization, validações |
| JWT/Auth Services | ✅ Alta | Tokens, hashing, claims |
| Permissions/RBAC | ✅ Alta | Hierarquia de roles, permissões |
| Configuration | ✅ Alta | Env vars, validações |
| Cashier Functions | ✅ Alta | Validações, cálculos, roles |
| Persona Access | ✅ Alta | Testes de integração |
| Rate Limiting | ✅ Alta | Fixed window, presets |
| Middleware | ✅ Média | Security headers, request ID |
| **Repositories** | ❌ Nenhuma | Requer banco de dados |
| **Services (business)** | ❌ Nenhuma | Requer mocks/integração |
| **Components UI** | ❌ Nenhuma | Dioxus components |

---

## Fixtures

| Arquivo | Descrição | Cenários |
|---------|-----------|----------|
| 001_tenants.sql | 3 tenants | Restaurant, Pub, Hybrid |
| 002_units.sql | 4+ units | Com configurações |
| 003a_users.sql | Usuários por role | Super admin, tenant admins, staff |
| 008_table_sessions.sql | Sessões | Ativas e fechadas |
| 009_tabs.sql | Comandas | Todos os status |
| 010_orders.sql | Pedidos | Vinculados a tabs |
| 011_order_items.sql | Itens | De pedidos |
| 014_payments.sql | Pagamentos | 18 cenários de teste |

### Cenários de Payments (014_payments.sql)

- Pagamentos aprovados (cash, pix, credit, debit, voucher, courtesy)
- Pagamentos pendentes, rejeitados, cancelados, estornados
- Pagamentos parciais (split payment)
- Confirmações externas (modo conferência)
- Testes de arredondamento e parcelamento

---

## Comandos Uteis

```bash
# Desenvolvimento
dx serve                            # Hot reload

# Qualidade
cargo fmt                           # Formatar
cargo clippy                        # Lint
cargo test --lib                    # Testes unitários
./scripts/test.sh                   # Todos os testes (container isolado)

# Build
dx build --release --platform fullstack

# Docker
./scripts/start-dev.sh              # Desenvolvimento
./scripts/start-dev.sh --with-fixtures  # Com dados de teste

# Backup/Restore
./scripts/backup-db.sh              # Backup PostgreSQL
./scripts/restore-db.sh --list      # Listar backups
./scripts/restore-db.sh --latest    # Restaurar último backup
```

---

## Documentacao

| Documento | Descrição | Status |
|-----------|-----------|--------|
| PRD.md | Requisitos do produto | ✅ Atualizado v3.1 |
| ARCHITECTURE.md | Arquitetura do sistema | ✅ Atualizado v1.2 |
| DEVELOPMENT_GUIDELINES.md | Guia de desenvolvimento | ✅ OK |
| STATUS.md | Status do projeto (este) | ✅ OK |
| TECH_DEBT.md | Débitos técnicos | ✅ Atualizado |
| NEXT_STEPS.md | Próximos passos | ✅ Atualizado |
| EVENTS_SYSTEM.md | Sistema de eventos | ✅ Novo |
| TESTING_GUIDELINES.md | Guia de testes | ✅ OK |
| flows/sessions-tabs-orders.md | Fluxos de comandas | ✅ OK |
| cashier-architecture.md | Arquitetura do caixa | ✅ OK |
| kds-architecture.md | Arquitetura do KDS | ✅ OK |

---

## Atualizações Recentes (14/01/2026)

### Documentação Consolidada
- ✅ PRD.md atualizado para v3.1 (PostgreSQL 18, estrutura corrigida)
- ✅ TECH_DEBT.md atualizado com TODOs resolvidos
- ✅ NEXT_STEPS.md reescrito com prioridades atuais
- ✅ Documentos obsoletos removidos (SITUATION, RECOVERY, MERGE)

### Implementações Completadas
- ✅ Sistema de eventos de domínio (`src/server/events.rs`)
- ✅ Validação CIDR (`match_cidr()`)
- ✅ Correção de `unwrap()` em código de produção
- ✅ `customer_count` obtido da sessão ativa

---

## Proximos Passos

### Prioridade Alta
1. **Testes E2E com Playwright**: Automatizar testes de fluxos críticos
2. **HTTP-only Cookies**: Migrar JWT de localStorage para cookies seguros
3. **Carrinho de Pedidos**: Implementar funcionalidade completa (TODO em orders/mod.rs)

### Prioridade Média
4. **Modal de Detalhes do Item**: Navegação/modal no menu público
5. **Split de Conta**: Divisão de comanda por pessoas ou itens
6. **Relatórios/Dashboard**: Métricas de vendas, pedidos por período, itens populares
7. **HTTPS/TLS**: Configurar Traefik/Caddy como proxy reverso
8. **Melhorias UX**: Toasts de feedback, confirmações de ações destrutivas

### Prioridade Baixa (Futuro)
9. **KDS Streaming SSE**: Aguardando API Dioxus 0.7
10. **Mobile**: Builds Android/iOS com Dioxus Mobile
11. **Integração Fiscal**: NFC-e para Brasil
12. **Integração Pagamentos**: Gateway (PIX, cartões)
13. **QR Code Self-Service**: Cliente faz pedido pelo celular
14. **Grafana Dashboards**: Visualização de métricas Prometheus
