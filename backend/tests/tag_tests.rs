//! Testes para Tags
//!
//! Cobertura:
//! - [x] CRUD completo (Create, Read, Update, Delete)
//! - [x] Isolamento multi-tenant
//! - [x] Permissões por role
//! - [x] Validação de inputs
//! - [x] Tratamento de erros
//! - [x] Constraints e regras de negócio
//! - [x] Testes de integração via HTTP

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
    async fn test_create_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "teste-crud",
                    "display_name_pt": "Teste CRUD",
                    "display_name_en": "CRUD Test",
                    "color": "#FF5733",
                    "icon": "star"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Falha ao criar tag: {}",
            response.body
        );

        let created: Value = response.json_value();
        assert!(created["id"].is_string(), "ID deve ser string");
        assert_eq!(created["name"], "teste-crud");
        assert_eq!(created["display_name_pt"], "Teste CRUD");
        assert_eq!(created["display_name_en"], "CRUD Test");
        assert_eq!(created["color"], "#FF5733");
        assert_eq!(created["icon"], "star");
        assert_eq!(created["is_active"], true);
    }

    #[tokio::test]
    async fn test_create_tag_minimal_fields() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar com apenas campos obrigatórios
        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "tag-minima",
                    "display_name_pt": "Tag Mínima"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Falha ao criar tag mínima: {}",
            response.body
        );

        let created: Value = response.json_value();
        assert_eq!(created["name"], "tag-minima");
        assert_eq!(created["display_name_pt"], "Tag Mínima");
    }

    #[tokio::test]
    async fn test_list_tags() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/tags", &token).await;

        assert_eq!(
            response.status,
            StatusCode::OK,
            "Falha ao listar tags: {}",
            response.body
        );

        let tags: Vec<Value> = response.json();
        assert!(!tags.is_empty(), "Lista de tags não deve estar vazia");

        // Verificar estrutura de cada tag
        for tag in &tags {
            assert!(tag["id"].is_string(), "id deve ser string");
            assert!(tag["name"].is_string(), "name deve ser string");
            assert!(
                tag["display_name_pt"].is_string(),
                "display_name_pt deve ser string"
            );
            assert!(tag["is_active"].is_boolean(), "is_active deve ser boolean");
        }
    }

    #[tokio::test]
    async fn test_get_tag_by_id() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(&format!("/api/v1/tags/{}", fixtures::TAG_VEGANO), &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::OK,
            "Falha ao buscar tag: {}",
            response.body
        );

        let tag: Value = response.json_value();
        assert_eq!(tag["name"], "vegano");
        assert_eq!(tag["display_name_pt"], "Vegano");
        assert_eq!(tag["display_name_en"], "Vegan");
        assert_eq!(tag["color"], "#22C55E");
        assert_eq!(tag["is_active"], true);
    }

    #[tokio::test]
    async fn test_update_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Primeiro criar uma tag para atualizar
        let create_response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "tag-para-update",
                    "display_name_pt": "Tag Original"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let tag_id = created["id"].as_str().unwrap();

        // Atualizar a tag
        let update_response = app
            .put_json_with_auth(
                &format!("/api/v1/tags/{}", tag_id),
                json!({
                    "display_name_pt": "Tag Atualizada",
                    "display_name_en": "Updated Tag",
                    "color": "#00FF00",
                    "icon": "check"
                }),
                &token,
            )
            .await;

        assert_eq!(
            update_response.status,
            StatusCode::OK,
            "Falha ao atualizar tag: {}",
            update_response.body
        );

        let updated: Value = update_response.json_value();
        assert_eq!(updated["display_name_pt"], "Tag Atualizada");
        assert_eq!(updated["display_name_en"], "Updated Tag");
        assert_eq!(updated["color"], "#00FF00");
        assert_eq!(updated["icon"], "check");
    }

    #[tokio::test]
    async fn test_delete_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar tag para deletar
        let create_response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "tag-para-deletar",
                    "display_name_pt": "Tag para Deletar"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let tag_id = created["id"].as_str().unwrap();

        // Deletar a tag
        let delete_response = app
            .delete_with_auth(&format!("/api/v1/tags/{}", tag_id), &token)
            .await;

        assert_eq!(
            delete_response.status,
            StatusCode::NO_CONTENT,
            "Falha ao deletar tag: {} - {}",
            delete_response.status,
            delete_response.body
        );

        // Verificar que foi deletada
        let get_response = app
            .get_with_auth(&format!("/api/v1/tags/{}", tag_id), &token)
            .await;

        assert_eq!(
            get_response.status,
            StatusCode::NOT_FOUND,
            "Tag deveria ter sido deletada"
        );
    }

    #[tokio::test]
    async fn test_activate_deactivate_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar tag
        let create_response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "tag-status",
                    "display_name_pt": "Tag Status"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let tag_id = created["id"].as_str().unwrap();
        assert_eq!(created["is_active"], true);

        // Desativar
        let deactivate_response = app
            .patch_json_with_auth(
                &format!("/api/v1/tags/{}/deactivate", tag_id),
                json!({}),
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
                &format!("/api/v1/tags/{}/activate", tag_id),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(
            activate_response.status,
            StatusCode::OK,
            "Falha ao ativar: {}",
            activate_response.body
        );

        let activated: Value = activate_response.json_value();
        assert_eq!(activated["is_active"], true);
    }

    #[tokio::test]
    async fn test_full_crud_flow() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // 1. CREATE
        let create_response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "fluxo-completo",
                    "display_name_pt": "Fluxo Completo",
                    "display_name_en": "Full Flow",
                    "color": "#123456"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let tag_id = created["id"].as_str().unwrap();

        // 2. READ
        let get_response = app
            .get_with_auth(&format!("/api/v1/tags/{}", tag_id), &token)
            .await;

        assert_eq!(get_response.status, StatusCode::OK);
        let fetched: Value = get_response.json_value();
        assert_eq!(fetched["name"], "fluxo-completo");

        // 3. LIST (verificar que está na lista)
        let list_response = app.get_with_auth("/api/v1/tags", &token).await;

        assert_eq!(list_response.status, StatusCode::OK);
        let list: Vec<Value> = list_response.json();
        assert!(
            list.iter().any(|t| t["id"].as_str() == Some(tag_id)),
            "Tag criada deve aparecer na lista"
        );

        // 4. UPDATE
        let update_response = app
            .put_json_with_auth(
                &format!("/api/v1/tags/{}", tag_id),
                json!({
                    "display_name_pt": "Fluxo Atualizado",
                    "color": "#654321"
                }),
                &token,
            )
            .await;

        assert_eq!(update_response.status, StatusCode::OK);
        let updated: Value = update_response.json_value();
        assert_eq!(updated["display_name_pt"], "Fluxo Atualizado");

        // 5. DELETE
        let delete_response = app
            .delete_with_auth(&format!("/api/v1/tags/{}", tag_id), &token)
            .await;

        assert_eq!(delete_response.status, StatusCode::NO_CONTENT);

        // 6. Verificar deleção
        let get_deleted = app
            .get_with_auth(&format!("/api/v1/tags/{}", tag_id), &token)
            .await;

        assert_eq!(get_deleted.status, StatusCode::NOT_FOUND);
    }
}

