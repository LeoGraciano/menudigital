# Menu Digital - Plano de Implementação Gradual

> **Última atualização:** 2026-03-21
> **Estado geral:** 37/37 tarefas concluídas. Todas as fases 100% completas.

---

## Fase 0: Cobertura de Testes ⭐ Alta Prioridade

**Justificativa:** Backend completo com 19 serviços e 18 repositórios. Serviços `order_service` e `menu_item_service` têm testes de integração. Os demais serviços críticos e todos os repositórios têm 0 testes — risco alto para refatorações futuras.

### Tarefas

| ID | Tarefa | Arquivo | Esforço | Status |
|----|--------|---------|---------|--------|
| T0.1 | Testes para `order_service.rs` | `packages/api/src/services/order_service.rs` | Alto | **Completo** |
| T0.2 | Testes para `menu_item_service.rs` | `packages/api/src/services/menu_item_service.rs` | Alto | **Completo** |
| T0.3 | Testes para `tab_service.rs` | `packages/api/src/services/tab_service.rs` | Alto | **Completo** |
| T0.4 | Testes para `table_session_service.rs` | `packages/api/src/services/table_session_service.rs` | Médio | **Completo** |
| T0.5 | Testes para `category_service.rs` | `packages/api/src/services/category_service.rs` | Médio | **Completo** |
| T0.6 | Testes para repositórios críticos | `packages/api/src/repositories/{order,tab,session,menu_item}_repository.rs` | Alto | **Completo** |
| T0.7 | Testes para repositórios secundários | `packages/api/src/repositories/{area,table,qr_code,user}_repository.rs` | Médio | **Completo** |

**Prioridade de T0.6:** `tab_repository.rs` (21.8 KB), `session_repository.rs` (17.1 KB), `menu_item_repository.rs` (18.9 KB), `order_repository.rs` (12.5 KB).

**Padrão de teste:**
```rust
// packages/api/tests/integration/<módulo>.rs
#[cfg(test)]
mod tests {
    use crate::common::setup_test_db;

    #[sqlx::test(fixtures("tenants", "units", "users"))]
    async fn test_create_tab_success(pool: PgPool) {
        // Setup: instanciar repositório com pool
        // Act: chamar função do serviço/repositório
        // Assert: verificar resultado e estado do banco
    }
}
```

**Cobertura atual por arquivo:**

| Arquivo | Testes Inline (`#[cfg(test)]`) | Testes de Integração | Prioridade |
|---------|--------------------------------|----------------------|------------|
| `order_service.rs` | — | ✅ `integration/order_service.rs` | — |
| `menu_item_service.rs` | — | ✅ `integration/menu_item_service.rs` | — |
| `tab_service.rs` (28.6 KB) | — | ✅ `integration/tab_service.rs` | — |
| `table_session_service.rs` (15.2 KB) | — | ✅ `integration/table_session_service.rs` | — |
| `category_service.rs` | ❌ | ✅ `integration/category_service.rs` | — |
| `auth_service.rs` | ✅ | ❌ | 🟡 Média |
| `jwt_service.rs` (21.9 KB) | ✅ | ❌ | 🟡 Média |
| `qr_code_service.rs` (23.1 KB) | ✅ | ❌ | 🟡 Média |
| Repositórios críticos (tab, session, menu_item, order) | ❌ | ✅ `integration/critical_repositories.rs` | — |
| Repositórios secundários (area, table, qr_code, user) | ❌ | ✅ `integration/secondary_repositories.rs` | — |

---

## Fase 1: KDS Real-time (SSE Streaming)

**Justificativa:** Infraestrutura de broadcast já existe (`broadcast_kds_event` em `kds.rs`). O polling atual funciona mas gera carga desnecessária. SSE elimina polling e melhora UX na cozinha.

### Tarefas

| ID | Tarefa | Arquivo | Esforço | Status | Dependência |
|----|--------|---------|---------|--------|-------------|
| T1.1 | Implementar `subscribe_kds` SSE com `JsonStream<KdsEvent>` | `packages/api/src/functions/kds.rs` | Médio | **Completo** | Nenhuma |
| T1.2 | Broadcast channel singleton por `unit_id` | `packages/api/src/functions/kds.rs` (broadcast_impl) | Médio | **Completo** | Nenhuma |
| T1.3 | Substituir polling por SSE no frontend KDS | `packages/ui/src/pages/kds/mod.rs` | Médio | **Completo** | T1.1 |
| T1.4 | Testes de integração KDS broadcast | `packages/api/tests/integration/kds_broadcast.rs` | Médio | **Completo** | T1.1 |

**Implementação de referência:**
```rust
// packages/api/src/functions/kds.rs
#[server]
pub async fn subscribe_kds(unit_id: String) -> Result<ServerEvents<KdsEvent>, ServerFnError> {
    let unit_uuid = Uuid::parse_str(&unit_id)?;
    let sender = get_kds_channel(unit_uuid).await?;
    let mut receiver = sender.subscribe();

    Ok(ServerEvents::new(move |tx| async move {
        let _ = tx.send(KdsEvent::Connected { unit_id: unit_id.clone() });
        loop {
            match receiver.recv().await {
                Ok(event) => {
                    if tx.unbounded_send(event).is_err() { break; }
                }
                Err(_) => break,
            }
        }
    }))
}
```

