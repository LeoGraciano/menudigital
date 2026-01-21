# Plano de Implementacao - Menu Digital

**Data:** 06/01/2026  
**Versao:** 1.0  
**Última atualização:** 14/01/2026

> ⚠️ **NOTA:** Este documento é um plano histórico. Algumas fases já foram implementadas.
> Para status atual, consulte [STATUS.md](./STATUS.md) e [NEXT_STEPS.md](./NEXT_STEPS.md).

---

## Resumo do Estado Atual

### Implementado (85%)
- **Server-side:** 74 arquivos (models, repositories, services, functions)
- **Componentes UI:** 20+ componentes funcionais
- **Server Functions:** 21 funcoes conectadas ao banco
- **Stores:** auth, cart, orders
- **Paginas funcionais:** Login, Menu Publico, Tables, Orders, KDS, Cashier

### Pendente (15%)
- Dashboard com dados reais (atualmente mockado) ⚠️ **AINDA PENDENTE**
- Admin CRUD pages (Menu, Categorias, Usuarios, Settings) ⚠️ **AINDA PENDENTE**
- NewOrder com carrinho funcional ✅ **IMPLEMENTADO** (ver `src/pages/orders/mod.rs`)
- Integracao de pagamentos real no Cashier ⚠️ **AINDA PENDENTE**

---

## Fase 1: Dashboard com Dados Reais

**Objetivo:** Substituir dados mockados por consultas reais ao banco.

### 1.1 Criar Server Functions para Dashboard

**Arquivo:** `src/server/functions/dashboard.rs`

```rust
#[server(GetDashboardStats)]
pub async fn get_dashboard_stats(unit_id: String) -> Result<DashboardStats, ServerFnError>

#[server(GetRecentActivity)]
pub async fn get_recent_activity(unit_id: String, limit: i32) -> Result<Vec<ActivityItem>, ServerFnError>

#[server(GetDailyRevenue)]
pub async fn get_daily_revenue(unit_id: String) -> Result<DailyRevenue, ServerFnError>
```

### 1.2 Modelos Necessarios

**Arquivo:** `src/shared/models/dashboard.rs`

```rust
pub struct DashboardStats {
    pub occupied_tables: i32,
    pub total_tables: i32,
    pub active_orders: i32,
    pub open_tabs: i32,
    pub daily_revenue: Decimal,
}

pub struct ActivityItem {
    pub id: String,
    pub activity_type: ActivityType,
    pub description: String,
    pub timestamp: String,
}

pub enum ActivityType {
    OrderCreated,
    OrderReady,
    TabClosed,
    TableOpened,
}
```

### 1.3 Atualizar Pagina Dashboard

**Arquivo:** `src/pages/dashboard/mod.rs`

- Usar `use_resource` para carregar stats
- Adicionar loading states com Skeleton
- Implementar refresh automatico (polling 30s)
- Adicionar grafico de faturamento (opcional)

### Arquivos a Modificar/Criar
1. `src/server/functions/mod.rs` - adicionar mod dashboard
2. `src/server/functions/dashboard.rs` - novo
3. `src/shared/models/mod.rs` - adicionar mod dashboard
4. `src/shared/models/dashboard.rs` - novo
5. `src/pages/dashboard/mod.rs` - refatorar

---

## Fase 2: NewOrder com Carrinho Funcional ✅ **IMPLEMENTADO**

**Status:** ✅ Carrinho funcional implementado
- `src/stores/cart.rs` - Store de carrinho completo
- `src/pages/orders/mod.rs` - NewOrder com carrinho funcional
- `src/app.rs` - CartProvider adicionado

**Objetivo:** Implementar fluxo completo de criacao de pedidos.

### 2.1 Melhorar Cart Store

**Arquivo:** `src/stores/cart.rs`

O store ja existe, verificar se possui:
- add_item(item, quantity, notes, customizations)
- remove_item(index)
- update_quantity(index, quantity)
- clear()
- get_total()
- get_items()

### 2.2 Criar Server Function para Envio

**Arquivo:** `src/server/functions/orders.rs`

