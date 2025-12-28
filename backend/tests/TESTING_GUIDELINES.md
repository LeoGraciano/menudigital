# Diretrizes de Testes - Menu Digital

Este documento define as regras e padrões obrigatórios para todos os testes do sistema.

## Princípios Fundamentais

Todo teste deve validar, no mínimo, os seguintes aspectos:

### 1. Isolamento Multi-Tenant (OBRIGATÓRIO)

Cada tenant deve ter seus dados completamente isolados. Nenhum usuário de um tenant pode acessar, modificar ou visualizar dados de outro tenant.

**Testes obrigatórios:**
- [ ] Usuário do Tenant A NÃO consegue listar recursos do Tenant B
- [ ] Usuário do Tenant A NÃO consegue visualizar recurso específico do Tenant B
- [ ] Usuário do Tenant A NÃO consegue criar recursos no Tenant B
- [ ] Usuário do Tenant A NÃO consegue atualizar recursos do Tenant B
- [ ] Usuário do Tenant A NÃO consegue deletar recursos do Tenant B
- [ ] Listagens retornam APENAS recursos do tenant do usuário logado

```rust
// Exemplo: Teste de isolamento multi-tenant
#[tokio::test]
async fn test_tenant_isolation_cannot_access_other_tenant_resource() {
    let app = TestApp::new().await;
    
    // Login como admin do Restaurant (tenant A)
    let token_restaurant = app.login_as_restaurant_admin().await;
    
    // Tentar acessar recurso do Pub (tenant B) - deve falhar
    let response = app
        .get_with_auth(&format!("/api/v1/tags/{}", fixtures::TAG_PUB_ARTESANAL), &token_restaurant)
        .await;
    
    // Deve retornar 404 (não encontrado) - NÃO 403
    // Retornamos 404 para não revelar que o recurso existe em outro tenant
    assert_eq!(response.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_tenant_isolation_list_returns_only_own_tenant_data() {
    let app = TestApp::new().await;
    
    // Login como admin do Restaurant
    let token = app.login_as_restaurant_admin().await;
    
    // Listar recursos
    let response = app.get_with_auth("/api/v1/tags", &token).await;
    assert_eq!(response.status, StatusCode::OK);
    
    let data: Vec<Value> = response.json();
    
    // Verificar que NENHUM recurso do Pub está na lista
    for item in &data {
        let id = item["id"].as_str().unwrap();
        assert!(!id.starts_with("tag22222"), "Recurso do Pub vazou para listagem do Restaurant");
    }
}
```

### 2. Controle de Permissões por Role (OBRIGATÓRIO)

Cada role tem permissões específicas. Usuários não podem executar ações além de suas permissões.

**Hierarquia de Roles:**
```
Platform Level:
- super_admin: Acesso total à plataforma (criar tenants, etc)
- staff_admin: Suporte da plataforma

Tenant Level:
- tenant_admin: Acesso total ao tenant
- manager: Gerenciamento operacional
- employee: Operações básicas (com personas)
```

**Testes obrigatórios por role:**
- [ ] super_admin pode acessar recursos de qualquer tenant
- [ ] tenant_admin pode fazer CRUD completo no seu tenant
- [ ] manager pode fazer operações permitidas para seu nível
- [ ] employee só pode fazer operações básicas
- [ ] Usuário sem permissão recebe 403 FORBIDDEN

```rust
// Exemplo: Teste de permissão por role
#[tokio::test]
async fn test_employee_cannot_delete_resource() {
    let app = TestApp::new().await;
    
    // Login como employee (garçom)
    let token = app.login_as_restaurant_waiter().await;
    
    // Tentar deletar tag - deve falhar
    let response = app
        .delete_with_auth(&format!("/api/v1/tags/{}", fixtures::TAG_VEGANO), &token)
        .await;
    
    assert_eq!(response.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_manager_can_create_resource() {
    let app = TestApp::new().await;
    
    // Login como manager
    let token = app.login_as_restaurant_manager().await;
    
    // Criar tag - deve funcionar
    let response = app
        .post_json_with_auth("/api/v1/tags", json!({
            "name": "nova-tag",
            "display_name_pt": "Nova Tag"
        }), &token)
        .await;
    
    assert_eq!(response.status, StatusCode::CREATED);
}
```

### 3. Validação de Inputs (OBRIGATÓRIO)

Todos os inputs do usuário devem ser validados. Inputs inválidos devem retornar erros claros.

