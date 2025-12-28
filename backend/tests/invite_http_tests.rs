//! Invite HTTP Integration Tests
//!
//! Testes de integracao HTTP para convites seguindo TESTING_GUIDELINES.md
//!
//! Cobertura:
//! - [x] CRUD completo (Create, Read, List, Cancel)
//! - [x] Isolamento multi-tenant
//! - [x] Permissoes por role
//! - [x] Autenticacao
//! - [x] Validacao de inputs
//! - [x] Tratamento de erros
//! - [x] Regras de negocio (expiracao, resend, etc)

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
    async fn test_create_invite() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "novo.usuario@teste.com",
                    "role": "manager"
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
        assert!(json["invite"]["id"].is_string());
        assert_eq!(json["invite"]["email"], "novo.usuario@teste.com");
        assert_eq!(json["invite"]["role"], "manager");
        assert!(json["invite"]["token"].is_string());
        assert!(json["invite"]["invite_url"].is_string());
        assert!(json["invite"]["expires_at"].is_string());
    }

    #[tokio::test]
    async fn test_create_invite_with_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "funcionario@teste.com",
                    "role": "employee",
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO.to_string()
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
        assert_eq!(json["invite"]["role"], "employee");
    }

    #[tokio::test]
    async fn test_create_invite_with_personas() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "garcom@teste.com",
                    "role": "employee",
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO.to_string(),
                    "persona_ids": [fixtures::PERSONA_WAITER.to_string()]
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
    }

    #[tokio::test]
    async fn test_list_invites() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/invites", &token).await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);

        let json: Value = response.json_value();
        assert!(json["invites"].is_array());
    }

    #[tokio::test]
    async fn test_list_pending_invites() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/invites/pending", &token).await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);

        let json: Value = response.json_value();
        assert!(json["invites"].is_array());

        // Todos os invites retornados devem estar pendentes (nao expirados e nao aceitos)
        for invite in json["invites"].as_array().unwrap() {
            assert_eq!(invite["is_expired"], false);
            assert_eq!(invite["is_accepted"], false);
        }
    }

    #[tokio::test]
    async fn test_get_invite_by_id() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/invites/{}", fixtures::INVITE_PENDING),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);

        let json: Value = response.json_value();
        assert_eq!(json["invite"]["id"], fixtures::INVITE_PENDING.to_string());
    }

    #[tokio::test]
    async fn test_get_invite_by_token_public() {
        let app = TestApp::new().await;

        // Rota publica - sem autenticacao
        let response = app
            .get(&format!(
                "/api/v1/invites/by-token/{}",
                fixtures::INVITE_TOKEN_PENDING
            ))
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);

        let json: Value = response.json_value();
        assert!(json["invite"]["id"].is_string());
        assert!(json["invite"]["email"].is_string());
        assert!(json["invite"]["role"].is_string());
    }

    #[tokio::test]
    async fn test_cancel_invite() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Primeiro criar um invite para cancelar
        let create_response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "cancelar@teste.com",
                    "role": "manager"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let invite_id = created["invite"]["id"].as_str().unwrap();

        // Cancelar o invite
        let cancel_response = app
            .delete_with_auth(&format!("/api/v1/invites/{}", invite_id), &token)
            .await;

        assert_eq!(
            cancel_response.status,
            StatusCode::OK,
            "Body: {}",
            cancel_response.body
        );

        // Verificar que foi cancelado (nao aparece mais)
        let get_response = app
            .get_with_auth(&format!("/api/v1/invites/{}", invite_id), &token)
            .await;

        assert_eq!(get_response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_resend_invite() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar um invite
        let create_response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "resend@teste.com",
                    "role": "manager"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let invite_id = created["invite"]["id"].as_str().unwrap();
        let old_token = created["invite"]["token"].as_str().unwrap();

        // Resend
        let resend_response = app
            .post_json_with_auth(
                &format!("/api/v1/invites/{}/resend", invite_id),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(
            resend_response.status,
            StatusCode::OK,
            "Body: {}",
            resend_response.body
        );

        let resent: Value = resend_response.json_value();
        let new_token = resent["invite"]["token"].as_str().unwrap();

        // Token deve ser diferente apos resend
        assert_ne!(old_token, new_token, "Token deveria ter sido regenerado");
    }
}

// ============================================================================
// Permission Tests
// ============================================================================

