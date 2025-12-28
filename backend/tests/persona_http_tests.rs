//! Persona HTTP Integration Tests
//!
//! Testes de integracao HTTP para personas seguindo TESTING_GUIDELINES.md
//!
//! Cobertura:
//! - [x] CRUD completo (Create, Read, Update, Delete)
//! - [x] Isolamento multi-tenant
//! - [x] Permissoes por role
//! - [x] Autenticacao
//! - [x] Validacao de inputs
//! - [x] Tratamento de erros
//! - [x] Regras de negocio

mod common;

use axum::http::StatusCode;
use common::{TestApp, fixtures};
use serde_json::{Value, json};
use uuid::Uuid;

// ============================================================================
// CRUD Tests
// ============================================================================

mod crud_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "delivery",
                    "display_name": "Entregador",
                    "description": "Responsavel por entregas"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Body: {}",
            response.body
        );

        let json: Value = response.json_value();
        assert!(json["persona"]["id"].is_string());
        assert_eq!(json["persona"]["name"], "delivery");
        assert_eq!(json["persona"]["display_name"], "Entregador");
        assert_eq!(json["persona"]["description"], "Responsavel por entregas");
        assert_eq!(json["persona"]["is_active"], true);
    }

    #[tokio::test]
    async fn test_create_persona_with_permissions() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "supervisor",
                    "display_name": "Supervisor",
                    "description": "Supervisao de operacoes",
                    "permissions": ["orders:view", "orders:update_status", "tables:view", "reports:view"]
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Body: {}",
            response.body
        );

        let json: Value = response.json_value();
        let permissions = json["persona"]["permissions"].as_array().unwrap();
        assert_eq!(permissions.len(), 4);
        assert!(permissions.contains(&json!("orders:view")));
    }

    #[tokio::test]
    async fn test_create_persona_minimal_fields() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "helper",
                    "display_name": "Auxiliar"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Body: {}",
            response.body
        );

        let json: Value = response.json_value();
        assert_eq!(json["persona"]["name"], "helper");
        assert!(json["persona"]["description"].is_null());
        // Permissions pode ser array vazio ou null
        let perms = &json["persona"]["permissions"];
        assert!(perms.is_array() && perms.as_array().unwrap().is_empty() || perms.is_null());
    }

    #[tokio::test]
    async fn test_list_personas() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/personas", &token).await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);

        let json: Value = response.json_value();
        assert!(json["personas"].is_array());
        assert!(!json["personas"].as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn test_list_active_personas() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/personas/active", &token).await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);

        let json: Value = response.json_value();
        assert!(json["personas"].is_array());

        // Todos os retornados devem estar ativos
        for persona in json["personas"].as_array().unwrap() {
            assert_eq!(persona["is_active"], true);
        }
    }

    #[tokio::test]
    async fn test_get_persona_by_id() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/personas/{}", fixtures::PERSONA_WAITER),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);

        let json: Value = response.json_value();
        assert_eq!(json["persona"]["id"], fixtures::PERSONA_WAITER.to_string());
        assert_eq!(json["persona"]["name"], "waiter");
    }

    #[tokio::test]
    async fn test_update_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar uma persona para atualizar
        let create_response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "to-update",
                    "display_name": "Original Name"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let persona_id = created["persona"]["id"].as_str().unwrap();

        // Atualizar
        let update_response = app
            .put_json_with_auth(
                &format!("/api/v1/personas/{}", persona_id),
                json!({
                    "display_name": "Updated Name",
                    "description": "Nova descricao",
                    "permissions": ["orders:view"]
                }),
                &token,
            )
            .await;

        assert_eq!(
            update_response.status,
            StatusCode::OK,
            "Body: {}",
            update_response.body
        );

        let updated: Value = update_response.json_value();
        assert_eq!(updated["persona"]["display_name"], "Updated Name");
        assert_eq!(updated["persona"]["description"], "Nova descricao");
    }

    #[tokio::test]
    async fn test_update_persona_deactivate() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar uma persona para desativar
        let create_response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "to-deactivate",
                    "display_name": "Para Desativar"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let persona_id = created["persona"]["id"].as_str().unwrap();

        // Desativar via update
        let update_response = app
            .put_json_with_auth(
                &format!("/api/v1/personas/{}", persona_id),
                json!({
                    "display_name": "Para Desativar",
                    "is_active": false
                }),
                &token,
            )
            .await;

        assert_eq!(update_response.status, StatusCode::OK);

        let updated: Value = update_response.json_value();
        assert_eq!(updated["persona"]["is_active"], false);

        // Verificar que nao aparece na lista de ativos
        let active_response = app.get_with_auth("/api/v1/personas/active", &token).await;
        let active_list: Value = active_response.json_value();
        let active_ids: Vec<&str> = active_list["personas"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| p["id"].as_str())
            .collect();

        assert!(
            !active_ids.contains(&persona_id),
            "Persona desativada nao deve aparecer na lista de ativos"
        );
    }

    #[tokio::test]
    async fn test_delete_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar uma persona para deletar
        let create_response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "to-delete",
                    "display_name": "Para Deletar"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let persona_id = created["persona"]["id"].as_str().unwrap();

        // Deletar
        let delete_response = app
            .delete_with_auth(&format!("/api/v1/personas/{}", persona_id), &token)
            .await;

        assert_eq!(
            delete_response.status,
            StatusCode::OK,
            "Body: {}",
            delete_response.body
        );

        // Verificar que foi deletada
        let get_response = app
            .get_with_auth(&format!("/api/v1/personas/{}", persona_id), &token)
            .await;

        assert_eq!(get_response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_full_crud_flow() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // 1. CREATE
        let create_response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "full-flow",
                    "display_name": "Fluxo Completo",
                    "description": "Teste de fluxo CRUD",
                    "permissions": ["test:permission"]
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let persona_id = created["persona"]["id"].as_str().unwrap();

        // 2. READ
        let get_response = app
            .get_with_auth(&format!("/api/v1/personas/{}", persona_id), &token)
            .await;

        assert_eq!(get_response.status, StatusCode::OK);
        let fetched: Value = get_response.json_value();
        assert_eq!(fetched["persona"]["name"], "full-flow");

        // 3. LIST (verificar que esta na lista)
        let list_response = app.get_with_auth("/api/v1/personas", &token).await;
        let list: Value = list_response.json_value();
        let list_ids: Vec<&str> = list["personas"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| p["id"].as_str())
            .collect();
        assert!(
            list_ids.contains(&persona_id),
            "Persona criada deve aparecer na lista"
        );

        // 4. UPDATE
        let update_response = app
            .put_json_with_auth(
                &format!("/api/v1/personas/{}", persona_id),
                json!({
                    "display_name": "Fluxo Atualizado"
                }),
                &token,
            )
            .await;

        assert_eq!(update_response.status, StatusCode::OK);

        // 5. DELETE
        let delete_response = app
            .delete_with_auth(&format!("/api/v1/personas/{}", persona_id), &token)
            .await;

        assert_eq!(delete_response.status, StatusCode::OK);

        // 6. Verificar delecao
        let get_deleted = app
            .get_with_auth(&format!("/api/v1/personas/{}", persona_id), &token)
            .await;

        assert_eq!(get_deleted.status, StatusCode::NOT_FOUND);
    }
}