**Testes obrigatórios:**
- [ ] Campos obrigatórios ausentes retornam 400 BAD_REQUEST
- [ ] Campos com formato inválido retornam 400 BAD_REQUEST
- [ ] Campos com tamanho inválido retornam 400 BAD_REQUEST
- [ ] UUIDs inválidos retornam 400 BAD_REQUEST
- [ ] Valores enum inválidos retornam 400 BAD_REQUEST
- [ ] Mensagem de erro é descritiva e útil

```rust
// Exemplo: Teste de validação de input
#[tokio::test]
async fn test_create_with_missing_required_field() {
    let app = TestApp::new().await;
    let token = app.login_as_restaurant_admin().await;
    
    // Tentar criar sem campo obrigatório
    let response = app
        .post_json_with_auth("/api/v1/tags", json!({
            "name": "test"
            // display_name_pt é obrigatório mas está ausente
        }), &token)
        .await;
    
    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    
    let error: Value = response.json();
    assert!(error["message"].as_str().unwrap().contains("display_name_pt"));
}

#[tokio::test]
async fn test_create_with_invalid_format() {
    let app = TestApp::new().await;
    let token = app.login_as_restaurant_admin().await;
    
    // Tentar criar com cor inválida
    let response = app
        .post_json_with_auth("/api/v1/tags", json!({
            "name": "test",
            "display_name_pt": "Test",
            "color": "não-é-hex"  // Deveria ser #RRGGBB
        }), &token)
        .await;
    
    assert_eq!(response.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_get_with_invalid_uuid() {
    let app = TestApp::new().await;
    let token = app.login_as_restaurant_admin().await;
    
    let response = app
        .get_with_auth("/api/v1/tags/não-é-uuid", &token)
        .await;
    
    assert_eq!(response.status, StatusCode::BAD_REQUEST);
}
```

### 4. Tratamento de Recursos Inexistentes (OBRIGATÓRIO)

Operações em recursos que não existem devem retornar 404.

**Testes obrigatórios:**
- [ ] GET de recurso inexistente retorna 404
- [ ] PUT de recurso inexistente retorna 404
- [ ] DELETE de recurso inexistente retorna 404
- [ ] PATCH de recurso inexistente retorna 404

```rust
#[tokio::test]
async fn test_get_nonexistent_resource() {
    let app = TestApp::new().await;
    let token = app.login_as_restaurant_admin().await;
    
    let fake_id = Uuid::new_v4();
    let response = app
        .get_with_auth(&format!("/api/v1/tags/{}", fake_id), &token)
        .await;
    
    assert_eq!(response.status, StatusCode::NOT_FOUND);
}
```

### 5. Autenticação (OBRIGATÓRIO)

Rotas protegidas devem exigir autenticação válida.

**Testes obrigatórios:**
- [ ] Requisição sem token retorna 401 UNAUTHORIZED
- [ ] Requisição com token expirado retorna 401 UNAUTHORIZED
- [ ] Requisição com token inválido retorna 401 UNAUTHORIZED
- [ ] Usuário inativo não consegue autenticar

```rust
#[tokio::test]
async fn test_unauthenticated_request() {
    let app = TestApp::new().await;
    
    // Requisição sem token
    let response = app.get("/api/v1/tags").await;
    
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_invalid_token() {
    let app = TestApp::new().await;
    
    let response = app
        .get_with_auth("/api/v1/tags", "token_invalido_fake")
        .await;
    
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
}
```

### 6. Constraints e Regras de Negócio (OBRIGATÓRIO)

Regras de negócio e constraints do banco devem ser testadas.

**Testes obrigatórios:**
- [ ] Unicidade é respeitada (ex: nome único por tenant)
- [ ] Referências válidas são exigidas (foreign keys)
- [ ] Soft delete funciona corretamente (is_active)
- [ ] Cascade delete funciona quando apropriado

