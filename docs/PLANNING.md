# Planejamento de Desenvolvimento — Menu Digital
**Atualizado:** 2026-03-20
**Status geral:** Backend completo · Frontend ~85% · Sistema funcional para restaurantes

---

## Estado Atual (Análise de Gap)

### Backend (packages/api) — COMPLETO
Todos os serviços, repositórios e modelos estão implementados. As server functions cobrem os fluxos principais:

| Área | Server Functions | Status |
|------|-----------------|--------|
| Auth | login, logout, session, refresh | ✅ |
| Admin | categories CRUD, menu items CRUD, users CRUD, unit settings | ✅ |
| Tables | get, open/close session, free table, get tab, summary | ✅ |
| Orders | create, get, list active, update status, summary | ✅ |
| KDS | get orders, start prep, mark ready, mark delivered, item ready | ✅ |
| Cashier | get tabs, tab details, process payment, cancel, receipt, fees | ✅ |
| Menu | public menu SSR, categories, items, search | ✅ |

### Frontend (packages/ui) — ~85% COMPLETO

| Página/Rota | Status | Observação |
|-------------|--------|------------|
| `/` Landing | ✅ | 941 linhas, completa |
| `/menu/:slug` | ✅ | SSR, SEO, 690 linhas |
| `/login` | ✅ | Auth com cookies |
| `/dashboard` | ⚠️ STUB | 44 linhas, dados hardcoded |
| `/tables` | ✅ | Painel garçom completo |
| `/orders` e `/orders/new/:tab_id` | ✅ | 887 linhas |
| `/kds` e `/kds/expedition` | ✅ | 497 linhas |
| `/cashier` | ✅ | 1511 linhas, pagamento completo |
| `/admin/categories` | ✅ | CRUD completo |
| `/admin/menu` | ✅ | CRUD completo |
| `/admin/users` | ✅ | CRUD completo |
| `/admin/settings` | ✅ | Configurações de unidade |

### Gaps Críticos (sistema não configurável via UI)

Os serviços existem no backend mas **não há server functions nem páginas UI** para:

1. **Áreas e Mesas (Admin)** — Admin não pode criar/editar áreas e mesas pela UI. Depende de fixtures SQL.
2. **QR Codes (Admin)** — Modo bar/pub não funciona sem gestão de pulseiras/QR.
3. **Dashboard com dados reais** — Mostra valores fictícios hardcoded.
4. **Convites (Invites)** — `invite_service.rs` existe mas nenhuma UI.
5. **Tags (Admin)** — `tag_repository.rs` (408 linhas) existe mas nenhuma UI.
6. **Operações de comanda**: merge, split, transfer — `tab_service.rs` (813 linhas) implementado mas não exposto via server functions.
7. **Platform Admin Panel** — `platform_admin` não tem painel para gerenciar tenants.

---

## Fases Pendentes

### Fase A — Admin Completo (CRÍTICO para setup do estabelecimento)

**Objetivo:** Permitir que um admin configure o estabelecimento 100% via UI sem tocar SQL.

#### A.1 — Gestão de Áreas e Mesas

**Backend** — Adicionar em `packages/api/src/functions/admin.rs`:
```
get_admin_areas(unit_id) -> Vec<AdminArea>
create_area(unit_id, name, description) -> AdminArea
update_area(area_id, ...) -> AdminArea
delete_area(area_id)
toggle_area_status(area_id, active)

get_admin_tables(unit_id) -> Vec<AdminTable>
create_table(unit_id, area_id, number, capacity) -> AdminTable
update_table(table_id, ...) -> AdminTable
delete_table(table_id)
toggle_table_status(table_id, active)
```

**Frontend** — Adicionar 2 rotas e páginas:
- `/admin/areas` — `AdminAreas` component
- `/admin/tables` — `AdminTables` component

**Router** — Adicionar em `packages/ui/src/router.rs`:
```rust
#[route("/admin/areas")]
AdminAreas {},
#[route("/admin/tables")]
AdminTables {},
```