// ============================================================================
// Permission Tests
// ============================================================================

mod permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_admin_can_create_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "admin-created",
                    "display_name": "Criado por Admin"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);
    }

    #[tokio::test]
    async fn test_manager_cannot_create_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "manager-attempt",
                    "display_name": "Tentativa Manager"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_employee_cannot_create_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "employee-attempt",
                    "display_name": "Tentativa Employee"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_manager_can_list_personas() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app.get_with_auth("/api/v1/personas", &token).await;

        assert_eq!(response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_employee_can_list_personas() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app.get_with_auth("/api/v1/personas", &token).await;

        assert_eq!(response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_employee_can_get_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/personas/{}", fixtures::PERSONA_WAITER),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_manager_cannot_update_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app
            .put_json_with_auth(
                &format!("/api/v1/personas/{}", fixtures::PERSONA_WAITER),
                json!({
                    "display_name": "Tentativa Update"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_employee_cannot_update_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .put_json_with_auth(
                &format!("/api/v1/personas/{}", fixtures::PERSONA_WAITER),
                json!({
                    "display_name": "Tentativa Update"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_manager_cannot_delete_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app
            .delete_with_auth(
                &format!("/api/v1/personas/{}", fixtures::PERSONA_WAITER),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_employee_cannot_delete_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .delete_with_auth(
                &format!("/api/v1/personas/{}", fixtures::PERSONA_WAITER),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_admin_can_update_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar para atualizar
        let create_response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "admin-update-test",
                    "display_name": "Para Update"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let persona_id = created["persona"]["id"].as_str().unwrap();

        let response = app
            .put_json_with_auth(
                &format!("/api/v1/personas/{}", persona_id),
                json!({
                    "display_name": "Atualizado"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_admin_can_delete_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar para deletar
        let create_response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "admin-delete-test",
                    "display_name": "Para Deletar"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let persona_id = created["persona"]["id"].as_str().unwrap();

        let response = app
            .delete_with_auth(&format!("/api/v1/personas/{}", persona_id), &token)
            .await;

        assert_eq!(response.status, StatusCode::OK);
    }
}

// ============================================================================
// Tenant Isolation Tests
// ============================================================================

mod tenant_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_get_persona_from_other_tenant() {
        let app = TestApp::new().await;
        // Restaurant admin tentando acessar persona do Pub
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/personas/{}", fixtures::PERSONA_PUB_WAITER),
                &token,
            )
            .await;

        // Deve retornar 404 (nao revela que existe em outro tenant)
        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_cannot_update_persona_from_other_tenant() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .put_json_with_auth(
                &format!("/api/v1/personas/{}", fixtures::PERSONA_PUB_WAITER),
                json!({
                    "display_name": "HACKEADO"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);

        // Verificar que nao foi alterada
        let pub_token = app.login_as_pub_admin().await;
        let check = app
            .get_with_auth(
                &format!("/api/v1/personas/{}", fixtures::PERSONA_PUB_WAITER),
                &pub_token,
            )
            .await;

        let persona: Value = check.json_value();
        assert_ne!(persona["persona"]["display_name"], "HACKEADO");
    }

    #[tokio::test]
    async fn test_cannot_delete_persona_from_other_tenant() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .delete_with_auth(
                &format!("/api/v1/personas/{}", fixtures::PERSONA_PUB_WAITER),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);

        // Verificar que ainda existe
        let pub_token = app.login_as_pub_admin().await;
        let check = app
            .get_with_auth(
                &format!("/api/v1/personas/{}", fixtures::PERSONA_PUB_WAITER),
                &pub_token,
            )
            .await;

        assert_eq!(check.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_list_returns_only_own_tenant_personas() {
        let app = TestApp::new().await;

        // Listar como restaurant
        let restaurant_token = app.login_as_restaurant_admin().await;
        let restaurant_response = app
            .get_with_auth("/api/v1/personas", &restaurant_token)
            .await;
        let restaurant_personas: Value = restaurant_response.json_value();

        // Listar como pub
        let pub_token = app.login_as_pub_admin().await;
        let pub_response = app.get_with_auth("/api/v1/personas", &pub_token).await;
        let pub_personas: Value = pub_response.json_value();

        // Coletar IDs
        let restaurant_ids: Vec<&str> = restaurant_personas["personas"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| p["id"].as_str())
            .collect();

        let pub_ids: Vec<&str> = pub_personas["personas"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| p["id"].as_str())
            .collect();

        // Verificar que nao ha overlap
        for pub_id in &pub_ids {
            assert!(
                !restaurant_ids.contains(pub_id),
                "Persona do Pub '{}' apareceu na listagem do Restaurant",
                pub_id
            );
        }

        for restaurant_id in &restaurant_ids {
            assert!(
                !pub_ids.contains(restaurant_id),
                "Persona do Restaurant '{}' apareceu na listagem do Pub",
                restaurant_id
            );
        }
    }

    #[tokio::test]
    async fn test_persona_created_belongs_to_user_tenant() {
        let app = TestApp::new().await;

        // Criar persona como restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;
        let create_response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "tenant-test",
                    "display_name": "Teste Tenant"
                }),
                &restaurant_token,
            )
            .await;

        let created: Value = create_response.json_value();
        let persona_id = created["persona"]["id"].as_str().unwrap();

        // Pub admin NAO deve conseguir ver
        let pub_token = app.login_as_pub_admin().await;
        let get_response = app
            .get_with_auth(&format!("/api/v1/personas/{}", persona_id), &pub_token)
            .await;

        assert_eq!(get_response.status, StatusCode::NOT_FOUND);

        // Restaurant admin DEVE conseguir ver
        let get_response = app
            .get_with_auth(
                &format!("/api/v1/personas/{}", persona_id),
                &restaurant_token,
            )
            .await;

        assert_eq!(get_response.status, StatusCode::OK);
    }
}

// ============================================================================
// Authentication Tests
// ============================================================================

mod auth_tests {
    use super::*;

    #[tokio::test]
    async fn test_unauthenticated_list_fails() {
        let app = TestApp::new().await;

        let response = app.get("/api/v1/personas").await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_unauthenticated_get_fails() {
        let app = TestApp::new().await;

        let response = app
            .get(&format!("/api/v1/personas/{}", fixtures::PERSONA_WAITER))
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_unauthenticated_create_fails() {
        let app = TestApp::new().await;

        let response = app
            .post_json(
                "/api/v1/personas",
                json!({
                    "name": "unauth",
                    "display_name": "Unauth"
                }),
            )
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_invalid_token_fails() {
        let app = TestApp::new().await;

        let response = app
            .get_with_auth("/api/v1/personas", "invalid.token.here")
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_malformed_token_fails() {
        let app = TestApp::new().await;

        let response = app
            .get_with_auth("/api/v1/personas", "isto-nao-e-jwt")
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }
}

// ============================================================================
// Validation Tests
// ============================================================================

mod validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_missing_name() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "display_name": "Sem Nome"
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Expected 400 or 422, got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_create_missing_display_name() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "sem-display"
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Expected 400 or 422, got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_create_empty_name() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "",
                    "display_name": "Com Nome Vazio"
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Expected 400 or 422, got: {} - Body: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_get_invalid_uuid() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/personas/nao-e-uuid", &token)
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_update_invalid_uuid() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .put_json_with_auth(
                "/api/v1/personas/uuid-invalido",
                json!({
                    "display_name": "Teste"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_delete_invalid_uuid() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .delete_with_auth("/api/v1/personas/12345-invalid", &token)
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_update_missing_display_name() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar persona primeiro
        let create_response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "for-update-validation",
                    "display_name": "Original"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let persona_id = created["persona"]["id"].as_str().unwrap();

        // Tentar update sem display_name
        let response = app
            .put_json_with_auth(
                &format!("/api/v1/personas/{}", persona_id),
                json!({
                    "description": "Apenas descricao"
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Expected 400 or 422, got: {}",
            response.status
        );
    }
}

// ============================================================================
// Error Handling Tests
// ============================================================================

mod error_tests {
    use super::*;

    #[tokio::test]
    async fn test_get_nonexistent_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .get_with_auth(&format!("/api/v1/personas/{}", fake_id), &token)
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_update_nonexistent_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .put_json_with_auth(
                &format!("/api/v1/personas/{}", fake_id),
                json!({
                    "display_name": "Inexistente"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_delete_nonexistent_persona() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .delete_with_auth(&format!("/api/v1/personas/{}", fake_id), &token)
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_duplicate_name_same_tenant() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar primeira persona
        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "persona-unica",
                    "display_name": "Persona Unica"
                }),
                &token,
            )
            .await;
        assert_eq!(response.status, StatusCode::CREATED);

        // Tentar criar segunda com mesmo nome
        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "persona-unica",
                    "display_name": "Outra Persona"
                }),
                &token,
            )
            .await;

        // Deve falhar com CONFLICT ou BAD_REQUEST
        assert!(
            response.status == StatusCode::CONFLICT || response.status == StatusCode::BAD_REQUEST,
            "Expected 409 or 400, got: {} - Body: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_same_name_different_tenants_allowed() {
        let app = TestApp::new().await;

        // Criar persona como restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;
        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "persona-multi-tenant",
                    "display_name": "Persona Restaurant"
                }),
                &restaurant_token,
            )
            .await;
        assert_eq!(response.status, StatusCode::CREATED);

        // Criar persona com mesmo nome como pub admin
        let pub_token = app.login_as_pub_admin().await;
        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "persona-multi-tenant",
                    "display_name": "Persona Pub"
                }),
                &pub_token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Deve permitir mesmo nome em tenants diferentes: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_error_response_has_message() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .get_with_auth(&format!("/api/v1/personas/{}", fake_id), &token)
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);

        let body: Value = response.json_value();
        assert!(
            body.get("error").is_some() || body.get("message").is_some(),
            "Resposta de erro deve ter campo 'error' ou 'message': {}",
            response.body
        );
    }
}

// ============================================================================
// Business Rules Tests
// ============================================================================

mod business_rules_tests {
    use super::*;

    #[tokio::test]
    async fn test_persona_defaults_to_active() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "default-active",
                    "display_name": "Default Active"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);
        let json: Value = response.json_value();
        assert_eq!(json["persona"]["is_active"], true);
    }

    #[tokio::test]
    async fn test_persona_has_tenant_id() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "with-tenant",
                    "display_name": "Com Tenant"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);
        let json: Value = response.json_value();
        assert!(json["persona"]["tenant_id"].is_string());
        assert_eq!(
            json["persona"]["tenant_id"],
            fixtures::TENANT_RESTAURANT.to_string()
        );
    }

    #[tokio::test]
    async fn test_persona_permissions_as_array() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "with-permissions",
                    "display_name": "Com Permissoes",
                    "permissions": ["perm1", "perm2", "perm3"]
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);
        let json: Value = response.json_value();

        let permissions = json["persona"]["permissions"].as_array().unwrap();
        assert_eq!(permissions.len(), 3);
        assert!(permissions.contains(&json!("perm1")));
        assert!(permissions.contains(&json!("perm2")));
        assert!(permissions.contains(&json!("perm3")));
    }

    #[tokio::test]
    async fn test_inactive_persona_not_in_active_list() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar persona
        let create_response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "to-test-inactive",
                    "display_name": "Para Testar Inativo"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let persona_id = created["persona"]["id"].as_str().unwrap();

        // Desativar
        app.put_json_with_auth(
            &format!("/api/v1/personas/{}", persona_id),
            json!({
                "display_name": "Para Testar Inativo",
                "is_active": false
            }),
            &token,
        )
        .await;

        // Verificar que NAO aparece na lista de ativos
        let active_response = app.get_with_auth("/api/v1/personas/active", &token).await;
        let active_list: Value = active_response.json_value();

        let active_ids: Vec<&str> = active_list["personas"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| p["id"].as_str())
            .collect();

        assert!(
            !active_ids.contains(&persona_id),
            "Persona inativa nao deve aparecer em /active"
        );

        // Mas DEVE aparecer na lista completa
        let all_response = app.get_with_auth("/api/v1/personas", &token).await;
        let all_list: Value = all_response.json_value();

        let all_ids: Vec<&str> = all_list["personas"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| p["id"].as_str())
            .collect();

        assert!(
            all_ids.contains(&persona_id),
            "Persona inativa deve aparecer na lista completa"
        );
    }
}