```rust
#[tokio::test]
async fn test_unique_constraint_violation() {
    let app = TestApp::new().await;
    let token = app.login_as_restaurant_admin().await;
    
    // Criar primeira tag
    let response = app
        .post_json_with_auth("/api/v1/tags", json!({
            "name": "unica",
            "display_name_pt": "Tag Única"
        }), &token)
        .await;
    assert_eq!(response.status, StatusCode::CREATED);
    
    // Tentar criar segunda tag com mesmo nome
    let response = app
        .post_json_with_auth("/api/v1/tags", json!({
            "name": "unica",
            "display_name_pt": "Outra Tag"
        }), &token)
        .await;
    
    assert_eq!(response.status, StatusCode::CONFLICT); // ou BAD_REQUEST
}

#[tokio::test]
async fn test_foreign_key_constraint() {
    let app = TestApp::new().await;
    let token = app.login_as_restaurant_admin().await;
    
    let fake_category_id = Uuid::new_v4();
    
    // Tentar criar item com categoria inexistente
    let response = app
        .post_json_with_auth("/api/v1/menu-items", json!({
            "category_id": fake_category_id,
            "name_pt": "Item Teste",
            "price": 10.00
        }), &token)
        .await;
    
    // Deve falhar por FK inválida
    assert!(response.status == StatusCode::BAD_REQUEST || response.status == StatusCode::NOT_FOUND);
}
```

---

## Estrutura de Arquivo de Teste

Todo arquivo de teste deve seguir esta estrutura:

```rust
//! Testes para [Nome do Recurso]
//!
//! Cobertura:
//! - [ ] CRUD completo (Create, Read, Update, Delete)
//! - [ ] Isolamento multi-tenant
//! - [ ] Permissões por role
//! - [ ] Validação de inputs
//! - [ ] Tratamento de erros
//! - [ ] Constraints e regras de negócio

mod common;

use common::{TestApp, fixtures, setup_test_db};
use axum::http::StatusCode;
use serde_json::{json, Value};
use uuid::Uuid;

// ============================================================================
// CRUD Tests
// ============================================================================

mod crud_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_resource() { /* ... */ }

    #[tokio::test]
    async fn test_list_resources() { /* ... */ }

    #[tokio::test]
    async fn test_get_resource_by_id() { /* ... */ }

    #[tokio::test]
    async fn test_update_resource() { /* ... */ }

    #[tokio::test]
    async fn test_delete_resource() { /* ... */ }
}

// ============================================================================
// Multi-Tenant Isolation Tests
// ============================================================================

mod tenant_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_list_other_tenant_resources() { /* ... */ }

    #[tokio::test]
    async fn test_cannot_get_other_tenant_resource() { /* ... */ }

    #[tokio::test]
    async fn test_cannot_update_other_tenant_resource() { /* ... */ }

    #[tokio::test]
    async fn test_cannot_delete_other_tenant_resource() { /* ... */ }
}

// ============================================================================
// Permission Tests
// ============================================================================

mod permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_admin_can_crud() { /* ... */ }

    #[tokio::test]
    async fn test_manager_can_crud() { /* ... */ }

    #[tokio::test]
    async fn test_employee_can_only_read() { /* ... */ }

    #[tokio::test]
    async fn test_employee_cannot_create() { /* ... */ }

    #[tokio::test]
    async fn test_employee_cannot_update() { /* ... */ }

    #[tokio::test]
    async fn test_employee_cannot_delete() { /* ... */ }
}

// ============================================================================
// Authentication Tests
// ============================================================================

mod auth_tests {
    use super::*;

    #[tokio::test]
    async fn test_unauthenticated_request_fails() { /* ... */ }

    #[tokio::test]
    async fn test_invalid_token_fails() { /* ... */ }
}

// ============================================================================
// Validation Tests
// ============================================================================

mod validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_missing_required_fields() { /* ... */ }

    #[tokio::test]
    async fn test_invalid_field_format() { /* ... */ }

    #[tokio::test]
    async fn test_invalid_uuid_format() { /* ... */ }

    #[tokio::test]
    async fn test_field_too_long() { /* ... */ }
}

// ============================================================================
// Error Handling Tests
// ============================================================================

mod error_tests {
    use super::*;

    #[tokio::test]
    async fn test_resource_not_found() { /* ... */ }

    #[tokio::test]
    async fn test_unique_constraint_violation() { /* ... */ }

    #[tokio::test]
    async fn test_foreign_key_constraint() { /* ... */ }
}

// ============================================================================
// Business Rules Tests
// ============================================================================

mod business_rules_tests {
    use super::*;

    // Testes específicos para regras de negócio do recurso
}
```

---

## Fixtures

Use sempre as fixtures definidas em `tests/common/mod.rs`:

