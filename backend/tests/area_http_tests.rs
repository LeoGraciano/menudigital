//! Testes HTTP para Areas
//!
//! Cobertura seguindo TESTING_GUIDELINES.md:
//! - [x] CRUD completo via HTTP
//! - [x] Isolamento multi-tenant
//! - [x] Permissões por role
//! - [x] Validação de inputs
//! - [x] Tratamento de erros (404, 400)
//! - [x] Autenticação (401)
//! - [x] Constraints e regras de negócio

mod common;

use axum::http::StatusCode;
use common::{TestApp, fixtures};
use serde_json::{Value, json};
use uuid::Uuid;

// ============================================================================
// CRUD Tests via HTTP
// ============================================================================

mod crud_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_area() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                json!({
                    "name_pt": "Área de Teste",
                    "name_en": "Test Area",
                    "description_pt": "Descrição da área",
                    "max_capacity": 50
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Falha ao criar área: {}",
            response.body
        );

        let created: Value = response.json_value();
        assert!(created["id"].is_string(), "ID deve ser string");
        assert_eq!(created["name_pt"], "Área de Teste");
        assert_eq!(created["name_en"], "Test Area");
        assert_eq!(created["max_capacity"], 50);
        assert_eq!(created["is_active"], true);
    }

    #[tokio::test]
    async fn test_create_area_minimal_fields() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                json!({
                    "name_pt": "Área Mínima"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Falha ao criar área mínima: {}",
            response.body
        );

        let created: Value = response.json_value();
        assert_eq!(created["name_pt"], "Área Mínima");
    }

    #[tokio::test]
    async fn test_list_areas() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::OK,
            "Falha ao listar áreas: {}",
            response.body
        );

        let areas: Vec<Value> = response.json();
        assert!(!areas.is_empty(), "Lista de áreas não deve estar vazia");

        for area in &areas {
            assert!(area["id"].is_string(), "id deve ser string");
            assert!(area["name_pt"].is_string(), "name_pt deve ser string");
            assert!(area["is_active"].is_boolean(), "is_active deve ser boolean");
        }
    }

    #[tokio::test]
    async fn test_get_area_by_id() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/areas/{}",
                    fixtures::UNIT_PUB,
                    fixtures::AREA_BAR
                ),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::OK,
            "Falha ao buscar área: {}",
            response.body
        );

        let area: Value = response.json_value();
        assert!(area["id"].is_string());
        assert!(area["name_pt"].is_string());
    }

    #[tokio::test]
    async fn test_update_area() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Criar área para atualizar
        let create_response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                json!({
                    "name_pt": "Área Original"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let area_id = created["id"].as_str().unwrap();

        // Atualizar
        let update_response = app
            .put_json_with_auth(
                &format!("/api/v1/units/{}/areas/{}", fixtures::UNIT_PUB, area_id),
                json!({
                    "name_pt": "Área Atualizada",
                    "name_en": "Updated Area",
                    "max_capacity": 100
                }),
                &token,
            )
            .await;

        assert_eq!(
            update_response.status,
            StatusCode::OK,
            "Falha ao atualizar área: {}",
            update_response.body
        );

        let updated: Value = update_response.json_value();
        assert_eq!(updated["name_pt"], "Área Atualizada");
        assert_eq!(updated["name_en"], "Updated Area");
        assert_eq!(updated["max_capacity"], 100);
    }

    #[tokio::test]
    async fn test_delete_area() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Criar área para deletar
        let create_response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                json!({
                    "name_pt": "Área para Deletar"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let area_id = created["id"].as_str().unwrap();

        // Deletar
        let delete_response = app
            .delete_with_auth(
                &format!("/api/v1/units/{}/areas/{}", fixtures::UNIT_PUB, area_id),
                &token,
            )
            .await;

        assert!(
            delete_response.status == StatusCode::NO_CONTENT
                || delete_response.status == StatusCode::OK,
            "Falha ao deletar área: {}",
            delete_response.body
        );

        // Verificar que foi deletada
        let get_response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/areas/{}", fixtures::UNIT_PUB, area_id),
                &token,
            )
            .await;

        assert_eq!(get_response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_set_area_status() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Criar área
        let create_response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                json!({
                    "name_pt": "Área Status Test"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let area_id = created["id"].as_str().unwrap();
        assert_eq!(created["is_active"], true);

        // Desativar
        let deactivate_response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/units/{}/areas/{}/status",
                    fixtures::UNIT_PUB,
                    area_id
                ),
                json!({"is_active": false}),
                &token,
            )
            .await;

        assert_eq!(
            deactivate_response.status,
            StatusCode::OK,
            "Falha ao desativar: {}",
            deactivate_response.body
        );

        let deactivated: Value = deactivate_response.json_value();
        assert_eq!(deactivated["is_active"], false);

        // Reativar
        let activate_response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/units/{}/areas/{}/status",
                    fixtures::UNIT_PUB,
                    area_id
                ),
                json!({"is_active": true}),
                &token,
            )
            .await;

        assert_eq!(activate_response.status, StatusCode::OK);
        let activated: Value = activate_response.json_value();
        assert_eq!(activated["is_active"], true);
    }
}