// ============================================================================
// Multi-Tenant Isolation Tests
// ============================================================================

mod tenant_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_list_returns_only_own_tenant_tags() {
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
        let restaurant_ids: Vec<&str> = restaurant_tags
            .iter()
            .filter_map(|t| t["id"].as_str())
            .collect();
        let pub_ids: Vec<&str> = pub_tags.iter().filter_map(|t| t["id"].as_str()).collect();

        for pub_id in &pub_ids {
            assert!(
                !restaurant_ids.contains(pub_id),
                "Tag do Pub '{}' apareceu na listagem do Restaurant",
                pub_id
            );
        }

        for restaurant_id in &restaurant_ids {
            assert!(
                !pub_ids.contains(restaurant_id),
                "Tag do Restaurant '{}' apareceu na listagem do Pub",
                restaurant_id
            );
        }
    }

    #[tokio::test]
    async fn test_cannot_get_other_tenant_tag() {
        let app = TestApp::new().await;

        // Login como Restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;

        // Tentar acessar tag do Pub
        let response = app
            .get_with_auth(
                &format!("/api/v1/tags/{}", fixtures::TAG_PUB_ARTESANAL),
                &restaurant_token,
            )
            .await;

        // Deve retornar 404 - não revela que existe em outro tenant
        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Deveria retornar 404 para tag de outro tenant"
        );
    }

    #[tokio::test]
    async fn test_cannot_update_other_tenant_tag() {
        let app = TestApp::new().await;

        let restaurant_token = app.login_as_restaurant_admin().await;

        // Tentar atualizar tag do Pub
        let response = app
            .put_json_with_auth(
                &format!("/api/v1/tags/{}", fixtures::TAG_PUB_ARTESANAL),
                json!({"display_name_pt": "HACKEADO"}),
                &restaurant_token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Deveria retornar 404 ao tentar atualizar tag de outro tenant"
        );

        // Verificar que a tag do Pub não foi alterada
        let pub_token = app.login_as_pub_admin().await;
        let check = app
            .get_with_auth(
                &format!("/api/v1/tags/{}", fixtures::TAG_PUB_ARTESANAL),
                &pub_token,
            )
            .await;

        assert_eq!(check.status, StatusCode::OK);
        let tag: Value = check.json_value();
        assert_ne!(
            tag["display_name_pt"], "HACKEADO",
            "Tag não deveria ter sido alterada"
        );
    }

    #[tokio::test]
    async fn test_cannot_delete_other_tenant_tag() {
        let app = TestApp::new().await;

        let restaurant_token = app.login_as_restaurant_admin().await;

        // Tentar deletar tag do Pub
        let response = app
            .delete_with_auth(
                &format!("/api/v1/tags/{}", fixtures::TAG_PUB_ARTESANAL),
                &restaurant_token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Deveria retornar 404 ao tentar deletar tag de outro tenant"
        );

        // Verificar que a tag do Pub ainda existe
        let pub_token = app.login_as_pub_admin().await;
        let check = app
            .get_with_auth(
                &format!("/api/v1/tags/{}", fixtures::TAG_PUB_ARTESANAL),
                &pub_token,
            )
            .await;

        assert_eq!(
            check.status,
            StatusCode::OK,
            "Tag do Pub deveria ainda existir"
        );
    }

    #[tokio::test]
    async fn test_cannot_activate_other_tenant_tag() {
        let app = TestApp::new().await;

        let restaurant_token = app.login_as_restaurant_admin().await;

        // Tentar ativar tag do Pub
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/tags/{}/activate", fixtures::TAG_PUB_ARTESANAL),
                json!({}),
                &restaurant_token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Deveria retornar 404 ao tentar ativar tag de outro tenant"
        );
    }

    #[tokio::test]
    async fn test_tag_created_belongs_to_user_tenant() {
        let app = TestApp::new().await;

        // Criar tag como Restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;
        let create_response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "tag-tenant-test",
                    "display_name_pt": "Tag Tenant Test"
                }),
                &restaurant_token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let tag_id = created["id"].as_str().unwrap();

        // Pub admin NÃO deve conseguir ver essa tag
        let pub_token = app.login_as_pub_admin().await;
        let get_response = app
            .get_with_auth(&format!("/api/v1/tags/{}", tag_id), &pub_token)
            .await;

        assert_eq!(
            get_response.status,
            StatusCode::NOT_FOUND,
            "Tag criada pelo Restaurant não deve ser visível pelo Pub"
        );

        // Restaurant admin DEVE conseguir ver
        let get_response = app
            .get_with_auth(&format!("/api/v1/tags/{}", tag_id), &restaurant_token)
            .await;

        assert_eq!(
            get_response.status,
            StatusCode::OK,
            "Tag deve ser visível pelo tenant que a criou"
        );
    }
}