```rust
use common::fixtures;

// Tenants
fixtures::TENANT_RESTAURANT  // Restaurante Bom Sabor
fixtures::TENANT_PUB         // Pub Irlandês

// Users
fixtures::USER_RESTAURANT_ADMIN     // Admin do restaurante
fixtures::USER_RESTAURANT_MANAGER   // Gerente do restaurante
fixtures::USER_RESTAURANT_EMPLOYEE_WAITER  // Garçom
fixtures::USER_PUB_ADMIN            // Admin do pub

// Emails e senhas para login
fixtures::EMAIL_RESTAURANT_ADMIN
fixtures::EMAIL_PUB_ADMIN
fixtures::TEST_PASSWORD  // Senha padrão para todos
```

---

---

## 7. Testes de Integração via HTTP (OBRIGATÓRIO)

Além dos testes unitários, cada recurso DEVE ter testes de integração que validam o fluxo completo através dos endpoints HTTP.

**Testes obrigatórios:**
- [ ] Fluxo completo de CRUD via endpoints
- [ ] Headers e cookies são validados
- [ ] Response body tem estrutura correta
- [ ] Status codes corretos para cada operação
- [ ] Content-Type correto nas respostas

```rust
// Exemplo: Teste de integração HTTP completo
mod http_integration_tests {
    use super::*;

    #[tokio::test]
    async fn test_full_crud_flow_via_http() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // 1. CREATE - POST /api/v1/tags
        let create_response = app
            .post_json_with_auth("/api/v1/tags", json!({
                "name": "integration-test",
                "display_name_pt": "Teste de Integração",
                "display_name_en": "Integration Test",
                "color": "#FF5733"
            }), &token)
            .await;
        
        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json();
        let tag_id = created["id"].as_str().unwrap();
        assert_eq!(created["name"], "integration-test");

        // 2. READ - GET /api/v1/tags/{id}
        let get_response = app
            .get_with_auth(&format!("/api/v1/tags/{}", tag_id), &token)
            .await;
        
        assert_eq!(get_response.status, StatusCode::OK);
        let fetched: Value = get_response.json();
        assert_eq!(fetched["id"], tag_id);
        assert_eq!(fetched["display_name_pt"], "Teste de Integração");

        // 3. LIST - GET /api/v1/tags
        let list_response = app
            .get_with_auth("/api/v1/tags", &token)
            .await;
        
        assert_eq!(list_response.status, StatusCode::OK);
        let list: Vec<Value> = list_response.json();
        assert!(list.iter().any(|t| t["id"] == tag_id));

        // 4. UPDATE - PUT /api/v1/tags/{id}
        let update_response = app
            .put_json_with_auth(&format!("/api/v1/tags/{}", tag_id), json!({
                "display_name_pt": "Nome Atualizado",
                "color": "#00FF00"
            }), &token)
            .await;
        
        assert_eq!(update_response.status, StatusCode::OK);
        let updated: Value = update_response.json();
        assert_eq!(updated["display_name_pt"], "Nome Atualizado");
        assert_eq!(updated["color"], "#00FF00");

        // 5. DELETE - DELETE /api/v1/tags/{id}
        let delete_response = app
            .delete_with_auth(&format!("/api/v1/tags/{}", tag_id), &token)
            .await;
        
        assert_eq!(delete_response.status, StatusCode::NO_CONTENT);

        // 6. Verificar que foi deletado
        let get_deleted = app
            .get_with_auth(&format!("/api/v1/tags/{}", tag_id), &token)
            .await;
        
        assert_eq!(get_deleted.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_http_response_structure() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(&format!("/api/v1/tags/{}", fixtures::TAG_VEGANO), &token)
            .await;

        assert_eq!(response.status, StatusCode::OK);
        
        let body: Value = response.json();
        
        // Validar estrutura do response
        assert!(body["id"].is_string(), "id deve ser string");
        assert!(body["name"].is_string(), "name deve ser string");
        assert!(body["display_name_pt"].is_string(), "display_name_pt deve ser string");
        assert!(body["is_active"].is_boolean(), "is_active deve ser boolean");
        assert!(body["created_at"].is_string(), "created_at deve ser string");
    }

    #[tokio::test]
    async fn test_http_error_response_structure() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .get_with_auth(&format!("/api/v1/tags/{}", fake_id), &token)
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
        
        let body: Value = response.json();
        
        // Validar estrutura do erro
        assert!(body["error"].is_string() || body["message"].is_string(), 
            "Erro deve ter campo 'error' ou 'message'");
    }
}

// Testes de isolamento multi-tenant via HTTP
mod http_tenant_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_http_cannot_access_other_tenant_resource() {
        let app = TestApp::new().await;
        
        // Login como admin do Restaurant
        let restaurant_token = app.login_as_restaurant_admin().await;
        
        // Tentar acessar tag do Pub via HTTP
        let response = app
            .get_with_auth(&format!("/api/v1/tags/{}", fixtures::TAG_PUB_ARTESANAL), &restaurant_token)
            .await;
        
        // Deve retornar 404 - não revela que existe em outro tenant
        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_http_cannot_update_other_tenant_resource() {
        let app = TestApp::new().await;
        
        let restaurant_token = app.login_as_restaurant_admin().await;
        
        // Tentar atualizar tag do Pub
        let response = app
            .put_json_with_auth(
                &format!("/api/v1/tags/{}", fixtures::TAG_PUB_ARTESANAL),
                json!({"display_name_pt": "Hackeado"}),
                &restaurant_token
            )
            .await;
        
        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_http_cannot_delete_other_tenant_resource() {
        let app = TestApp::new().await;
        
        let restaurant_token = app.login_as_restaurant_admin().await;
        
        // Tentar deletar tag do Pub
        let response = app
            .delete_with_auth(&format!("/api/v1/tags/{}", fixtures::TAG_PUB_ARTESANAL), &restaurant_token)
            .await;
        
        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_http_list_returns_only_own_tenant() {
        let app = TestApp::new().await;
        
        // Login como Restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;
        let response = app.get_with_auth("/api/v1/tags", &restaurant_token).await;
        
        assert_eq!(response.status, StatusCode::OK);
        let restaurant_tags: Vec<Value> = response.json();
        
        // Login como Pub admin
        let pub_token = app.login_as_pub_admin().await;
        let response = app.get_with_auth("/api/v1/tags", &pub_token).await;
        
        assert_eq!(response.status, StatusCode::OK);
        let pub_tags: Vec<Value> = response.json();
        
        // Verificar que não há overlap
        let restaurant_ids: Vec<&str> = restaurant_tags.iter()
            .map(|t| t["id"].as_str().unwrap())
            .collect();
        let pub_ids: Vec<&str> = pub_tags.iter()
            .map(|t| t["id"].as_str().unwrap())
            .collect();
        
        for pub_id in &pub_ids {
            assert!(!restaurant_ids.contains(pub_id), 
                "Tag do Pub apareceu na listagem do Restaurant");
        }
        for restaurant_id in &restaurant_ids {
            assert!(!pub_ids.contains(restaurant_id), 
                "Tag do Restaurant apareceu na listagem do Pub");
        }
    }
}

// Testes de permissão via HTTP
mod http_permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_http_employee_cannot_create() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;
        
        let response = app
            .post_json_with_auth("/api/v1/tags", json!({
                "name": "tentativa",
                "display_name_pt": "Tentativa"
            }), &token)
            .await;
        
        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_http_employee_cannot_delete() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;
        
        let response = app
            .delete_with_auth(&format!("/api/v1/tags/{}", fixtures::TAG_VEGANO), &token)
            .await;
        
        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_http_employee_can_read() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;
        
        // Employee pode listar
        let response = app.get_with_auth("/api/v1/tags", &token).await;
        assert_eq!(response.status, StatusCode::OK);
        
        // Employee pode ver detalhes
        let response = app
            .get_with_auth(&format!("/api/v1/tags/{}", fixtures::TAG_VEGANO), &token)
            .await;
        assert_eq!(response.status, StatusCode::OK);
    }
}

// Testes de autenticação via HTTP
mod http_auth_tests {
    use super::*;

    #[tokio::test]
    async fn test_http_no_token_returns_401() {
        let app = TestApp::new().await;
        
        let response = app.get("/api/v1/tags").await;
        
        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_http_invalid_token_returns_401() {
        let app = TestApp::new().await;
        
        let response = app
            .get_with_auth("/api/v1/tags", "token.invalido.aqui")
            .await;
        
        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_http_expired_token_returns_401() {
        let app = TestApp::new().await;
        
        // Token expirado (gerado com data passada)
        let expired_token = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwiZXhwIjoxfQ.invalid";
        
        let response = app
            .get_with_auth("/api/v1/tags", expired_token)
            .await;
        
        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }
}
```

