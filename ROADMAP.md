# Menu Digital - Plano de Implementação Gradual

## Fase 0: Cobertura de Testes ⭐ Alta Prioridade

**Justificativa:** 230 testes existentes, mas repositórios e serviços principais têm 0 testes. Risco alto para refatorações.

### Tarefas

| ID | Tarefa | Arquivo | Esforço | Status |
|----|--------|---------|---------|--------|
| T0.1 | Testes para `order_service.rs` | `packages/api/src/services/order_service.rs` | Alto | **Completo** |
| T0.2 | Testes para `menu_item_service.rs` | `packages/api/src/services/menu_item_service.rs` | Alto | **Completo** |
| T0.3 | Testes para `tab_service.rs` | `packages/api/src/services/tab_service.rs` | Médio | Pendente |
| T0.4 | Testes para `table_session_service.rs` | `packages/api/src/services/table_session_service.rs` | Médio | Pendente |
| T0.5 | Testes para `category_service.rs` | `packages/api/src/services/category_service.rs` | Médio | Pendente |
| T0.6 | Testes para repositórios principais | `packages/api/src/repositories/*.rs` | Alto | Pendente |

**Padrão de teste:**
```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_create_order_success() {
        // Setup: create pool, fixtures
        // Act: call service function
        // Assert: verify result
    }
}
```

---

## Fase 1: KDS Real-time (SSE Streaming)

**Justificativa:** Infraestrutura de broadcast já existe (`broadcast_kds_event`), só falta implementar o streaming SSE.

### Tarefas

| ID | Tarefa | Arquivo | Esforço | Status | Dependência |
|----|--------|---------|---------|--------|-------------|
| T1.1 | Implementar `subscribe_kds` SSE com `ServerEvents<KdsEvent>` | `packages/api/src/functions/kds.rs:137-173` | Médio | Pendente | Nenhuma |
| T1.2 | Criar broadcast channel por `unit_id` | `packages/api/src/services/kds_service.rs` | Médio | Pendente | Nenhuma |
| T1.3 | Frontend KDS com auto-refresh via SSE | `packages/ui/src/pages/kds/mod.rs` | Médio | Pendente | T1.1 |
| T1.4 | Testes de integração KDS streaming | `packages/api/tests/integration/kds_streaming.rs` | Médio | Pendente | T1.1 |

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

**Justificativa:** Mobile não suporta cookies HttpOnly igual browsers. Precisa de JWT token explícito.

### Tarefas

| ID | Tarefa | Arquivo | Esforço | Status | Dependência |
|----|--------|---------|---------|--------|-------------|
| T2.1 | Criar `mobile_login(email, password)` - retorna JWT tokens | `packages/api/src/functions/auth.rs` | Baixo | Pendente | Nenhuma |
| T2.2 | Criar `mobile_refresh(refresh_token)` - renova access token | `packages/api/src/functions/auth.rs` | Baixo | Pendente | T2.1 |
| T2.3 | Criar `MobileAuthResponse` DTO | `packages/api/src/models/auth.rs` | Baixo | Pendente | Nenhuma |
| T2.4 | Middleware `extract_jwt_from_header()` para REST | `packages/api/src/middleware/auth.rs` | Baixo | Pendente | T2.1 |
| T2.5 | Testes de auth mobile | `packages/api/tests/integration/mobile_auth.rs` | Médio | Pendente | T2.1-2.4 |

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

**Justificativa:** Server functions funcionam bem para web, mas mobile prefere REST style endpoints.

### Tarefas