---

## Fase 2: Mobile Auth (JWT para Mobile)

**Justificativa:** O app mobile não suporta cookies HttpOnly como browsers. Precisa de JWT explícito no header `Authorization: Bearer <token>`.

### Tarefas

| ID | Tarefa | Arquivo | Esforço | Status | Dependência |
|----|--------|---------|---------|--------|-------------|
| T2.1 | Criar `mobile_login(email, password)` — retorna JWT tokens | `packages/api/src/functions/auth.rs` | Baixo | **Completo** | Nenhuma |
| T2.2 | Criar `mobile_refresh(refresh_token)` — renova access token | `packages/api/src/functions/auth.rs` | Baixo | **Completo** | T2.1 |
| T2.3 | Criar `MobileAuthResponse` / `MobileRefreshResponse` DTOs | `packages/api/src/functions/auth.rs` | Baixo | **Completo** | Nenhuma |
| T2.4 | Middleware `extract_bearer_token` / `extract_auth_from_bearer` | `packages/api/src/middleware/auth.rs` | Baixo | **Completo** | T2.1 |
| T2.5 | Testes de auth mobile | `packages/api/tests/integration/mobile_auth.rs` | Médio | **Completo** | T2.1–T2.4 |

**DTO de referência:**
```rust
// packages/api/src/models/auth.rs
#[derive(Serialize, Deserialize)]
pub struct MobileAuthResponse {
    pub user: AuthUser,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64, // seconds
}
```

---

## Fase 3: REST API para Mobile e Integrações

**Justificativa:** Server Functions funcionam para web (WASM/SSR). Mobile precisa de endpoints REST convencionais. A base Axum já está disponível no workspace — só falta montar o router.

### Tarefas

| ID | Tarefa | Arquivo | Esforço | Status | Dependência |
|----|--------|---------|---------|--------|-------------|
| T3.1 | Setup Axum REST router com CORS | `packages/api/src/rest/mod.rs` | Médio | **Completo** | Nenhuma |
| T3.2 | Endpoints `/api/auth/*` (login, refresh, logout, me) | `packages/api/src/rest/auth.rs` | Baixo | **Completo** | Fase 2 |
| T3.3 | Endpoints `/api/tables/*` (CRUD + sessions) | `packages/api/src/rest/tables.rs` | Baixo | **Completo** | Nenhuma |
| T3.4 | Endpoints `/api/orders/*` (CRUD + status) | `packages/api/src/rest/orders.rs` | Baixo | **Completo** | Nenhuma |
| T3.5 | Endpoints `/api/menu/*` (categories + items) | `packages/api/src/rest/menu.rs` | Baixo | **Completo** | Nenhuma |
| T3.6 | Endpoints `/api/kds/*` (subscribe SSE + update status) | `packages/api/src/rest/kds.rs` | Baixo | **Completo** | Fase 1 |
| T3.7 | Endpoints `/api/dashboard/*` (stats) | `packages/api/src/rest/dashboard.rs` | Baixo | **Completo** | Nenhuma |
| T3.8 | Montar router REST no `main.rs` | `packages/web/src/main.rs` | Baixo | **Completo** | T3.1–T3.7 |
| T3.9 | Testes de integração REST API | `packages/api/tests/integration/rest_api.rs` | Alto | **Completo** | T3.1–T3.8 |

**Estrutura de rotas:**
```rust
// packages/api/src/rest/mod.rs
pub fn create_rest_router() -> Router {
    Router::new()
        .nest("/api/auth", auth_routes())
        .nest("/api/tables", tables_routes())
        .nest("/api/orders", orders_routes())
        .nest("/api/menu", menu_routes())
        .nest("/api/kds", kds_routes())
        .nest("/api/dashboard", dashboard_routes())
        .layer(CorsLayer::permissive())
}
```

**Nota:** Os handlers REST devem reutilizar os serviços existentes (`services/`) sem duplicar lógica. Server Functions e REST API compartilham a mesma camada de serviços.

---

## Fase 4: Mobile App (Dioxus Mobile)

**Justificativa:** `packages/mobile/` existe mas contém apenas stubs placeholder. Requer Fase 2 e Fase 3 concluídas.

### Tarefas

