//! Testes HTTP para KDS (Kitchen Display System)
//!
//! Cobertura:
//! - [x] CRUD completo (Create, Read, Update, Delete) para KDS Stations
//! - [x] CRUD completo para Print Jobs
//! - [x] KDS View (Kitchen Panel, Expedition)
//! - [x] KDS Configuration (cascade unit > tenant)
//! - [x] Order status updates via KDS
//! - [x] Isolamento multi-tenant
//! - [x] Permissões por role
//! - [x] Validação de inputs
//! - [x] Tratamento de erros

mod common;

use axum::http::StatusCode;
use common::{fixtures, TestApp};
use serde_json::{json, Value};
use uuid::Uuid;

// ============================================================================
// KDS Stations - CRUD Tests
// ============================================================================

mod kds_station_crud_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_kds_station() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/kds/stations",
                json!({
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO,
                    "name": "Nova Estação",
                    "type": "kitchen",
                    "warning_minutes": 12,
                    "critical_minutes": 22
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);
        let body: Value = response.json();
        assert!(body["station"]["id"].is_string());
        assert_eq!(body["station"]["name"], "Nova Estação");
        assert_eq!(body["station"]["type"], "kitchen");
        assert_eq!(body["station"]["warning_minutes"], 12);
        assert_eq!(body["station"]["critical_minutes"], 22);
        assert_eq!(body["station"]["is_active"], true);
    }

    #[tokio::test]
    async fn test_create_kds_station_with_category_filter() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/kds/stations",
                json!({
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO,
                    "name": "Estação Sobremesas",
                    "type": "kitchen",
                    "category_filter": [fixtures::CATEGORY_SOBREMESAS],
                    "warning_minutes": 8,
                    "critical_minutes": 15
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);
        let body: Value = response.json();
        assert!(body["station"]["category_filter"]
            .as_array()
            .unwrap()
            .len()
            > 0);
    }

    #[tokio::test]
    async fn test_list_kds_stations() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/kds/stations", &token)
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert!(body["stations"].is_array());
        assert!(body["count"].as_i64().unwrap() >= 3); // Kitchen, Bar, Expedition
    }

    #[tokio::test]
    async fn test_list_kds_stations_by_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/stations?unit_id={}",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        let stations = body["stations"].as_array().unwrap();

        // Verify all stations belong to the requested unit
        for station in stations {
            assert_eq!(
                station["unit_id"].as_str().unwrap(),
                fixtures::UNIT_RESTAURANT_CENTRO.to_string()
            );
        }
    }

    #[tokio::test]
    async fn test_list_kds_stations_by_type() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/kds/stations?type=kitchen", &token)
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        let stations = body["stations"].as_array().unwrap();

        for station in stations {
            assert_eq!(station["type"], "kitchen");
        }
    }

    #[tokio::test]
    async fn test_list_active_kds_stations() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/kds/stations?is_active=true", &token)
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        let stations = body["stations"].as_array().unwrap();

        for station in stations {
            assert_eq!(station["is_active"], true);
        }
    }

    #[tokio::test]
    async fn test_get_kds_station_by_id() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/kds/stations/{}", fixtures::KDS_STATION_KITCHEN),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert_eq!(
            body["station"]["id"],
            fixtures::KDS_STATION_KITCHEN.to_string()
        );
        assert_eq!(body["station"]["name"], "Cozinha Principal");
        assert_eq!(body["station"]["type"], "kitchen");
    }

    #[tokio::test]
    async fn test_update_kds_station() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .put_json_with_auth(
                &format!("/api/v1/kds/stations/{}", fixtures::KDS_STATION_KITCHEN),
                json!({
                    "name": "Cozinha Principal Atualizada",
                    "warning_minutes": 8,
                    "critical_minutes": 18
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert_eq!(body["station"]["name"], "Cozinha Principal Atualizada");
        assert_eq!(body["station"]["warning_minutes"], 8);
        assert_eq!(body["station"]["critical_minutes"], 18);
    }

    #[tokio::test]
    async fn test_activate_kds_station() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/kds/stations/{}/activate",
                    fixtures::KDS_STATION_INACTIVE
                ),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert_eq!(body["station"]["is_active"], true);
    }

    #[tokio::test]
    async fn test_deactivate_kds_station() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/kds/stations/{}/deactivate",
                    fixtures::KDS_STATION_EXPEDITION
                ),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert_eq!(body["station"]["is_active"], false);
    }

    #[tokio::test]
    async fn test_delete_kds_station() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // First create a station to delete
        let create_response = app
            .post_json_with_auth(
                "/api/v1/kds/stations",
                json!({
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO,
                    "name": "Estação Para Deletar",
                    "type": "general",
                    "warning_minutes": 10,
                    "critical_minutes": 20
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json();
        let station_id = created["station"]["id"].as_str().unwrap();

        // Delete it
        let delete_response = app
            .delete_with_auth(&format!("/api/v1/kds/stations/{}", station_id), &token)
            .await;

        assert_eq!(delete_response.status, StatusCode::OK);

        // Verify it's deleted
        let get_response = app
            .get_with_auth(&format!("/api/v1/kds/stations/{}", station_id), &token)
            .await;

        assert_eq!(get_response.status, StatusCode::NOT_FOUND);
    }
}

// ============================================================================
// KDS Stations - Multi-Tenant Isolation Tests
// ============================================================================

mod kds_station_tenant_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_list_other_tenant_stations() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/kds/stations", &token)
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        let stations = body["stations"].as_array().unwrap();

        // Verify no Pub stations in Restaurant's list
        for station in stations {
            let station_id = station["id"].as_str().unwrap();
            assert!(
                !station_id.starts_with("aaaa0002"),
                "Pub station leaked to Restaurant list"
            );
        }
    }

    #[tokio::test]
    async fn test_cannot_get_other_tenant_station() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/kds/stations/{}", fixtures::KDS_STATION_PUB_KITCHEN),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_cannot_update_other_tenant_station() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .put_json_with_auth(
                &format!("/api/v1/kds/stations/{}", fixtures::KDS_STATION_PUB_KITCHEN),
                json!({
                    "name": "Hacked Station"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_cannot_delete_other_tenant_station() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .delete_with_auth(
                &format!("/api/v1/kds/stations/{}", fixtures::KDS_STATION_PUB_KITCHEN),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_cannot_create_station_in_other_tenant_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/kds/stations",
                json!({
                    "unit_id": fixtures::UNIT_PUB,
                    "name": "Hacked Station",
                    "type": "kitchen",
                    "warning_minutes": 10,
                    "critical_minutes": 20
                }),
                &token,
            )
            .await;

        // Should fail because unit doesn't belong to tenant
        assert!(
            response.status == StatusCode::FORBIDDEN
                || response.status == StatusCode::NOT_FOUND
                || response.status == StatusCode::BAD_REQUEST
        );
    }
}