---

---

## 8. REGRA CRÍTICA: NUNCA Remover Testes Funcionais

### ⛔ PROIBIDO: Remover testes que falham por problemas de isolamento

Quando um teste falha devido a conflitos com outros testes paralelos, a solução **NUNCA** é remover o teste. Isso é jogar sujeira para baixo do tapete e esconde problemas reais.

**Exemplo do que NÃO fazer:**
```rust
// ❌ ERRADO - Removeu teste porque "estava falhando por isolamento"
// #[tokio::test]
// async fn test_merge_tabs() {
//     // Teste removido temporariamente...
// }
```

### ✅ CORRETO: Criar fixtures dedicadas para testes que modificam estado

Quando testes paralelos modificam os mesmos dados e causam conflitos, crie **fixtures dedicadas** que são usadas **exclusivamente** por cada teste.

**Padrão de nomenclatura para fixtures isoladas:**
- `*_FOR_MERGE` - fixtures usadas apenas por testes de merge
- `*_FOR_STATUS` - fixtures usadas apenas por testes de transição de status
- `*_FOR_TRANSFER` - fixtures usadas apenas por testes de transferência
- `*_FOR_DELETE` - fixtures usadas apenas por testes de deleção

**Exemplo CORRETO - Caso real do módulo Tabs:**