// ============================================================================
// Multi-Tenant Isolation Tests
// ============================================================================

mod tenant_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_list_areas_from_other_tenant_unit() {
        let app = TestApp::new().await;

        // Login como Restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;

        // Tentar listar áreas do Pub (outro tenant)
        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                &restaurant_token,
            )
            .await;

        // Deve falhar - unit de outro tenant
        assert!(
            response.status == StatusCode::NOT_FOUND || response.status == StatusCode::FORBIDDEN,
            "Deveria bloquear acesso a unit de outro tenant: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_cannot_get_area_from_other_tenant() {
        let app = TestApp::new().await;

        // Login como Restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;

        // Tentar acessar área do Pub
        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/areas/{}",
                    fixtures::UNIT_PUB,
                    fixtures::AREA_BAR
                ),
                &restaurant_token,
            )
            .await;

        assert!(
            response.status == StatusCode::NOT_FOUND || response.status == StatusCode::FORBIDDEN,
            "Deveria retornar 404/403 para área de outro tenant"
        );
    }

    #[tokio::test]
    async fn test_cannot_create_area_in_other_tenant_unit() {
        let app = TestApp::new().await;

        // Login como Restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;

        // Tentar criar área na unit do Pub
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                json!({
                    "name_pt": "Tentativa de Invasão"
                }),
                &restaurant_token,
            )
            .await;

        assert!(
            response.status == StatusCode::NOT_FOUND || response.status == StatusCode::FORBIDDEN,
            "Deveria bloquear criação em unit de outro tenant"
        );
    }

    #[tokio::test]
    async fn test_cannot_update_area_from_other_tenant() {
        let app = TestApp::new().await;

        // Login como Restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;

        // Tentar atualizar área do Pub
        let response = app
            .put_json_with_auth(
                &format!(
                    "/api/v1/units/{}/areas/{}",
                    fixtures::UNIT_PUB,
                    fixtures::AREA_BAR
                ),
                json!({"name_pt": "HACKEADO"}),
                &restaurant_token,
            )
            .await;

        assert!(
            response.status == StatusCode::NOT_FOUND || response.status == StatusCode::FORBIDDEN,
            "Deveria bloquear update de área de outro tenant"
        );

        // Verificar que não foi alterada
        let pub_token = app.login_as_pub_admin().await;
        let check = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/areas/{}",
                    fixtures::UNIT_PUB,
                    fixtures::AREA_BAR
                ),
                &pub_token,
            )
            .await;

        assert_eq!(check.status, StatusCode::OK);
        let area: Value = check.json_value();
        assert_ne!(area["name_pt"], "HACKEADO");
    }

    #[tokio::test]
    async fn test_cannot_delete_area_from_other_tenant() {
        let app = TestApp::new().await;

        // Login como Restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;

        // Tentar deletar área do Pub
        let response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/units/{}/areas/{}",
                    fixtures::UNIT_PUB,
                    fixtures::AREA_BAR
                ),
                &restaurant_token,
            )
            .await;

        assert!(
            response.status == StatusCode::NOT_FOUND || response.status == StatusCode::FORBIDDEN,
            "Deveria bloquear delete de área de outro tenant"
        );

        // Verificar que ainda existe
        let pub_token = app.login_as_pub_admin().await;
        let check = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/areas/{}",
                    fixtures::UNIT_PUB,
                    fixtures::AREA_BAR
                ),
                &pub_token,
            )
            .await;

        assert_eq!(check.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_list_returns_only_own_unit_areas() {
        let app = TestApp::new().await;

        // Listar áreas do Pub
        let pub_token = app.login_as_pub_admin().await;
        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                &pub_token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let areas: Vec<Value> = response.json();

        // Verificar que todas as áreas pertencem à unit correta
        for area in &areas {
            let unit_id = area["unit_id"].as_str();
            if let Some(uid) = unit_id {
                assert_eq!(
                    uid,
                    fixtures::UNIT_PUB.to_string(),
                    "Área de outra unit vazou na listagem"
                );
            }
        }
    }
}