Adicionar:
```rust
#[server(CreateOrderFromCart)]
pub async fn create_order_from_cart(
    tab_id: String,
    items: Vec<CartItemRequest>,
) -> Result<OrderResponse, ServerFnError>

pub struct CartItemRequest {
    pub menu_item_id: String,
    pub quantity: i32,
    pub notes: Option<String>,
    pub customizations: Vec<String>,
}
```

### 2.3 Refatorar Pagina NewOrder

**Arquivo:** `src/pages/orders/mod.rs`

Implementar:
1. Grid de itens do menu com busca
2. Carrinho lateral/inferior com itens selecionados
3. Botao de adicionar com quantidade
4. Modal de customizacoes (opcional)
5. Botao "Enviar Pedido" que chama server function
6. Feedback de sucesso/erro
7. Navegacao de volta apos sucesso

### 2.4 Componentes Necessarios

Criar:
- `src/components/orders/cart_sidebar.rs`
- `src/components/orders/menu_item_selector.rs`
- `src/components/orders/quantity_selector.rs`

### Arquivos a Modificar/Criar
1. `src/stores/cart.rs` - verificar/completar
2. `src/server/functions/orders.rs` - adicionar CreateOrderFromCart
3. `src/pages/orders/mod.rs` - refatorar NewOrder
4. `src/components/orders/mod.rs` - adicionar novos
5. `src/components/orders/cart_sidebar.rs` - novo
6. `src/components/orders/menu_item_selector.rs` - novo
7. `src/components/orders/quantity_selector.rs` - novo

---

## Fase 3: Admin - CRUD de Categorias

**Objetivo:** Implementar gestao completa de categorias.

### 3.1 Server Functions

**Arquivo:** `src/server/functions/admin.rs` (novo)

```rust
// Categorias
#[server(GetAdminCategories)]
pub async fn get_admin_categories(unit_id: String) -> Result<Vec<CategoryAdmin>, ServerFnError>

#[server(CreateCategory)]
pub async fn create_category(data: CreateCategoryRequest) -> Result<Category, ServerFnError>

#[server(UpdateCategory)]
pub async fn update_category(id: String, data: UpdateCategoryRequest) -> Result<Category, ServerFnError>

#[server(DeleteCategory)]
pub async fn delete_category(id: String) -> Result<(), ServerFnError>

#[server(ReorderCategories)]
pub async fn reorder_categories(unit_id: String, order: Vec<String>) -> Result<(), ServerFnError>
```

### 3.2 Pagina AdminCategories

**Arquivo:** `src/pages/admin/categories.rs`

Implementar:
1. Lista de categorias com drag-and-drop para reordenar
2. Botao "Nova Categoria"
3. Modal de criacao/edicao
4. Confirmacao de exclusao
5. Toggle ativo/inativo
6. Indicador de itens por categoria

### 3.3 Componentes

- `src/components/admin/category_form.rs`
- `src/components/admin/category_list.rs`
- `src/components/ui/confirm_dialog.rs`

### Arquivos a Modificar/Criar
1. `src/server/functions/mod.rs` - adicionar mod admin
2. `src/server/functions/admin.rs` - novo
3. `src/pages/admin/mod.rs` - separar em arquivos
4. `src/pages/admin/categories.rs` - novo
5. `src/components/admin/mod.rs` - novo
6. `src/components/admin/category_form.rs` - novo
7. `src/components/ui/confirm_dialog.rs` - novo

---

## Fase 4: Admin - CRUD de Menu Items

**Objetivo:** Implementar gestao completa de itens do cardapio.

### 4.1 Server Functions

**Arquivo:** `src/server/functions/admin.rs`

Adicionar:
```rust
#[server(GetAdminMenuItems)]
pub async fn get_admin_menu_items(
    unit_id: String,
    category_id: Option<String>,
) -> Result<Vec<MenuItemAdmin>, ServerFnError>

#[server(CreateMenuItem)]
pub async fn create_menu_item(data: CreateMenuItemRequest) -> Result<MenuItem, ServerFnError>

#[server(UpdateMenuItem)]
pub async fn update_menu_item(id: String, data: UpdateMenuItemRequest) -> Result<MenuItem, ServerFnError>

#[server(DeleteMenuItem)]
pub async fn delete_menu_item(id: String) -> Result<(), ServerFnError>

#[server(ToggleMenuItemAvailability)]
pub async fn toggle_menu_item_availability(id: String) -> Result<bool, ServerFnError>

#[server(UploadMenuItemImage)]
pub async fn upload_menu_item_image(id: String, image_data: Vec<u8>) -> Result<String, ServerFnError>
```