// ============================================================================
// Permission Tests
// ============================================================================

mod permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_admin_can_create_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "admin-tag",
                    "display_name_pt": "Tag do Admin"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Admin deve poder criar tags"
        );
    }

    #[tokio::test]
    async fn test_manager_can_create_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "manager-tag",
                    "display_name_pt": "Tag do Manager"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Manager deve poder criar tags"
        );
    }

    #[tokio::test]
    async fn test_employee_cannot_create_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "employee-tag",
                    "display_name_pt": "Tag do Employee"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::FORBIDDEN,
            "Employee NÃO deve poder criar tags"
        );
    }

    #[tokio::test]
    async fn test_employee_can_list_tags() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app.get_with_auth("/api/v1/tags", &token).await;

        assert_eq!(
            response.status,
            StatusCode::OK,
            "Employee deve poder listar tags"
        );
    }

    #[tokio::test]
    async fn test_employee_can_get_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .get_with_auth(&format!("/api/v1/tags/{}", fixtures::TAG_VEGANO), &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::OK,
            "Employee deve poder visualizar tag"
        );
    }

    #[tokio::test]
    async fn test_employee_cannot_update_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .put_json_with_auth(
                &format!("/api/v1/tags/{}", fixtures::TAG_VEGANO),
                json!({"display_name_pt": "Tentativa de Update"}),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::FORBIDDEN,
            "Employee NÃO deve poder atualizar tags"
        );
    }

    #[tokio::test]
    async fn test_employee_cannot_delete_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .delete_with_auth(&format!("/api/v1/tags/{}", fixtures::TAG_VEGANO), &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::FORBIDDEN,
            "Employee NÃO deve poder deletar tags"
        );
    }

    #[tokio::test]
    async fn test_employee_cannot_activate_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/tags/{}/activate", fixtures::TAG_INATIVA),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::FORBIDDEN,
            "Employee NÃO deve poder ativar tags"
        );
    }

    #[tokio::test]
    async fn test_employee_cannot_deactivate_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/tags/{}/deactivate", fixtures::TAG_VEGANO),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::FORBIDDEN,
            "Employee NÃO deve poder desativar tags"
        );
    }

    #[tokio::test]
    async fn test_admin_can_delete_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar tag para deletar
        let create_response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "admin-delete-test",
                    "display_name_pt": "Admin Delete Test"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let tag_id = created["id"].as_str().unwrap();

        // Deletar
        let delete_response = app
            .delete_with_auth(&format!("/api/v1/tags/{}", tag_id), &token)
            .await;

        assert_eq!(
            delete_response.status,
            StatusCode::NO_CONTENT,
            "Admin deve poder deletar tags"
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

        let response = app.get("/api/v1/tags").await;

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
            .get(&format!("/api/v1/tags/{}", fixtures::TAG_VEGANO))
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
            .get_with_auth("/api/v1/tags", "token.invalido.fake")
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

        let response = app.get_with_auth("/api/v1/tags", "isto-nao-e-um-jwt").await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Token malformado deve retornar 401"
        );
    }

    #[tokio::test]
    async fn test_empty_token_fails() {
        let app = TestApp::new().await;

        let response = app.get_with_auth("/api/v1/tags", "").await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Token vazio deve retornar 401"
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
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "display_name_pt": "Tag sem Name"
                }),
                &token,
            )
            .await;

        // 422 é o código correto para erros de validação de payload
        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "Deve falhar sem campo 'name': {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_missing_display_name_pt() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "tag-sem-display"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "Deve falhar sem campo 'display_name_pt': {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_empty_name() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "",
                    "display_name_pt": "Tag com Name Vazio"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "Deve falhar com name vazio: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_empty_display_name() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "tag-display-vazio",
                    "display_name_pt": ""
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "Deve falhar com display_name_pt vazio: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_get_invalid_uuid() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/tags/nao-e-uuid", &token).await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "UUID inválido deve retornar 400"
        );
    }

    #[tokio::test]
    async fn test_update_invalid_uuid() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .put_json_with_auth(
                "/api/v1/tags/uuid-invalido",
                json!({"display_name_pt": "Test"}),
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
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .delete_with_auth("/api/v1/tags/12345-invalid", &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "UUID inválido deve retornar 400"
        );
    }

    #[tokio::test]
    async fn test_name_normalization() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Nome com espaços e maiúsculas deve ser normalizado
        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "Nome Com Espacos",
                    "display_name_pt": "Nome Com Espaços"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);
        let created: Value = response.json_value();

        // Nome deve estar normalizado (lowercase, hífens)
        let name = created["name"].as_str().unwrap();
        assert!(
            !name.contains(' '),
            "Nome não deve conter espaços: {}",
            name
        );
        assert_eq!(
            name,
            name.to_lowercase(),
            "Nome deve estar em lowercase: {}",
            name
        );
    }
}