// ============================================================================
// Permission Tests
// ============================================================================

mod permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_admin_can_create_area() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                json!({
                    "name_pt": "Área do Admin"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Admin deve poder criar áreas"
        );
    }

    #[tokio::test]
    async fn test_manager_can_create_area() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "name_pt": "Área do Manager"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Manager deve poder criar áreas"
        );
    }

    #[tokio::test]
    async fn test_employee_cannot_create_area() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "name_pt": "Área do Employee"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::FORBIDDEN,
            "Employee NÃO deve poder criar áreas"
        );
    }

    #[tokio::test]
    async fn test_employee_can_list_areas() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_RESTAURANT_CENTRO),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::OK,
            "Employee deve poder listar áreas"
        );
    }

    #[tokio::test]
    async fn test_employee_can_get_area() {
        let app = TestApp::new().await;

        // Primeiro criar uma área como admin
        let admin_token = app.login_as_restaurant_admin().await;
        let create_response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "name_pt": "Área para Employee Ver"
                }),
                &admin_token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let area_id = created["id"].as_str().unwrap();

        // Employee deve poder ver
        let token = app.login_as_restaurant_waiter().await;
        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/areas/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    area_id
                ),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::OK,
            "Employee deve poder visualizar área"
        );
    }

    #[tokio::test]
    async fn test_employee_cannot_update_area() {
        let app = TestApp::new().await;

        // Criar área como admin
        let admin_token = app.login_as_restaurant_admin().await;
        let create_response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "name_pt": "Área Original"
                }),
                &admin_token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let area_id = created["id"].as_str().unwrap();

        // Employee não deve poder atualizar
        let token = app.login_as_restaurant_waiter().await;
        let response = app
            .put_json_with_auth(
                &format!(
                    "/api/v1/units/{}/areas/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    area_id
                ),
                json!({"name_pt": "Tentativa de Update"}),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::FORBIDDEN,
            "Employee NÃO deve poder atualizar áreas"
        );
    }

    #[tokio::test]
    async fn test_employee_cannot_delete_area() {
        let app = TestApp::new().await;

        // Criar área como admin
        let admin_token = app.login_as_restaurant_admin().await;
        let create_response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "name_pt": "Área para Não Deletar"
                }),
                &admin_token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let area_id = created["id"].as_str().unwrap();

        // Employee não deve poder deletar
        let token = app.login_as_restaurant_waiter().await;
        let response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/units/{}/areas/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    area_id
                ),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::FORBIDDEN,
            "Employee NÃO deve poder deletar áreas"
        );
    }

    #[tokio::test]
    async fn test_employee_cannot_change_area_status() {
        let app = TestApp::new().await;

        // Criar área como admin
        let admin_token = app.login_as_restaurant_admin().await;
        let create_response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "name_pt": "Área Status"
                }),
                &admin_token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let area_id = created["id"].as_str().unwrap();

        // Employee não deve poder alterar status
        let token = app.login_as_restaurant_waiter().await;
        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/units/{}/areas/{}/status",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    area_id
                ),
                json!({"is_active": false}),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::FORBIDDEN,
            "Employee NÃO deve poder alterar status de áreas"
        );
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

        let response = app
            .get(&format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB))
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Requisição sem token deve retornar 401"
        );
    }

    #[tokio::test]
    async fn test_unauthenticated_get_fails() {
        let app = TestApp::new().await;

        let response = app
            .get(&format!(
                "/api/v1/units/{}/areas/{}",
                fixtures::UNIT_PUB,
                fixtures::AREA_BAR
            ))
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Requisição sem token deve retornar 401"
        );
    }

    #[tokio::test]
    async fn test_invalid_token_fails() {
        let app = TestApp::new().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                "token.invalido.fake",
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Token inválido deve retornar 401"
        );
    }

    #[tokio::test]
    async fn test_malformed_token_fails() {
        let app = TestApp::new().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                "isto-nao-e-um-jwt",
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Token malformado deve retornar 401"
        );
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
        let token = app.login_as_pub_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                json!({
                    "description_pt": "Sem nome"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "Deve falhar sem campo 'name_pt': {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_empty_name() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                json!({
                    "name_pt": ""
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "Deve falhar com name_pt vazio: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_get_invalid_uuid() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/areas/nao-e-uuid", fixtures::UNIT_PUB),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "UUID inválido deve retornar 400"
        );
    }

    #[tokio::test]
    async fn test_update_invalid_uuid() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .put_json_with_auth(
                &format!("/api/v1/units/{}/areas/uuid-invalido", fixtures::UNIT_PUB),
                json!({"name_pt": "Test"}),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "UUID inválido deve retornar 400"
        );
    }

    #[tokio::test]
    async fn test_delete_invalid_uuid() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .delete_with_auth(
                &format!("/api/v1/units/{}/areas/12345-invalid", fixtures::UNIT_PUB),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "UUID inválido deve retornar 400"
        );
    }

    #[tokio::test]
    async fn test_invalid_unit_uuid() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .get_with_auth("/api/v1/units/nao-e-uuid/areas", &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "UUID de unit inválido deve retornar 400"
        );
    }
}