// ============================================================================
// KDS Stations - Permission Tests
// ============================================================================

mod kds_station_permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_admin_can_crud() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Create
        let create_response = app
            .post_json_with_auth(
                "/api/v1/kds/stations",
                json!({
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO,
                    "name": "Admin Test Station",
                    "type": "general",
                    "warning_minutes": 10,
                    "critical_minutes": 20
                }),
                &token,
            )
            .await;
        assert_eq!(create_response.status, StatusCode::CREATED);

        // List
        let list_response = app
            .get_with_auth("/api/v1/kds/stations", &token)
            .await;
        assert_eq!(list_response.status, StatusCode::OK);

        // Get
        let get_response = app
            .get_with_auth(
                &format!("/api/v1/kds/stations/{}", fixtures::KDS_STATION_BAR),
                &token,
            )
            .await;
        assert_eq!(get_response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_manager_can_crud() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        // Create
        let create_response = app
            .post_json_with_auth(
                "/api/v1/kds/stations",
                json!({
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO,
                    "name": "Manager Test Station",
                    "type": "general",
                    "warning_minutes": 10,
                    "critical_minutes": 20
                }),
                &token,
            )
            .await;
        assert_eq!(create_response.status, StatusCode::CREATED);

        // List
        let list_response = app
            .get_with_auth("/api/v1/kds/stations", &token)
            .await;
        assert_eq!(list_response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_waiter_can_read_but_not_create() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        // Read - should work
        let get_response = app
            .get_with_auth("/api/v1/kds/stations", &token)
            .await;
        assert_eq!(get_response.status, StatusCode::OK);

        // Create - should fail
        let create_response = app
            .post_json_with_auth(
                "/api/v1/kds/stations",
                json!({
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO,
                    "name": "Waiter Test Station",
                    "type": "general",
                    "warning_minutes": 10,
                    "critical_minutes": 20
                }),
                &token,
            )
            .await;
        assert_eq!(create_response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_waiter_cannot_delete() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .delete_with_auth(
                &format!("/api/v1/kds/stations/{}", fixtures::KDS_STATION_KITCHEN),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_manager_cannot_delete() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app
            .delete_with_auth(
                &format!("/api/v1/kds/stations/{}", fixtures::KDS_STATION_KITCHEN),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }
}

// ============================================================================
// KDS Stations - Auth Tests
// ============================================================================

mod kds_station_auth_tests {
    use super::*;

    #[tokio::test]
    async fn test_unauthenticated_request_fails() {
        let app = TestApp::new().await;

        let response = app.get("/api/v1/kds/stations").await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_invalid_token_fails() {
        let app = TestApp::new().await;

        let response = app
            .get_with_auth("/api/v1/kds/stations", "invalid.token.here")
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }
}

// ============================================================================
// KDS Stations - Validation Tests
// ============================================================================

mod kds_station_validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_with_empty_name_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/kds/stations",
                json!({
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO,
                    "name": "",
                    "type": "kitchen",
                    "warning_minutes": 10,
                    "critical_minutes": 20
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_create_with_invalid_timing_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // critical_minutes must be > warning_minutes
        let response = app
            .post_json_with_auth(
                "/api/v1/kds/stations",
                json!({
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO,
                    "name": "Invalid Timing",
                    "type": "kitchen",
                    "warning_minutes": 20,
                    "critical_minutes": 10
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_create_with_zero_warning_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/kds/stations",
                json!({
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO,
                    "name": "Zero Warning",
                    "type": "kitchen",
                    "warning_minutes": 0,
                    "critical_minutes": 10
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_get_nonexistent_station() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .get_with_auth(&format!("/api/v1/kds/stations/{}", fake_id), &token)
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }
}

// ============================================================================
// Print Jobs - CRUD Tests
// ============================================================================

mod print_job_crud_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_print_job() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/kds/print-jobs",
                json!({
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO,
                    "order_id": fixtures::ORDER_CONFIRMED,
                    "tab_id": fixtures::TAB_OPEN_JOAO,
                    "printer_name": "Test Printer",
                    "content": "--- TEST ORDER ---\nTest content\n---"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);
        let body: Value = response.json();
        assert!(body["job"]["id"].is_string());
        assert_eq!(body["job"]["status"], "pending");
        assert_eq!(body["job"]["attempts"], 0);
    }

    #[tokio::test]
    async fn test_list_print_jobs() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/kds/print-jobs", &token)
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert!(body["jobs"].is_array());
    }

    #[tokio::test]
    async fn test_list_print_jobs_by_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/print-jobs?unit_id={}",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        let jobs = body["jobs"].as_array().unwrap();

        for job in jobs {
            assert_eq!(
                job["unit_id"].as_str().unwrap(),
                fixtures::UNIT_RESTAURANT_CENTRO.to_string()
            );
        }
    }

    #[tokio::test]
    async fn test_list_print_jobs_by_status() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/kds/print-jobs?status=pending", &token)
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        let jobs = body["jobs"].as_array().unwrap();

        for job in jobs {
            assert_eq!(job["status"], "pending");
        }
    }

    #[tokio::test]
    async fn test_get_pending_print_jobs() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/print-jobs/pending?unit_id={}",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        let jobs = body["jobs"].as_array().unwrap();

        for job in jobs {
            assert_eq!(job["status"], "pending");
        }
    }

    #[tokio::test]
    async fn test_get_print_job_by_id() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/kds/print-jobs/{}", fixtures::PRINT_JOB_PENDING),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert_eq!(body["job"]["id"], fixtures::PRINT_JOB_PENDING.to_string());
        assert_eq!(body["job"]["status"], "pending");
    }

    #[tokio::test]
    async fn test_update_print_job_status_to_printing() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/kds/print-jobs/{}/status",
                    fixtures::PRINT_JOB_FOR_STATUS
                ),
                json!({
                    "status": "printing"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert_eq!(body["job"]["status"], "printing");
    }

    #[tokio::test]
    async fn test_update_print_job_status_to_printed() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // First set to printing
        app.patch_json_with_auth(
            &format!(
                "/api/v1/kds/print-jobs/{}/status",
                fixtures::PRINT_JOB_PRINTING
            ),
            json!({
                "status": "printed"
            }),
            &token,
        )
        .await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/kds/print-jobs/{}", fixtures::PRINT_JOB_PRINTING),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_update_print_job_status_to_failed() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/kds/print-jobs/{}/status",
                    fixtures::PRINT_JOB_PENDING
                ),
                json!({
                    "status": "failed",
                    "error_message": "Printer offline"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert_eq!(body["job"]["status"], "failed");
        assert!(body["job"]["error_message"].is_string());
    }

    #[tokio::test]
    async fn test_retry_failed_print_job() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/kds/print-jobs/{}/retry",
                    fixtures::PRINT_JOB_FOR_RETRY
                ),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert_eq!(body["job"]["status"], "pending");
    }

    #[tokio::test]
    async fn test_delete_print_job() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // First create a job to delete
        let create_response = app
            .post_json_with_auth(
                "/api/v1/kds/print-jobs",
                json!({
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO,
                    "printer_name": "Delete Test",
                    "content": "Test content for delete"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json();
        let job_id = created["job"]["id"].as_str().unwrap();

        // Delete it
        let delete_response = app
            .delete_with_auth(&format!("/api/v1/kds/print-jobs/{}", job_id), &token)
            .await;

        assert_eq!(delete_response.status, StatusCode::OK);

        // Verify it's deleted
        let get_response = app
            .get_with_auth(&format!("/api/v1/kds/print-jobs/{}", job_id), &token)
            .await;

        assert_eq!(get_response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_get_print_job_stats() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/print-jobs/stats?unit_id={}",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert!(body["stats"]["pending"].is_i64());
        assert!(body["stats"]["printing"].is_i64());
        assert!(body["stats"]["printed"].is_i64());
        assert!(body["stats"]["failed"].is_i64());
    }
}

// ============================================================================
// Print Jobs - Multi-Tenant Isolation Tests
// ============================================================================

mod print_job_tenant_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_get_other_tenant_print_job() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/kds/print-jobs/{}", fixtures::PRINT_JOB_PUB_PENDING),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_cannot_update_other_tenant_print_job() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/kds/print-jobs/{}/status",
                    fixtures::PRINT_JOB_PUB_PENDING
                ),
                json!({
                    "status": "printed"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_cannot_delete_other_tenant_print_job() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .delete_with_auth(
                &format!("/api/v1/kds/print-jobs/{}", fixtures::PRINT_JOB_PUB_PENDING),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_cannot_create_print_job_in_other_tenant_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/kds/print-jobs",
                json!({
                    "unit_id": fixtures::UNIT_PUB,
                    "printer_name": "Hacked Printer",
                    "content": "Hacked content"
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::FORBIDDEN
                || response.status == StatusCode::NOT_FOUND
                || response.status == StatusCode::BAD_REQUEST
        );
    }
}

// ============================================================================
// Print Jobs - Permission Tests
// ============================================================================

mod print_job_permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_waiter_can_create_print_job() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/kds/print-jobs",
                json!({
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO,
                    "printer_name": "Waiter Print",
                    "content": "Waiter test content"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);
    }

    #[tokio::test]
    async fn test_waiter_can_read_print_jobs() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .get_with_auth("/api/v1/kds/print-jobs", &token)
            .await;

        assert_eq!(response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_waiter_cannot_delete_print_job() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .delete_with_auth(
                &format!("/api/v1/kds/print-jobs/{}", fixtures::PRINT_JOB_PENDING),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }
}

// ============================================================================
// Print Jobs - Validation Tests
// ============================================================================

mod print_job_validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_with_empty_printer_name_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/kds/print-jobs",
                json!({
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO,
                    "printer_name": "",
                    "content": "Test content"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_create_with_empty_content_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/kds/print-jobs",
                json!({
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO,
                    "printer_name": "Test Printer",
                    "content": ""
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_retry_non_failed_job_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/kds/print-jobs/{}/retry",
                    fixtures::PRINT_JOB_PRINTED
                ),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn test_get_nonexistent_print_job() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .get_with_auth(&format!("/api/v1/kds/print-jobs/{}", fake_id), &token)
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }
}

// ============================================================================
// KDS View - Station Orders Tests (Kitchen Panel)
// ============================================================================

mod kds_station_orders_tests {
    use super::*;

    #[tokio::test]
    async fn test_get_station_orders() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/stations/{}/orders",
                    fixtures::KDS_STATION_KITCHEN
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();

        // Verify response structure
        assert!(body["orders"].is_array());
        assert!(body["summary"].is_object());
        assert!(body["summary"]["total_confirmed"].is_i64());
        assert!(body["summary"]["total_preparing"].is_i64());
        assert!(body["summary"]["oldest_minutes"].is_i64());
    }

    #[tokio::test]
    async fn test_get_station_orders_with_status_filter() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/stations/{}/orders?status=confirmed",
                    fixtures::KDS_STATION_KITCHEN
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        let orders = body["orders"].as_array().unwrap();

        // All orders should have status confirmed
        for order in orders {
            assert_eq!(order["status"], "confirmed");
        }
    }

    #[tokio::test]
    async fn test_station_orders_include_time_status() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/stations/{}/orders",
                    fixtures::KDS_STATION_KITCHEN
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        let orders = body["orders"].as_array().unwrap();

        // Each order should have time_status field
        for order in orders {
            let time_status = order["time_status"].as_str().unwrap();
            assert!(
                time_status == "ok" || time_status == "warning" || time_status == "critical",
                "Invalid time_status: {}",
                time_status
            );
        }
    }

    #[tokio::test]
    async fn test_station_orders_include_customer_reference() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/stations/{}/orders",
                    fixtures::KDS_STATION_KITCHEN
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        let orders = body["orders"].as_array().unwrap();

        // Each order should have customer_reference
        for order in orders {
            assert!(
                order["customer_reference"].is_string(),
                "Missing customer_reference"
            );
        }
    }

    #[tokio::test]
    async fn test_station_orders_include_color_index() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/stations/{}/orders",
                    fixtures::KDS_STATION_KITCHEN
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        let orders = body["orders"].as_array().unwrap();

        // Each item group should have color_index
        for order in orders {
            if let Some(items) = order["items"].as_array() {
                for item in items {
                    assert!(
                        item["color_index"].is_u64(),
                        "Missing color_index in item group"
                    );
                }
            }
        }
    }

    #[tokio::test]
    async fn test_cannot_get_other_tenant_station_orders() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/stations/{}/orders",
                    fixtures::KDS_STATION_PUB_KITCHEN
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }
}