// ============================================================================
// Error Handling Tests
// ============================================================================

mod error_tests {
    use super::*;

    #[tokio::test]
    async fn test_get_nonexistent_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .get_with_auth(&format!("/api/v1/tags/{}", fake_id), &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Tag inexistente deve retornar 404"
        );
    }

    #[tokio::test]
    async fn test_update_nonexistent_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .put_json_with_auth(
                &format!("/api/v1/tags/{}", fake_id),
                json!({"display_name_pt": "Teste"}),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Update em tag inexistente deve retornar 404"
        );
    }

    #[tokio::test]
    async fn test_delete_nonexistent_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .delete_with_auth(&format!("/api/v1/tags/{}", fake_id), &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Delete em tag inexistente deve retornar 404"
        );
    }

    #[tokio::test]
    async fn test_duplicate_name_same_tenant() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar primeira tag
        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "tag-unica-test",
                    "display_name_pt": "Tag Única"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);

        // Tentar criar segunda tag com mesmo nome
        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "tag-unica-test",
                    "display_name_pt": "Outra Tag"
                }),
                &token,
            )
            .await;

        // Deve falhar com CONFLICT
        assert_eq!(
            response.status,
            StatusCode::CONFLICT,
            "Nome duplicado deve retornar 409: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_same_name_different_tenants_allowed() {
        let app = TestApp::new().await;

        // Criar tag como Restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;
        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "tag-multi-tenant",
                    "display_name_pt": "Tag Restaurant"
                }),
                &restaurant_token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Restaurant deve criar tag"
        );

        // Criar tag com mesmo nome como Pub admin
        let pub_token = app.login_as_pub_admin().await;
        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "tag-multi-tenant",
                    "display_name_pt": "Tag Pub"
                }),
                &pub_token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Pub deve poder criar tag com mesmo nome (tenants diferentes)"
        );
    }

    #[tokio::test]
    async fn test_error_response_has_message() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .get_with_auth(&format!("/api/v1/tags/{}", fake_id), &token)
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);

        let body: Value = response.json_value();

        // Erro deve ter estrutura consistente
        assert!(
            body.get("error").is_some() || body.get("message").is_some(),
            "Resposta de erro deve ter campo 'error' ou 'message': {}",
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
    async fn test_tag_response_has_all_fields() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(&format!("/api/v1/tags/{}", fixtures::TAG_VEGANO), &token)
            .await;

        assert_eq!(response.status, StatusCode::OK);

        let tag: Value = response.json_value();

        // Campos obrigatórios
        assert!(tag["id"].is_string(), "id deve existir e ser string");
        assert!(tag["name"].is_string(), "name deve existir e ser string");
        assert!(
            tag["display_name_pt"].is_string(),
            "display_name_pt deve existir e ser string"
        );
        assert!(
            tag["is_active"].is_boolean(),
            "is_active deve existir e ser boolean"
        );

        // Campos opcionais podem ser string ou null
        assert!(
            tag["display_name_en"].is_string() || tag["display_name_en"].is_null(),
            "display_name_en deve ser string ou null"
        );
        assert!(
            tag["color"].is_string() || tag["color"].is_null(),
            "color deve ser string ou null"
        );
        assert!(
            tag["icon"].is_string() || tag["icon"].is_null(),
            "icon deve ser string ou null"
        );
    }

    #[tokio::test]
    async fn test_list_response_is_array() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/tags", &token).await;

        assert_eq!(response.status, StatusCode::OK);

        let body: Value = response.json_value();
        assert!(body.is_array(), "Lista deve retornar array");
    }

    #[tokio::test]
    async fn test_created_response_returns_tag() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "response-test",
                    "display_name_pt": "Response Test"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);

        let created: Value = response.json_value();
        assert!(created["id"].is_string(), "Resposta deve incluir id");
        assert_eq!(created["name"], "response-test");
    }
}