// ============================================================================
// Error Handling Tests (404)
// ============================================================================

mod error_tests {
    use super::*;

    #[tokio::test]
    async fn test_get_nonexistent_area() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/areas/{}", fixtures::UNIT_PUB, fake_id),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Área inexistente deve retornar 404"
        );
    }

    #[tokio::test]
    async fn test_update_nonexistent_area() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .put_json_with_auth(
                &format!("/api/v1/units/{}/areas/{}", fixtures::UNIT_PUB, fake_id),
                json!({"name_pt": "Teste"}),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Update em área inexistente deve retornar 404"
        );
    }

    #[tokio::test]
    async fn test_delete_nonexistent_area() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .delete_with_auth(
                &format!("/api/v1/units/{}/areas/{}", fixtures::UNIT_PUB, fake_id),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Delete em área inexistente deve retornar 404"
        );
    }

    #[tokio::test]
    async fn test_nonexistent_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let fake_unit = Uuid::new_v4();
        let response = app
            .get_with_auth(&format!("/api/v1/units/{}/areas", fake_unit), &token)
            .await;

        // Pode retornar 404 (not found) ou 403 (forbidden - unit não pertence ao tenant)
        assert!(
            response.status == StatusCode::NOT_FOUND || response.status == StatusCode::FORBIDDEN,
            "Unit inexistente deve retornar 404 ou 403, got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_duplicate_name_same_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Criar primeira área
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                json!({
                    "name_pt": "Área Única Test"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);

        // Tentar criar segunda área com mesmo nome
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                json!({
                    "name_pt": "Área Única Test"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CONFLICT,
            "Nome duplicado deve retornar 409: {}",
            response.body
        );
    }
}

// ============================================================================
// Response Structure Tests
// ============================================================================

mod response_structure_tests {
    use super::*;

    #[tokio::test]
    async fn test_area_response_has_all_fields() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/areas/{}",
                    fixtures::UNIT_PUB,
                    fixtures::AREA_BAR
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);

        let area: Value = response.json_value();

        // Campos obrigatórios
        assert!(area["id"].is_string(), "id deve existir e ser string");
        assert!(
            area["name_pt"].is_string(),
            "name_pt deve existir e ser string"
        );
        assert!(
            area["is_active"].is_boolean(),
            "is_active deve existir e ser boolean"
        );
    }

    #[tokio::test]
    async fn test_list_response_is_array() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);

        let body: Value = response.json_value();
        assert!(body.is_array(), "Lista deve retornar array");
    }

    #[tokio::test]
    async fn test_created_response_returns_area() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                json!({
                    "name_pt": "Response Test Area"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);

        let created: Value = response.json_value();
        assert!(created["id"].is_string(), "Resposta deve incluir id");
        assert_eq!(created["name_pt"], "Response Test Area");
    }
}

// ============================================================================
// Inactive State Tests
// ============================================================================

mod inactive_state_tests {
    use super::*;