### 4.2 Pagina AdminMenu

**Arquivo:** `src/pages/admin/menu.rs`

Implementar:
1. Filtro por categoria
2. Busca por nome
3. Grid/Lista de itens
4. Toggle rapido de disponibilidade
5. Modal de criacao/edicao completo
6. Upload de imagem
7. Gestao de tags
8. Preco e preco promocional

### 4.3 Componentes

- `src/components/admin/menu_item_form.rs`
- `src/components/admin/menu_item_card.rs`
- `src/components/ui/image_upload.rs`
- `src/components/ui/price_input.rs`

### Arquivos a Modificar/Criar
1. `src/server/functions/admin.rs` - adicionar funcoes
2. `src/pages/admin/menu.rs` - novo
3. `src/components/admin/menu_item_form.rs` - novo
4. `src/components/admin/menu_item_card.rs` - novo
5. `src/components/ui/image_upload.rs` - novo
6. `src/components/ui/price_input.rs` - novo

---

## Fase 5: Admin - Gestao de Usuarios

**Objetivo:** CRUD de usuarios do estabelecimento.

### 5.1 Server Functions

**Arquivo:** `src/server/functions/admin.rs`

Adicionar:
```rust
#[server(GetUsers)]
pub async fn get_users(tenant_id: String) -> Result<Vec<UserAdmin>, ServerFnError>

#[server(CreateUser)]
pub async fn create_user(data: CreateUserRequest) -> Result<User, ServerFnError>

#[server(UpdateUser)]
pub async fn update_user(id: String, data: UpdateUserRequest) -> Result<User, ServerFnError>

#[server(DeactivateUser)]
pub async fn deactivate_user(id: String) -> Result<(), ServerFnError>

#[server(ResetUserPassword)]
pub async fn reset_user_password(id: String) -> Result<String, ServerFnError>
```

### 5.2 Pagina AdminUsers

**Arquivo:** `src/pages/admin/users.rs`

Implementar:
1. Lista de usuarios com filtro por role
2. Status ativo/inativo
3. Modal de criacao com roles disponiveis
4. Edicao de dados e permissoes
5. Reset de senha
6. Desativacao (soft delete)

### 5.3 Componentes

- `src/components/admin/user_form.rs`
- `src/components/admin/user_list.rs`
- `src/components/admin/role_selector.rs`

### Arquivos a Modificar/Criar
1. `src/server/functions/admin.rs` - adicionar funcoes
2. `src/pages/admin/users.rs` - novo
3. `src/components/admin/user_form.rs` - novo
4. `src/components/admin/user_list.rs` - novo
5. `src/components/admin/role_selector.rs` - novo

---

## Fase 6: Admin - Configuracoes

**Objetivo:** Configuracoes do estabelecimento.

### 6.1 Server Functions

**Arquivo:** `src/server/functions/admin.rs`

Adicionar:
```rust
#[server(GetTenantSettings)]
pub async fn get_tenant_settings(tenant_id: String) -> Result<TenantSettings, ServerFnError>

#[server(UpdateTenantSettings)]
pub async fn update_tenant_settings(data: UpdateTenantSettingsRequest) -> Result<(), ServerFnError>

#[server(GetUnitSettings)]
pub async fn get_unit_settings(unit_id: String) -> Result<UnitSettings, ServerFnError>

#[server(UpdateUnitSettings)]
pub async fn update_unit_settings(data: UpdateUnitSettingsRequest) -> Result<(), ServerFnError>
```

### 6.2 Pagina AdminSettings

**Arquivo:** `src/pages/admin/settings.rs`

Implementar:
1. Dados do estabelecimento (nome, CNPJ, logo)
2. Configuracoes de operacao (horario, taxa servico)
3. Configuracoes de KDS (tempos de alerta)
4. Configuracoes de impressao
5. Integracao com pagamentos (futuro)

### Arquivos a Modificar/Criar
1. `src/server/functions/admin.rs` - adicionar funcoes
2. `src/pages/admin/settings.rs` - novo
3. `src/components/admin/settings_form.rs` - novo

---