**Sidebar** — Adicionar links no menu de navegação admin.

#### A.2 — Gestão de QR Codes

**Backend** — Criar `packages/api/src/functions/qr_codes.rs`:
```
get_admin_qr_codes(unit_id, filters) -> Vec<AdminQrCode>
create_qr_code_batch(unit_id, quantity, category, type) -> Vec<AdminQrCode>
activate_qr_code(qr_id)
deactivate_qr_code(qr_id)
delete_qr_code(qr_id)
lookup_qr_code(code) -> AdminQrCode  // para garçom escanear
bind_qr_to_tab(qr_hash, customer_name, customer_document) -> Tab
```

**Frontend** — Nova página:
- `/admin/qr-codes` — `AdminQrCodes` component (list, batch create, status management)

---

### Fase B — Dashboard Real

**Objetivo:** Substituir o stub com dados reais da unidade.

#### B.1 — Server Function de Métricas

**Backend** — Adicionar em `packages/api/src/functions/`:
```
get_dashboard_stats(unit_id) -> DashboardStats {
    tables_occupied: u32,
    tables_total: u32,
    active_orders: u32,
    open_tabs: u32,
    revenue_today: Decimal,
    revenue_this_week: Decimal,
    pending_orders: u32,  // aguardando KDS
}
```

**Frontend** — Reescrever `packages/ui/src/pages/dashboard/mod.rs` conectando à server function.

---

### Fase C — Operações Avançadas de Comanda

**Objetivo:** Operações complexas que o PRD descreve (merge, split, transfer).

#### C.1 — Merge e Split de Comandas (Caixa)

**Backend** — Adicionar em `packages/api/src/functions/cashier.rs`:
```
merge_tabs(target_tab_id, source_tab_ids: Vec<String>)
split_tab(tab_id) -> Tab  // cria nova tab
transfer_tab_items(from_tab_id, to_tab_id, item_ids: Vec<String>)
```

**Frontend** — Modal de merge/split no painel cashier.

#### C.2 — Transferência de Mesa (Garçom)

**Backend** — Adicionar em `packages/api/src/functions/tables.rs`:
```
transfer_table_session(session_id, to_table_id, reason)
```

**Frontend** — Botão de transferência na página de mesas.

#### C.3 — Gestão de Tags

**Backend** — Adicionar em `packages/api/src/functions/admin.rs`:
```
get_admin_tags(unit_id) -> Vec<AdminTag>
create_tag(unit_id, name, color) -> AdminTag
update_tag(tag_id, ...) -> AdminTag
delete_tag(tag_id)
```

**Frontend** — Nova página `/admin/tags` — `AdminTags` component.

#### C.4 — Convites de Usuários

**Backend** — Criar `packages/api/src/functions/invites.rs` ou adicionar em `admin.rs`:
```
send_invite(unit_id, email, persona_id) -> Invite
get_pending_invites(unit_id) -> Vec<Invite>
cancel_invite(invite_id)
resend_invite(invite_id)
```

**Frontend** — Adicionar aba "Convites" na página `/admin/users`.

---

### Fase D — Platform Admin Panel

**Objetivo:** Painel para `platform_admin` gerenciar tenants do SaaS.

#### D.1 — Tenant Management

**Backend** — Criar `packages/api/src/functions/platform.rs`:
```
get_platform_tenants() -> Vec<PlatformTenant>
create_tenant(name, slug, plan) -> Tenant
update_tenant(tenant_id, ...) -> Tenant
toggle_tenant_status(tenant_id, active)
get_platform_stats() -> PlatformStats
```

**Frontend** — Novas rotas com layout separado:
```
/platform/dashboard  — PlatformDashboard
/platform/tenants    — PlatformTenants (CRUD)
/platform/tenants/:id — PlatformTenantDetail
```

**Router** — Nova seção no router com layout dedicado para plataforma.

---

### Fase E — Relatórios e Analytics (PRD Fase 11)