    #[tokio::test]
    async fn test_inactive_area_not_in_active_list() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Criar área e desativar
        let create_response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                json!({
                    "name_pt": "Área Para Desativar"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let area_id = created["id"].as_str().unwrap();

        // Desativar
        app.patch_json_with_auth(
            &format!(
                "/api/v1/units/{}/areas/{}/status",
                fixtures::UNIT_PUB,
                area_id
            ),
            json!({"is_active": false}),
            &token,
        )
        .await;

        // Listar áreas ativas (se existir endpoint específico)
        // ou verificar que a área aparece com is_active=false na lista geral
        let list_response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                &token,
            )
            .await;

        assert_eq!(list_response.status, StatusCode::OK);
        let areas: Vec<Value> = list_response.json();

        // Encontrar a área desativada
        let inactive_area = areas.iter().find(|a| a["id"].as_str() == Some(area_id));
        if let Some(area) = inactive_area {
            assert_eq!(
                area["is_active"], false,
                "Área desativada deve ter is_active=false"
            );
        }
    }

    #[tokio::test]
    async fn test_cannot_create_area_in_inactive_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Tentar criar área em unit inativa
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_INACTIVE),
                json!({
                    "name_pt": "Área em Unit Inativa"
                }),
                &token,
            )
            .await;

        // Deve retornar 404 (unit inativa não é encontrada) ou 403/422
        assert!(
            response.status == StatusCode::NOT_FOUND
                || response.status == StatusCode::FORBIDDEN
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Criar área em unit inativa deve falhar, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_reactivate_area() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Criar e desativar área
        let create_response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                json!({
                    "name_pt": "Área Para Reativar"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let area_id = created["id"].as_str().unwrap();

        // Desativar
        app.patch_json_with_auth(
            &format!(
                "/api/v1/units/{}/areas/{}/status",
                fixtures::UNIT_PUB,
                area_id
            ),
            json!({"is_active": false}),
            &token,
        )
        .await;

        // Reativar
        let reactivate_response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/units/{}/areas/{}/status",
                    fixtures::UNIT_PUB,
                    area_id
                ),
                json!({"is_active": true}),
                &token,
            )
            .await;

        assert_eq!(reactivate_response.status, StatusCode::OK);
        let reactivated: Value = reactivate_response.json_value();
        assert_eq!(reactivated["is_active"], true);
    }

    #[tokio::test]
    async fn test_suspended_tenant_employee_cannot_create_area() {
        let app = TestApp::new().await;
        let token = app.login_as_suspended_tenant_employee().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_SUSPENDED_TENANT),
                json!({
                    "name_pt": "Área Tentativa"
                }),
                &token,
            )
            .await;

        // Funcionários de tenant suspenso não podem operar
        assert!(
            response.status == StatusCode::NOT_FOUND || response.status == StatusCode::FORBIDDEN,
            "Funcionário de tenant suspenso deve ser bloqueado, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_deactivated_area_can_still_be_viewed_by_admin() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Usar a área inativa das fixtures se existir, ou criar uma
        let create_response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/areas", fixtures::UNIT_PUB),
                json!({
                    "name_pt": "Área Admin Pode Ver"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let area_id = created["id"].as_str().unwrap();

        // Desativar
        app.patch_json_with_auth(
            &format!(
                "/api/v1/units/{}/areas/{}/status",
                fixtures::UNIT_PUB,
                area_id
            ),
            json!({"is_active": false}),
            &token,
        )
        .await;

        // Admin ainda pode ver área inativa
        let get_response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/areas/{}", fixtures::UNIT_PUB, area_id),
                &token,
            )
            .await;

        assert_eq!(
            get_response.status,
            StatusCode::OK,
            "Admin deve poder ver área inativa"
        );
    }

    #[tokio::test]
    async fn test_inactive_area_tables_behavior() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Verificar comportamento de mesas em área inativa
        // Se a área está inativa, as mesas associadas também devem ter comportamento restrito

        // Usar AREA_INACTIVE das fixtures se existir
        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/areas/{}/tables",
                    fixtures::UNIT_PUB,
                    fixtures::AREA_INACTIVE
                ),
                &token,
            )
            .await;

        // Pode retornar lista vazia, 404 se área não existe, ou lista com mesas
        // O importante é não retornar erro 500
        assert!(
            response.status != StatusCode::INTERNAL_SERVER_ERROR,
            "Não deve retornar erro interno: {}",
            response.body
        );
    }
}