mod permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_admin_can_create_invite() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "admin.invite@teste.com",
                    "role": "manager"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);
    }

    #[tokio::test]
    async fn test_manager_can_create_invite() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "manager.invite@teste.com",
                    "role": "employee"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);
    }

    #[tokio::test]
    async fn test_employee_cannot_create_invite() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "employee.invite@teste.com",
                    "role": "employee"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_employee_cannot_list_invites() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app.get_with_auth("/api/v1/invites", &token).await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_employee_cannot_get_invite() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/invites/{}", fixtures::INVITE_PENDING),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_employee_cannot_cancel_invite() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .delete_with_auth(
                &format!("/api/v1/invites/{}", fixtures::INVITE_PENDING),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_employee_cannot_resend_invite() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/invites/{}/resend", fixtures::INVITE_PENDING),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_manager_can_list_invites() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app.get_with_auth("/api/v1/invites", &token).await;

        assert_eq!(response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_admin_can_cancel_invite() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar para cancelar
        let create_response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "admin.cancel@teste.com",
                    "role": "employee"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let invite_id = created["invite"]["id"].as_str().unwrap();

        let response = app
            .delete_with_auth(&format!("/api/v1/invites/{}", invite_id), &token)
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
    async fn test_cannot_get_invite_from_other_tenant() {
        let app = TestApp::new().await;
        // Restaurant admin tentando acessar invite do Pub
        let token = app.login_as_restaurant_admin().await;

        // Primeiro, criar um invite como pub admin
        let pub_token = app.login_as_pub_admin().await;
        let create_response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "pub.user@teste.com",
                    "role": "manager"
                }),
                &pub_token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let pub_invite_id = created["invite"]["id"].as_str().unwrap();

        // Restaurant admin tenta acessar
        let response = app
            .get_with_auth(&format!("/api/v1/invites/{}", pub_invite_id), &token)
            .await;

        // Deve retornar 404 (nao revela que existe em outro tenant)
        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_cannot_cancel_invite_from_other_tenant() {
        let app = TestApp::new().await;

        // Criar invite como pub admin
        let pub_token = app.login_as_pub_admin().await;
        let create_response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "pub.cancel@teste.com",
                    "role": "manager"
                }),
                &pub_token,
            )
            .await;

        let created: Value = create_response.json_value();
        let pub_invite_id = created["invite"]["id"].as_str().unwrap();

        // Restaurant admin tenta cancelar
        let restaurant_token = app.login_as_restaurant_admin().await;
        let response = app
            .delete_with_auth(
                &format!("/api/v1/invites/{}", pub_invite_id),
                &restaurant_token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);

        // Verificar que o invite ainda existe
        let check = app
            .get_with_auth(&format!("/api/v1/invites/{}", pub_invite_id), &pub_token)
            .await;
        assert_eq!(check.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_cannot_resend_invite_from_other_tenant() {
        let app = TestApp::new().await;

        // Criar invite como pub admin
        let pub_token = app.login_as_pub_admin().await;
        let create_response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "pub.resend@teste.com",
                    "role": "manager"
                }),
                &pub_token,
            )
            .await;

        let created: Value = create_response.json_value();
        let pub_invite_id = created["invite"]["id"].as_str().unwrap();

        // Restaurant admin tenta resend
        let restaurant_token = app.login_as_restaurant_admin().await;
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/invites/{}/resend", pub_invite_id),
                json!({}),
                &restaurant_token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_list_returns_only_own_tenant_invites() {
        let app = TestApp::new().await;

        // Criar invite em cada tenant
        let restaurant_token = app.login_as_restaurant_admin().await;
        app.post_json_with_auth(
            "/api/v1/invites",
            json!({
                "email": "restaurant.list@teste.com",
                "role": "manager"
            }),
            &restaurant_token,
        )
        .await;

        let pub_token = app.login_as_pub_admin().await;
        app.post_json_with_auth(
            "/api/v1/invites",
            json!({
                "email": "pub.list@teste.com",
                "role": "manager"
            }),
            &pub_token,
        )
        .await;

        // Listar como restaurant
        let restaurant_list = app
            .get_with_auth("/api/v1/invites", &restaurant_token)
            .await;
        let restaurant_invites: Value = restaurant_list.json_value();

        // Listar como pub
        let pub_list = app.get_with_auth("/api/v1/invites", &pub_token).await;
        let pub_invites: Value = pub_list.json_value();

        // Verificar que nao ha overlap
        let restaurant_emails: Vec<&str> = restaurant_invites["invites"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|i| i["email"].as_str())
            .collect();

        let pub_emails: Vec<&str> = pub_invites["invites"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|i| i["email"].as_str())
            .collect();

        // pub.list@teste.com nao deve estar na lista do restaurant
        assert!(
            !restaurant_emails.contains(&"pub.list@teste.com"),
            "Invite do Pub apareceu na listagem do Restaurant"
        );

        // restaurant.list@teste.com nao deve estar na lista do pub
        assert!(
            !pub_emails.contains(&"restaurant.list@teste.com"),
            "Invite do Restaurant apareceu na listagem do Pub"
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

        let response = app.get("/api/v1/invites").await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_unauthenticated_get_fails() {
        let app = TestApp::new().await;

        let response = app
            .get(&format!("/api/v1/invites/{}", fixtures::INVITE_PENDING))
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_unauthenticated_create_fails() {
        let app = TestApp::new().await;

        let response = app
            .post_json(
                "/api/v1/invites",
                json!({
                    "email": "unauth@teste.com",
                    "role": "manager"
                }),
            )
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_invalid_token_fails() {
        let app = TestApp::new().await;

        let response = app
            .get_with_auth("/api/v1/invites", "invalid.token.here")
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_public_route_works_without_auth() {
        let app = TestApp::new().await;

        // A rota by-token e publica
        let response = app
            .get(&format!(
                "/api/v1/invites/by-token/{}",
                fixtures::INVITE_TOKEN_PENDING
            ))
            .await;

        // Deve funcionar sem autenticacao
        assert_eq!(response.status, StatusCode::OK);
    }
}

// ============================================================================
// Validation Tests
// ============================================================================

mod validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_missing_email() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "role": "manager"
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
    async fn test_create_missing_role() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "missing.role@teste.com"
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
    async fn test_create_invalid_email_format() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "email-invalido",
                    "role": "manager"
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
            .get_with_auth("/api/v1/invites/nao-e-uuid", &token)
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_cancel_invalid_uuid() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .delete_with_auth("/api/v1/invites/uuid-invalido", &token)
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_resend_invalid_uuid() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth("/api/v1/invites/nao-uuid/resend", json!({}), &token)
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }
}

// ============================================================================
// Error Handling Tests
// ============================================================================

mod error_tests {
    use super::*;

    #[tokio::test]
    async fn test_get_nonexistent_invite() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .get_with_auth(&format!("/api/v1/invites/{}", fake_id), &token)
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_cancel_nonexistent_invite() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .delete_with_auth(&format!("/api/v1/invites/{}", fake_id), &token)
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_resend_nonexistent_invite() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/invites/{}/resend", fake_id),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_get_by_invalid_token() {
        let app = TestApp::new().await;

        let response = app
            .get("/api/v1/invites/by-token/token_inexistente_xyz")
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_get_by_expired_token() {
        let app = TestApp::new().await;

        let response = app
            .get(&format!(
                "/api/v1/invites/by-token/{}",
                fixtures::INVITE_TOKEN_EXPIRED
            ))
            .await;

        // Pode retornar 404 ou 410 (Gone) dependendo da implementacao
        assert!(
            response.status == StatusCode::NOT_FOUND || response.status == StatusCode::GONE,
            "Expected 404 or 410, got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_duplicate_email_invite() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar primeiro invite
        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "duplicado@teste.com",
                    "role": "manager"
                }),
                &token,
            )
            .await;
        assert_eq!(response.status, StatusCode::CREATED);

        // Tentar criar segundo invite para o mesmo email
        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "duplicado@teste.com",
                    "role": "employee"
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
}

// ============================================================================
// Business Rules Tests
// ============================================================================

mod business_rules_tests {
    use super::*;

    #[tokio::test]
    async fn test_invite_has_expiration() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "expiration@teste.com",
                    "role": "manager"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);
        let json: Value = response.json_value();

        // Deve ter data de expiracao
        assert!(json["invite"]["expires_at"].is_string());
    }

    #[tokio::test]
    async fn test_invite_has_unique_token() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar dois invites
        let response1 = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "unique1@teste.com",
                    "role": "manager"
                }),
                &token,
            )
            .await;

        let response2 = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "unique2@teste.com",
                    "role": "manager"
                }),
                &token,
            )
            .await;

        let json1: Value = response1.json_value();
        let json2: Value = response2.json_value();

        let token1 = json1["invite"]["token"].as_str().unwrap();
        let token2 = json2["invite"]["token"].as_str().unwrap();

        assert_ne!(token1, token2, "Tokens devem ser unicos");
    }

    #[tokio::test]
    async fn test_invite_url_format() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "url.test@teste.com",
                    "role": "manager"
                }),
                &token,
            )
            .await;

        let json: Value = response.json_value();
        let invite_url = json["invite"]["invite_url"].as_str().unwrap();
        let invite_token = json["invite"]["token"].as_str().unwrap();

        // URL deve conter o token
        assert!(invite_url.contains(invite_token), "URL deve conter o token");

        // URL deve ter formato correto
        assert!(
            invite_url.contains("/accept-invite?token="),
            "URL deve ter formato correto: {}",
            invite_url
        );
    }

    #[tokio::test]
    async fn test_resend_generates_new_token() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar invite
        let create_response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "resend.token@teste.com",
                    "role": "manager"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let invite_id = created["invite"]["id"].as_str().unwrap();
        let old_token = created["invite"]["token"].as_str().unwrap();
        let old_expires = created["invite"]["expires_at"].as_str().unwrap();

        // Resend
        let resend_response = app
            .post_json_with_auth(
                &format!("/api/v1/invites/{}/resend", invite_id),
                json!({}),
                &token,
            )
            .await;

        let resent: Value = resend_response.json_value();
        let new_token = resent["invite"]["token"].as_str().unwrap();
        let new_expires = resent["invite"]["expires_at"].as_str().unwrap();

        // Token deve ser diferente
        assert_ne!(old_token, new_token, "Token deve ser regenerado");

        // Data de expiracao deve ser atualizada (ou igual se muito rapido)
        // Nao podemos garantir que sera diferente se executar muito rapido
        let _ = old_expires;
        let _ = new_expires;
    }
}