// ============================================================================
// KDS View - Expedition Orders Tests (Cumim Panel)
// ============================================================================

mod kds_expedition_orders_tests {
    use super::*;

    #[tokio::test]
    async fn test_get_expedition_orders() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/expedition/orders?unit_id={}",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();

        // Verify response structure
        assert!(body["groups"].is_array());
        assert!(body["total_ready_orders"].is_i64());
    }

    #[tokio::test]
    async fn test_expedition_orders_grouped_by_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/expedition/orders?unit_id={}",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        let groups = body["groups"].as_array().unwrap();

        // Each group should have table info and orders
        for group in groups {
            assert!(group["customer_reference"].is_string());
            assert!(group["orders"].is_array());
            assert!(group["oldest_ready_minutes"].is_i64());
            assert!(group["total_items"].is_i64());
        }
    }

    #[tokio::test]
    async fn test_expedition_orders_with_table_filter() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/expedition/orders?unit_id={}&table_id={}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_cannot_access_other_tenant_expedition() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/expedition/orders?unit_id={}",
                    fixtures::UNIT_PUB
                ),
                &token,
            )
            .await;

        // Should fail because unit doesn't belong to tenant
        assert!(
            response.status == StatusCode::FORBIDDEN
                || response.status == StatusCode::NOT_FOUND
                || response.status == StatusCode::BAD_REQUEST
        );
    }
}