| ID | Tarefa | Arquivo | Esforço | Status | Dependência |
|----|--------|---------|---------|--------|-------------|
| T3.1 | Setup Axum REST router com CORS | `packages/api/src/rest/mod.rs` | Médio | Pendente | Nenhuma |
| T3.2 | Endpoints `/api/auth/*` (login, refresh, logout, me) | `packages/api/src/rest/auth.rs` | Baixo | Pendente | Fase 2 |
| T3.3 | Endpoints `/api/tables/*` (CRUD + sessions) | `packages/api/src/rest/tables.rs` | Baixo | Pendente | Nenhuma |
| T3.4 | Endpoints `/api/orders/*` (CRUD + status) | `packages/api/src/rest/orders.rs` | Baixo | Pendente | Nenhuma |
| T3.5 | Endpoints `/api/menu/*` (categories + items) | `packages/api/src/rest/menu.rs` | Baixo | Pendente | Nenhuma |
| T3.6 | Endpoints `/api/kds/*` (subscribe SSE + status) | `packages/api/src/rest/kds.rs` | Baixo | Pendente | Fase 1 |
| T3.7 | Endpoints `/api/dashboard/*` (stats) | `packages/api/src/rest/dashboard.rs` | Baixo | Pendente | Nenhuma |
| T3.8 | Integração com main.rs (montar router) | `packages/web/src/main.rs` | Baixo | Pendente | T3.1-3.7 |
| T3.9 | Testes de integração REST API | `packages/api/tests/integration/rest_api.rs` | Alto | Pendente | T3.1-3.8 |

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

fn auth_routes() -> Router {
    Router::new()
        .route("/login", post(login_handler))
        .route("/refresh", post(refresh_handler))
        .route("/logout", post(logout_handler))
        .route("/me", get(me_handler))
}
```

---

## Fase 4: Mobile App (Dioxus Mobile)

**Justificativa:** Estrutura básica existe em `packages/mobile/`, precisa de implementação.

### Tarefas

| ID | Tarefa | Arquivo | Esforço | Status | Dependência |
|----|--------|---------|---------|--------|-------------|
| T4.1 | Configurar Cargo.toml com features mobile | `packages/mobile/Cargo.toml` | Baixo | Pendente | Nenhuma |
| T4.2 | Implementar `LoginScreen` com token storage | `packages/mobile/src/screens/login.rs` | Baixo | Pendente | Fase 2 |
| T4.3 | Implementar `TablesScreen` com status | `packages/mobile/src/screens/tables.rs` | Médio | Pendente | T3.3 |
| T4.4 | Implementar `MenuScreen` por categoria | `packages/mobile/src/screens/menu.rs` | Médio | Pendente | T3.5 |
| T4.5 | Implementar `CartScreen` (carrinho de pedidos) | `packages/mobile/src/screens/cart.rs` | Alto | Pendente | T4.4 |
| T4.6 | Implementar `OrderHistoryScreen` | `packages/mobile/src/screens/orders.rs` | Médio | Pendente | T3.4 |
| T4.7 | Setup roteamento com Navigator | `packages/mobile/src/main.rs` | Baixo | Pendente | T4.2-4.6 |
| T4.8 | Testes de UI com dioxus-testing | `packages/mobile/tests/` | Médio | Pendente | T4.2-4.7 |

**Stack de navegação:**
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
| T5.1 | Notificações push (FCM/APNs) | Alto | Pendente | Fase 4 |
| T5.2 | Offline mode com cache local | Alto | Pendente | Fase 4 |
| T5.3 | Scanner de QR Code nativo | Médio | Pendente | Nenhuma |
| T5.4 | Impressão Bluetooth para cozinha | Médio | Pendente | Nenhuma |

---

## Status Consolidado

| Fase | Descrição | Tarefas | Completas | Em Progresso |
|------|-----------|---------|-----------|--------------|
| 0 | Cobertura de Testes | 6 | 2 | 0 |
| 1 | KDS Real-time (SSE) | 4 | 0 | 0 |
| 2 | Mobile Auth (JWT) | 5 | 0 | 0 |
| 3 | REST API | 9 | 0 | 0 |
| 4 | Mobile App | 8 | 0 | 0 |
| 5 | Melhorias | 4 | 0 | 0 |
| **Total** | | **36** | **2** | **0** |

---

## Notas de Execução

1. **Testes primeiro:** Fase 0 é pré-requisito para todas as outras fases
2. **KDS SSE:** Pode ser feito em paralelo com Fase 0 por outro agente
3. **Auth Mobile:** Depende de Fase 0 para testes
4. **REST API:** Pode usar Server Functions existentes como base
5. **Mobile App:** Depende de Fase 2 e 3 completos

---

## Como Usar Este Plano

1. Cada agente pode pegar uma tarefa (ex: "T0.1")
2. Marcar `Status` como `Em Progresso` antes de começar
3. Marcar como `Completo` após testes passarem
4. Executar `cargo test --workspace` antes de marcar completo