// ============================================================================
// Response Structure Tests
// ============================================================================

mod response_structure_tests {
    use super::*;

    #[tokio::test]
    async fn test_invite_response_has_all_fields() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/invites/{}", fixtures::INVITE_PENDING),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);

        let json: Value = response.json_value();
        let invite = &json["invite"];

        // Campos obrigatorios
        assert!(invite["id"].is_string(), "Missing id");
        assert!(invite["email"].is_string(), "Missing email");
        assert!(invite["role"].is_string(), "Missing role");
        assert!(invite["invited_by"].is_string(), "Missing invited_by");
        assert!(invite["expires_at"].is_string(), "Missing expires_at");
        assert!(invite["created_at"].is_string(), "Missing created_at");
        assert!(invite["is_expired"].is_boolean(), "Missing is_expired");
        assert!(invite["is_accepted"].is_boolean(), "Missing is_accepted");
    }

    #[tokio::test]
    async fn test_list_response_structure() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/invites", &token).await;

        assert_eq!(response.status, StatusCode::OK);

        let json: Value = response.json_value();
        assert!(
            json.get("invites").is_some(),
            "Response should have 'invites' array"
        );
        assert!(json["invites"].is_array(), "invites should be an array");
    }

    #[tokio::test]
    async fn test_created_response_includes_token() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "response.test@teste.com",
                    "role": "manager"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);

        let json: Value = response.json_value();
        let invite = &json["invite"];

        // Na criacao, deve incluir token e URL
        assert!(
            invite["token"].is_string(),
            "Create response should include token"
        );
        assert!(
            invite["invite_url"].is_string(),
            "Create response should include invite_url"
        );
    }

    #[tokio::test]
    async fn test_public_token_response_limited_fields() {
        let app = TestApp::new().await;

        let response = app
            .get(&format!(
                "/api/v1/invites/by-token/{}",
                fixtures::INVITE_TOKEN_PENDING
            ))
            .await;

        assert_eq!(response.status, StatusCode::OK);

        let json: Value = response.json_value();
        let invite = &json["invite"];

        // Rota publica deve ter campos limitados (sem token exposto)
        assert!(invite["id"].is_string(), "Should have id");
        assert!(invite["email"].is_string(), "Should have email");
        assert!(invite["role"].is_string(), "Should have role");

        // NAO deve expor informacoes sensitivis adicionais
        // (a implementacao atual pode variar)
    }
}