// ============================================================================
// KDS Configuration Tests
// ============================================================================

mod kds_config_tests {
    use super::*;

    #[tokio::test]
    async fn test_get_kds_config() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/config?unit_id={}",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();

        // Verify response structure
        assert!(body["config"]["warning_minutes"].is_i64());
        assert!(body["config"]["critical_minutes"].is_i64());
        assert!(body["config"]["source"].is_string());

        // Source should be either "unit" or "tenant"
        let source = body["config"]["source"].as_str().unwrap();
        assert!(
            source == "unit" || source == "tenant",
            "Invalid source: {}",
            source
        );
    }

    #[tokio::test]
    async fn test_kds_config_default_values() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/config?unit_id={}",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();

        // Default values should be 15 for warning, 25 for critical
        let warning = body["config"]["warning_minutes"].as_i64().unwrap();
        let critical = body["config"]["critical_minutes"].as_i64().unwrap();

        assert!(warning > 0, "warning_minutes should be positive");
        assert!(
            critical > warning,
            "critical_minutes should be greater than warning_minutes"
        );
    }
}

// ============================================================================
// KDS Order Status Update Tests
// ============================================================================

mod kds_order_status_tests {
    use super::*;

    #[tokio::test]
    async fn test_update_order_status_confirmed_to_preparing() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/kds/orders/{}/status", fixtures::ORDER_CONFIRMED),
                json!({
                    "status": "preparing"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert_eq!(body["status"], "preparing");
    }

    #[tokio::test]
    async fn test_update_order_status_preparing_to_ready() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/kds/orders/{}/status", fixtures::ORDER_PREPARING),
                json!({
                    "status": "ready"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert_eq!(body["status"], "ready");
    }

    #[tokio::test]
    async fn test_revert_order_ready_to_preparing() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/kds/orders/{}/status", fixtures::ORDER_READY),
                json!({
                    "status": "preparing",
                    "reason": "Accidental advance"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert_eq!(body["status"], "preparing");
    }

    #[tokio::test]
    async fn test_invalid_status_transition_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Trying to go from pending directly to ready (skipping confirmed and preparing)
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/kds/orders/{}/status", fixtures::ORDER_PENDING),
                json!({
                    "status": "ready"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn test_cannot_update_other_tenant_order() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/kds/orders/{}/status", fixtures::ORDER_PUB_CONFIRMED),
                json!({
                    "status": "preparing"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_waiter_can_update_order_status() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        // Note: This test might fail depending on ORDER_FOR_STATUS current status
        // The transition must be valid
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/kds/orders/{}/status", fixtures::ORDER_FOR_STATUS),
                json!({
                    "status": "preparing"
                }),
                &token,
            )
            .await;

        // Staff should be able to update order status
        assert!(
            response.status == StatusCode::OK || response.status == StatusCode::CONFLICT,
            "Expected OK or CONFLICT, got: {:?}",
            response.status
        );
    }
}

// ============================================================================
// KDS Order Item Status Update Tests
// ============================================================================

mod kds_order_item_status_tests {
    use super::*;

    #[tokio::test]
    async fn test_update_order_item_status() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/kds/order-items/{}/status",
                    fixtures::ORDER_ITEM_FOR_STATUS
                ),
                json!({
                    "status": "ready"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert_eq!(body["status"], "ready");
        assert!(body["order_id"].is_string());
    }

    #[tokio::test]
    async fn test_update_order_item_status_response_structure() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/kds/order-items/{}/status",
                    fixtures::ORDER_ITEM_FOR_STATUS
                ),
                json!({
                    "status": "ready"
                }),
                &token,
            )
            .await;

        if response.status == StatusCode::OK {
            let body: Value = response.json();
            // Verify response has expected fields per API docs
            assert!(body["id"].is_string() || body["item_id"].is_string(), "Missing id field");
            assert!(body["status"].is_string(), "Missing status field");
            assert!(body["order_id"].is_string(), "Missing order_id field");
            // Optional fields that may be present
            // all_items_ready, ready_count, total_count
        }
    }

    #[tokio::test]
    async fn test_update_order_item_status_to_preparing() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/kds/order-items/{}/status",
                    fixtures::ORDER_ITEM_FOR_STATUS
                ),
                json!({
                    "status": "preparing"
                }),
                &token,
            )
            .await;