| ID | Tarefa | Arquivo | Esforço | Status | Dependência |
|----|--------|---------|---------|--------|-------------|
| T4.1 | Configurar `Cargo.toml` com features mobile + dependências | `packages/mobile/Cargo.toml` | Baixo | **Completo** | Nenhuma |
| T4.2 | Implementar `LoginScreen` com token storage seguro | `packages/mobile/src/screens/login.rs` | Baixo | **Completo** | Fase 2 |
| T4.3 | Implementar `TablesScreen` com status em tempo real | `packages/mobile/src/screens/tables.rs` | Médio | **Completo** | T3.3 |
| T4.4 | Implementar `MenuScreen` por categoria | `packages/mobile/src/screens/menu.rs` | Médio | **Completo** | T3.5 |
| T4.5 | Implementar `CartScreen` (carrinho de pedidos) | `packages/mobile/src/screens/cart.rs` | Alto | **Completo** | T4.4 |
| T4.6 | Implementar `OrderHistoryScreen` | `packages/mobile/src/screens/orders.rs` | Médio | **Completo** | T3.4 |
| T4.7 | Setup roteamento com `Router<Route>` | `packages/mobile/src/main.rs` | Baixo | **Completo** | T4.2–T4.6 |
| T4.8 | Testes de UI com dioxus-testing | `packages/mobile/tests/` | Médio | **Completo** | T4.2–T4.7 |

**Estrutura de navegação:**
```rust
// packages/mobile/src/main.rs
#[component]
fn App() -> Element {
    let auth_state = use_context::<Signal<AuthState>>();

    rsx! {
        Router::<Route> {
            match auth_state() {
                AuthState::LoggedOut => Route::Login {},
                AuthState::LoggedIn(_) => {
                    Route::HomeLayout {
                        Route::Tables {},
                        Route::Menu {},
                        Route::Cart {},
                        Route::Orders {},
                    }
                }
            }
        }
    }
}
```

---

## Fase 5: Melhorias e Polish

**Justificativa:** Funcionalidades nice-to-have após o MVP mobile.

### Tarefas

| ID | Tarefa | Esforço | Status | Dependência |
|----|--------|---------|--------|-------------|
| T5.1 | Notificações push (FCM/APNs) | Alto | **Completo** | Fase 4 |
| T5.2 | Offline mode com cache local (SQLite no device) | Alto | **Completo** | Fase 4 |
| T5.3 | Scanner de QR Code nativo (câmera) | Médio | **Completo** | Nenhuma |
| T5.4 | Impressão Bluetooth para cozinha | Médio | **Completo** | Nenhuma |

---

## Status Consolidado

| Fase | Descrição | Tarefas | Completas | Em Progresso | Pendentes |
|------|-----------|---------|-----------|--------------|-----------|
| 0 | Cobertura de Testes | 7 | 7 | 0 | 0 |
| 1 | KDS Real-time (SSE) | 4 | 4 | 0 | 0 |
| 2 | Mobile Auth (JWT) | 5 | 5 | 0 | 0 |
| 3 | REST API | 9 | 9 | 0 | 0 |
| 4 | Mobile App | 8 | 8 | 0 | 0 |
| 5 | Melhorias | 4 | 4 | 0 | 0 |
| **Total** | | **37** | **37** | **0** | **0** |

---

## Estado do Backend Web (Referência)

O backend e frontend web estão **100% implementados**. Esta tabela é para referência — não há tarefas pendentes nessa área.

| Módulo | Arquivo | Tamanho | Status |
|--------|---------|---------|--------|
| Server Functions — Admin | `functions/admin.rs` | 83.8 KB | ✅ |
| Server Functions — Caixa | `functions/cashier.rs` | 65.3 KB | ✅ |
| Server Functions — Pedidos | `functions/orders.rs` | 27.5 KB | ✅ |
| Server Functions — Mesas | `functions/tables.rs` | 23.5 KB | ✅ |
| Server Functions — KDS | `functions/kds.rs` | 17.1 KB | ✅ |
| Server Functions — Auth | `functions/auth.rs` | 15.3 KB | ✅ |
| Server Functions — QR Codes | `functions/qr_codes.rs` | 13.2 KB | ✅ |
| Server Functions — Relatórios | `functions/reports.rs` | 10.3 KB | ✅ |
| Server Functions — Menu Público | `functions/menu.rs` | 11.6 KB | ✅ |
| Server Functions — Dashboard | `functions/dashboard.rs` | 3.6 KB | ✅ |
| Pages Web (10 páginas) | `packages/ui/src/pages/` | — | ✅ |
| Migrations (31 arquivos) | `migrations/` | — | ✅ |

---

## Notas de Execução

1. **Testes primeiro:** Fase 0 reduz risco de regressões nas fases seguintes
2. **KDS SSE independente:** Fase 1 pode ser desenvolvida em paralelo com Fase 0
3. **Auth Mobile:** Fase 2 é pré-requisito para Fase 3 (auth) e Fase 4
4. **REST reutiliza serviços:** Fase 3 não duplica lógica — apenas expõe os serviços existentes via HTTP
5. **Mobile depende de 2 + 3:** Fase 4 só começa após Fases 2 e 3 estarem funcionais
6. **Sempre executar antes de marcar completo:** `cargo test --workspace`

---

## Como Usar Este Plano

1. Cada agente pode pegar uma tarefa (ex: `T0.3`)
2. Marcar `Status` como `Em Progresso` antes de começar
3. Marcar como `Completo` após testes passarem
4. Executar `cargo test --workspace` antes de marcar completo
5. Atualizar o **Status Consolidado** acima ao concluir tarefas
