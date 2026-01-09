# Status do Projeto - Menu Digital

**Atualizado em:** 08/01/2026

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
| **functions** | 7 | Server Functions (auth, menu, tables, orders, kds, cashier, admin) | ✅ COMPLETO |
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
- `cashier.rs`: GetCashierTabs, ConfirmExternalPayment, ReopenTab, RequestPayment
- `admin.rs`: GetAdminCategories, CreateCategory, UpdateCategory, DeleteCategory, ToggleCategoryStatus, GetAdminMenuItems, CreateMenuItem, UpdateMenuItem, DeleteMenuItem, ToggleMenuItemAvailability, ToggleMenuItemFeatured, GetAdminUsers, GetAdminPersonas, CreateUser, UpdateUser, ToggleUserStatus, ResetUserPassword, DeleteUser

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

### Fase 8: Caixa - COMPLETO ✅
**Modo Conferência (Fase 1):**
- [x] Pagina Cashier refatorada
- [x] Server Functions: get_cashier_tabs, confirm_external_payment, reopen_tab, request_payment
- [x] Lista de comandas com filtros (aguardando, abertas, pagas)
- [x] Modal de confirmação de pagamento externo
- [x] Seleção opcional de forma de pagamento (estatísticas)
- [x] Reabrir comanda (até 30 min)
- [x] Fechamento automático de sessão/mesa

**Modo Completo (Fase 2):**
- [x] Server Functions: process_payment, update_tab_fees, get_tab_payments, cancel_payment, close_tab_unpaid
- [x] Múltiplas formas de pagamento (PIX, Crédito, Débito, Dinheiro, Voucher, Cortesia)
- [x] Suporte a parcelamento (1-12x)
- [x] Cálculo automático de troco
- [x] Pagamentos parciais (split payment)
- [x] Ajuste de taxa de serviço e descontos
- [x] Cancelamento de pagamentos
- [x] Fechamento sem pagamento (cortesia)

**Segurança (Fase 4):**
- [x] Transações atômicas (BEGIN...COMMIT)
- [x] Locks pessimistas (SELECT FOR UPDATE)
- [x] Validações de negócio (parcelas, troco, limites)
- [x] Arredondamento banker's rounding
- [x] Logging de auditoria
- [x] Fixture 014_payments.sql com cenários de teste
- [x] Documentação cashier-architecture.md

### Fase 9: Admin - COMPLETO ✅
- [x] Pagina Admin criada
- [x] Server Functions: CRUD categorias (get, create, update, delete, toggle)
- [x] Server Functions: CRUD menu items (get, create, update, delete, toggle availability/featured)
- [x] Server Functions: CRUD usuários (get, create, update, delete, toggle status, reset password)
- [x] Server Functions: get_admin_personas (para seleção de funções)
- [x] Página AdminCategories funcional (listagem, modal create/edit, toggle status, delete)
- [x] Página AdminMenu funcional (grid, filtros por categoria, modal create/edit, toggles, delete)
- [x] Página AdminUsers funcional (listagem, modal create/edit, toggle status, reset password, delete)
- [x] AdminSettings placeholder
- [ ] Configurações da unidade (futuro)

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
| **Proteção por Role nas páginas** | ✅ |
| **Proteção por Persona nas páginas** | ✅ |
| **validate_auth em todas Server Functions** | ✅ |

### Validação de Autenticação em Server Functions (09/01/2026)

Todas as server functions que requerem autenticação agora usam `validate_auth()`:

| Arquivo | Funções | Validadas | Notas |
|---------|---------|-----------|-------|
| `orders.rs` | 7 | 7 | 1 delega para outra |
| `tables.rs` | 7 | 7 | 1 delega para outra |
| `kds.rs` | 7 | 7 | Todas diretas |
| `admin.rs` | 20 | 20 | Todas diretas |
| `cashier.rs` | 11 | 11 | Todas diretas |
| `menu.rs` | 5 | 0 | Públicas (cardápio) |

**Padrão aplicado:**
1. Primeiro parâmetro: `access_token: String`
2. Validação: `let auth = validate_auth(&access_token).await?;`
3. Queries SQL: `WHERE ... AND tenant_id = $X` usando `auth.tenant_id`
4. Erro: "não encontrado ou acesso negado" quando registro não pertence ao tenant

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
| **Total de Testes** | 195 | ✅ PASSANDO |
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

### Cobertura de Testes

| Área | Cobertura | Observação |
|------|-----------|------------|
| Models/Enums (shared) | ✅ Alta | Parsing, serialization, validações |
| JWT/Auth Services | ✅ Alta | Tokens, hashing, claims |
| Permissions/RBAC | ✅ Alta | Hierarquia de roles, permissões |
| Configuration | ✅ Alta | Env vars, validações |
| Cashier Functions | ✅ Alta | Validações, cálculos, roles |
| Persona Access | ✅ Alta | Testes de integração |
| **Repositories** | ❌ Nenhuma | Requer banco de dados |
| **Services (business)** | ❌ Nenhuma | Requer mocks/integração |
| **Components UI** | ❌ Nenhuma | Dioxus components |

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

### Prioridade Alta
1. **Admin Configurações**: Configurações da unidade (modo caixa, taxas de serviço, horários)
2. **PaymentModal UI**: Interface para processamento de pagamentos (Modo Completo)
   - Modal de seleção de forma de pagamento
   - Input de valor recebido para dinheiro
   - Seleção de parcelas para crédito
   - Visualização de troco

### Prioridade Média
3. **Split de Conta**: Divisão de comanda por pessoas ou itens
4. **Relatórios/Dashboard**: Métricas de vendas, pedidos por período, itens populares
5. **Testes de Integração**: Server Functions com banco de dados de teste
6. **Melhorias UX**: Toasts de feedback, confirmações de ações destrutivas

### Prioridade Baixa (Futuro)
7. **Mobile**: Builds Android/iOS com Dioxus Mobile
8. **Integração Fiscal**: NFC-e para Brasil
9. **Integração Pagamentos**: Gateway (PIX, cartões)
10. **QR Code Self-Service**: Cliente faz pedido pelo celular