// ============================================================================
// Response Structure Tests
// ============================================================================

mod response_structure_tests {
    use super::*;

    #[tokio::test]
    async fn test_persona_response_has_all_fields() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/personas/{}", fixtures::PERSONA_WAITER),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);

        let json: Value = response.json_value();
        let persona = &json["persona"];

        // Campos obrigatorios
        assert!(persona["id"].is_string(), "Missing id");
        assert!(persona["tenant_id"].is_string(), "Missing tenant_id");
        assert!(persona["name"].is_string(), "Missing name");
        assert!(persona["display_name"].is_string(), "Missing display_name");
        assert!(persona["is_active"].is_boolean(), "Missing is_active");
        assert!(persona["created_at"].is_string(), "Missing created_at");
        assert!(persona["updated_at"].is_string(), "Missing updated_at");

        // permissions deve ser array (pode estar vazio)
        assert!(
            persona["permissions"].is_array(),
            "permissions deve ser array"
        );
    }

    #[tokio::test]
    async fn test_list_response_structure() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/personas", &token).await;

        assert_eq!(response.status, StatusCode::OK);

        let json: Value = response.json_value();
        assert!(
            json.get("personas").is_some(),
            "Response should have 'personas' array"
        );
        assert!(json["personas"].is_array(), "personas should be an array");
    }

    #[tokio::test]
    async fn test_created_response_includes_all_fields() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "response-structure",
                    "display_name": "Response Structure Test",
                    "description": "Teste de estrutura",
                    "permissions": ["test:perm"]
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);

        let json: Value = response.json_value();

        // Deve ter message
        assert!(json["message"].is_string(), "Response should have message");

        // Deve ter persona completa
        let persona = &json["persona"];
        assert!(persona["id"].is_string());
        assert_eq!(persona["name"], "response-structure");
        assert_eq!(persona["display_name"], "Response Structure Test");
        assert_eq!(persona["description"], "Teste de estrutura");
        assert!(persona["permissions"].is_array());
    }
}