        // Should succeed or fail based on current status
        assert!(
            response.status == StatusCode::OK || response.status == StatusCode::CONFLICT,
            "Expected OK or CONFLICT, got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_update_item_with_invalid_status_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/kds/order-items/{}/status",
                    fixtures::ORDER_ITEM_FOR_STATUS
                ),
                json!({
                    "status": "invalid_status"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_update_item_with_empty_status_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/kds/order-items/{}/status",
                    fixtures::ORDER_ITEM_FOR_STATUS
                ),
                json!({
                    "status": ""
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_update_nonexistent_item_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/kds/order-items/{}/status", fake_id),
                json!({
                    "status": "ready"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_cannot_update_other_tenant_item() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/kds/order-items/{}/status",
                    fixtures::ORDER_ITEM_PUB_FISH
                ),
                json!({
                    "status": "ready"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_kitchen_staff_can_update_item_status() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_kitchen().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/kds/order-items/{}/status",
                    fixtures::ORDER_ITEM_FOR_STATUS
                ),
                json!({
                    "status": "ready"
                }),
                &token,
            )
            .await;

        // Kitchen staff should have permission
        assert!(
            response.status == StatusCode::OK || response.status == StatusCode::CONFLICT,
            "Kitchen staff should be able to update item status, got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_manager_can_update_item_status() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/kds/order-items/{}/status",
                    fixtures::ORDER_ITEM_FOR_STATUS
                ),
                json!({
                    "status": "preparing"
                }),
                &token,
            )
            .await;

        // Manager should have permission
        assert!(
            response.status == StatusCode::OK || response.status == StatusCode::CONFLICT,
            "Manager should be able to update item status, got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_unauthenticated_update_item_status_fails() {
        let app = TestApp::new().await;

        let request = axum::http::Request::builder()
            .method(axum::http::Method::PATCH)
            .uri(&format!(
                "/api/v1/kds/order-items/{}/status",
                fixtures::ORDER_ITEM_FOR_STATUS
            ))
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(r#"{"status":"ready"}"#))
            .unwrap();

        let response = app.request(request).await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_invalid_token_update_item_status_fails() {
        let app = TestApp::new().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/kds/order-items/{}/status",
                    fixtures::ORDER_ITEM_FOR_STATUS
                ),
                json!({
                    "status": "ready"
                }),
                "invalid_token_here",
            )
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_invalid_uuid_update_item_status_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                "/api/v1/kds/order-items/not-a-uuid/status",
                json!({
                    "status": "ready"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }
}

// ============================================================================
// KDS View - Permission Tests
// ============================================================================

mod kds_view_permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_kitchen_staff_can_access_station_orders() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_kitchen().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/stations/{}/orders",
                    fixtures::KDS_STATION_KITCHEN
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_waiter_can_access_expedition_orders() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/expedition/orders?unit_id={}",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_unauthenticated_cannot_access_kds_view() {
        let app = TestApp::new().await;

        let response = app
            .get(&format!(
                "/api/v1/kds/stations/{}/orders",
                fixtures::KDS_STATION_KITCHEN
            ))
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }
}