```sql
-- fixtures/009_tabs.sql

-- ============================================================================
-- TABS DEDICADAS PARA TESTE DE MERGE (isolamento total)
-- Usadas APENAS pelo teste de merge para evitar conflitos com outros testes
-- ============================================================================

-- Tab TARGET para teste de MERGE (sessão VIP1 - dedicada)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name, status, ...
)
VALUES (
    'ffff1111-1111-1111-1111-000000000020',  -- TAB_FOR_MERGE_TARGET
    ...
);

-- Tab SOURCE para teste de MERGE (mesma sessão VIP1)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name, status, ...
)
VALUES (
    'ffff1111-1111-1111-1111-000000000021',  -- TAB_FOR_MERGE_SOURCE
    ...
);
```

```rust
// tests/common/mod.rs
pub mod fixtures {
    // Fixtures dedicadas para isolamento de testes
    pub const TAB_FOR_MERGE_TARGET: Uuid = Uuid::from_u128(0xffff1111_1111_1111_1111_000000000020);
    pub const TAB_FOR_MERGE_SOURCE: Uuid = Uuid::from_u128(0xffff1111_1111_1111_1111_000000000021);
}

// tests/tab_http_tests.rs
#[tokio::test]
async fn test_merge_tabs() {
    let app = TestApp::new().await;
    let token = app.login_as_restaurant_admin().await;

    // ✅ Usar fixtures DEDICADAS para merge
    // Estas fixtures são usadas APENAS por este teste
    let response = app
        .post_json_with_auth(
            &format!("/api/v1/tabs/{}/merge", fixtures::TAB_FOR_MERGE_TARGET),
            json!({
                "source_tab_ids": [fixtures::TAB_FOR_MERGE_SOURCE]
            }),
            &token,
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
}
```

### Impacto de Remover Testes

Remover testes sem resolver o problema tem consequências graves:

1. **Bugs não detectados**: O código que o teste validava pode quebrar silenciosamente
2. **Regressões**: Futuras alterações podem reintroduzir bugs que o teste pegaria
3. **Falsa sensação de segurança**: "Todos os testes passam" mas a cobertura real diminuiu
4. **Dívida técnica oculta**: O problema de isolamento continua existindo

### Processo Correto ao Encontrar Falha de Isolamento

1. **Identificar** qual fixture está sendo modificada por múltiplos testes
2. **Criar** novas fixtures dedicadas com IDs únicos
3. **Documentar** no SQL que a fixture é dedicada para qual teste
4. **Adicionar** constantes no `common/mod.rs` com nomes claros
5. **Atualizar** o teste para usar as fixtures dedicadas
6. **Validar** que o teste passa de forma isolada e em paralelo

---

## Checklist de Revisão de Testes

Antes de submeter um PR, verifique:

- [ ] Todos os testes de CRUD estão presentes
- [ ] Testes de isolamento multi-tenant estão presentes
- [ ] Testes de permissão por role estão presentes
- [ ] Testes de autenticação estão presentes
- [ ] Testes de validação de input estão presentes
- [ ] Testes de tratamento de erro estão presentes
- [ ] Testes usam fixtures em vez de dados hardcoded
- [ ] Testes são independentes (não dependem de ordem de execução)
- [ ] Testes limpam dados criados (quando necessário)
- [ ] Nenhum teste usa `unwrap()` sem contexto de erro claro

---

## Rodando os Testes

```bash
# Rodar todos os testes
./scripts/test.sh

# Rodar testes específicos
./scripts/test.sh tag_tests

# Rodar com output detalhado
./scripts/test.sh -- --nocapture
```