## Fase 7: Cashier - Pagamentos Reais

**Objetivo:** Integrar fechamento de comanda com banco de dados.

### 7.1 Server Functions

**Arquivo:** `src/server/functions/cashier.rs` (novo)

```rust
#[server(GetTabDetails)]
pub async fn get_tab_details(tab_id: String) -> Result<TabDetailsResponse, ServerFnError>

#[server(CloseTab)]
pub async fn close_tab(data: CloseTabRequest) -> Result<ClosedTabResponse, ServerFnError>

#[server(SplitTab)]
pub async fn split_tab(data: SplitTabRequest) -> Result<Vec<TabDetailsResponse>, ServerFnError>

#[server(ApplyDiscount)]
pub async fn apply_discount(tab_id: String, discount: DiscountRequest) -> Result<TabDetailsResponse, ServerFnError>
```

### 7.2 Refatorar PaymentModal

Modificar `src/pages/cashier/mod.rs`:
- Carregar dados reais do tab
- Calcular taxa de servico dinamicamente
- Registrar pagamento no banco
- Fechar sessao da mesa
- Imprimir recibo (futuro)

### Arquivos a Modificar/Criar
1. `src/server/functions/mod.rs` - adicionar mod cashier
2. `src/server/functions/cashier.rs` - novo
3. `src/pages/cashier/mod.rs` - refatorar PaymentModal
4. `src/shared/models/payment.rs` - novo

---

## Ordem de Implementacao Recomendada

### Prioridade Alta (Funcionalidade Core)
1. **Fase 2:** NewOrder com Carrinho - essencial para operacao
2. **Fase 1:** Dashboard com Dados Reais - visibilidade operacional
3. **Fase 7:** Cashier Pagamentos Reais - fechamento de comandas

### Prioridade Media (Gestao)
4. **Fase 3:** Admin Categorias - base para itens
5. **Fase 4:** Admin Menu Items - gestao do cardapio
6. **Fase 5:** Admin Usuarios - gestao de acesso

### Prioridade Baixa (Melhorias)
7. **Fase 6:** Admin Settings - configuracoes

---

## Estimativa de Complexidade

| Fase | Arquivos Novos | Arquivos Modificados | Complexidade |
|------|----------------|---------------------|--------------|
| 1. Dashboard | 2 | 3 | Baixa |
| 2. NewOrder | 4 | 3 | Media |
| 3. Admin Categorias | 4 | 2 | Media |
| 4. Admin Menu | 5 | 2 | Alta |
| 5. Admin Usuarios | 4 | 2 | Media |
| 6. Admin Settings | 2 | 2 | Baixa |
| 7. Cashier | 2 | 2 | Media |

**Total estimado:** ~25 arquivos novos, ~18 arquivos modificados

---

## Dependencias entre Fases

```
Fase 2 (NewOrder) ──────────────────────────────┐
                                                │
Fase 1 (Dashboard) ─────────────────────────────┼──> Sistema Operacional
                                                │
Fase 7 (Cashier) ───────────────────────────────┘

Fase 3 (Categorias) ────┐
                        ├──> Fase 4 (Menu Items) ──> Sistema de Gestao
Fase 5 (Usuarios) ──────┤
                        │
Fase 6 (Settings) ──────┘
```

---

## Proximos Passos Imediatos

1. Confirmar ordem de prioridade com stakeholders
2. Iniciar **Fase 2: NewOrder com Carrinho** (impacto operacional imediato)
3. Em paralelo, preparar **Fase 1: Dashboard** (consultas simples)
4. Testar fluxo completo antes de avancar para Admin

---

## Notas Tecnicas

### Padrao de Server Functions
Todas as server functions devem:
- Validar autenticacao via middleware
- Verificar isolamento multi-tenant
- Retornar `ServerFnError` com mensagens amigaveis
- Usar transacoes para operacoes compostas

### Padrao de Componentes
Todos os componentes devem:
- Ter loading states (Skeleton)
- Ter error states com retry
- Ser responsivos (mobile-first)
- Usar o design system existente (ui/*)

### Padrao de Stores
Todos os stores devem:
- Usar Signals do Dioxus
- Ter Provider component
- Ter hook `use_*` para acesso
- Persistir estado quando necessario (localStorage)