**Objetivo:** Analytics para tomada de decisão do tenant admin.

- Relatório de vendas (por dia/semana/mês)
- Top itens mais vendidos
- Tempo médio de preparo (KDS metrics)
- Taxa de ocupação de mesas
- Relatório por garçom

**Backend** — Novas server functions de analytics (queries agregadas no PostgreSQL).
**Frontend** — Nova seção `/reports/*` com gráficos (biblioteca a definir — possivelmente Chart.js via web component ou pure Tailwind).

---

### Fase F — App Mobile (PRD Fase 10)

**Objetivo:** App nativo para funcionários (garçom, cozinha).

- Package `packages/mobile/` já existe como placeholder
- Dioxus Mobile para Android/iOS
- Funcionalidades: garçom (mesas, pedidos), KDS mobile, QR scan nativo
- Autenticação compartilhada com o backend existente

---

### Fase G — Integração Fiscal (PRD Fase 12)

**Objetivo:** Emissão de nota fiscal eletrônica.

- NFC-e / SAT (mercado brasileiro)
- Integração com provedor fiscal (a definir)
- Configuração por tenant (CNPJ, certificado digital)

---

## Ordem de Implementação Recomendada

```
Fase A (Admin Completo)
  └── A.1 Áreas & Mesas     ← desbloqueia: admin pode configurar o salão
  └── A.2 QR Codes           ← desbloqueia: modo bar/pub funciona

Fase B (Dashboard Real)     ← rápida, alto impacto visual

Fase C (Operações Avançadas)
  └── C.1 Merge/Split        ← importante para restaurantes
  └── C.2 Transfer Mesa      ← importante para restaurantes
  └── C.3 Tags               ← baixa prioridade, cosmético
  └── C.4 Invites            ← melhora UX de onboarding

Fase D (Platform Admin)     ← necessário para vender o SaaS

Fase E (Relatórios)         ← PRD Fase 11

Fase F (Mobile)             ← PRD Fase 10

Fase G (Fiscal)             ← PRD Fase 12
```

---

## Padrões de Implementação

### Server Function (backend)
```rust
// packages/api/src/functions/admin.rs
#[server]
pub async fn get_admin_areas(unit_id: String) -> Result<Vec<AdminArea>, ServerFnError> {
    use crate::{db::get_pool, repositories::area_repository, middleware::auth::extract_auth};
    use uuid::Uuid;

    let auth = extract_auth().await?;
    let unit_uuid = Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID inválido"))?;
    let tenant_id = auth.require_tenant()?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // usa repositório existente
    let areas = area_repository::find_by_unit(pool, tenant_id, unit_uuid)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(areas.into_iter().map(AdminArea::from).collect())
}
```

### Nova Página Frontend
```rust
// packages/ui/src/pages/admin/mod.rs (adicionar ao arquivo existente)
#[component]
pub fn AdminAreas() -> Element {
    use_auth_guard_with_role("manager");
    // ...usar padrão existente das outras páginas admin
}
```

### Nova Rota
```rust
// packages/ui/src/router.rs
#[route("/admin/areas")]
AdminAreas {},
```

### Sidebar Link
```rust
// packages/ui/src/components/layout/sidebar.rs
// adicionar link para nova rota no bloco de admin
```

---

## Critério de "Sistema Funcional"

O sistema estará **totalmente funcional** para um restaurante quando:

- [x] Auth completo com roles
- [x] Cardápio público SSR
- [x] Painel garçom (mesas + pedidos)
- [x] KDS (cozinha + bar + expedição)
- [x] Caixa (pagamento + recibo)
- [x] Admin (cardápio + usuários + settings)
- [ ] **Admin criar áreas e mesas via UI** (Fase A.1)
- [ ] **Dashboard com dados reais** (Fase B.1)

Para o **modo bar/pub**:
- [ ] Admin gerenciar QR codes/pulseiras (Fase A.2)
- [ ] Garçom escanear QR e vincular comanda (Fase A.2)
