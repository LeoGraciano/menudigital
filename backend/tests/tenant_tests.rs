//! Tenant CRUD Integration Tests
//!
//! These tests verify the complete tenant management functionality:
//! - Create tenant (Super Admin only)
//! - List tenants with pagination
//! - Get tenant by ID and slug
//! - Update tenant data
//! - Update tenant settings (customizable per tenant)
//! - Update tenant status (suspend/reactivate)
//! - Update tenant subscription
//!
//! Note: Tenants cannot be deleted once created. Use status update to suspend.

mod common;

use common::{cleanup_test_db, fixtures, load_fixtures, setup_test_db};
use uuid::Uuid;

// ============================================================================
// Repository Tests
// ============================================================================

mod repository_tests {
    use super::*;

    // Test-specific UUIDs (different from fixtures to avoid conflicts)
    const TEST_TENANT_CREATE: Uuid = Uuid::from_u128(0xaaaa0001_0001_0001_0001_000000000001);
    const TEST_TENANT_CNPJ: Uuid = Uuid::from_u128(0xaaaa0001_0001_0001_0001_000000000002);
    const TEST_TENANT_DUP_CNPJ_1: Uuid = Uuid::from_u128(0xaaaa0001_0001_0001_0001_000000000003);
    const TEST_TENANT_DUP_CNPJ_2: Uuid = Uuid::from_u128(0xaaaa0001_0001_0001_0001_000000000004);

    #[tokio::test]
    async fn test_create_tenant() {
        let pool = setup_test_db().await;

        // Use upsert to allow re-running tests
        let result = sqlx::query(
            r#"
            INSERT INTO tenants (id, slug, name, business_type, contact_email)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (id) DO UPDATE SET
                name = EXCLUDED.name,
                updated_at = NOW()
            RETURNING id
            "#,
        )
        .bind(TEST_TENANT_CREATE)
        .bind("test-tenant-create")
        .bind("Test Tenant Create")
        .bind("restaurant")
        .bind("test-create@example.com")
        .fetch_one(&pool)
        .await;

        assert!(result.is_ok(), "Should create tenant successfully");
    }

    #[tokio::test]
    async fn test_create_tenant_with_cnpj() {
        let pool = setup_test_db().await;

        // Use upsert to allow re-running tests
        let result = sqlx::query(
            r#"
            INSERT INTO tenants (id, slug, name, business_type, cnpj, contact_email)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (id) DO UPDATE SET
                name = EXCLUDED.name,
                cnpj = EXCLUDED.cnpj,
                updated_at = NOW()
            RETURNING id
            "#,
        )
        .bind(TEST_TENANT_CNPJ)
        .bind("tenant-with-cnpj-test")
        .bind("Tenant With CNPJ Test")
        .bind("bar")
        .bind("99.888.777/0001-66")
        .bind("test-cnpj@example.com")
        .fetch_one(&pool)
        .await;

        assert!(result.is_ok(), "Should create tenant with CNPJ");
    }

    #[tokio::test]
    async fn test_create_tenant_duplicate_slug_fails() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Try to create tenant with existing slug
        let result = sqlx::query(
            r#"
            INSERT INTO tenants (slug, name, business_type, contact_email)
            VALUES ($1, $2, $3, $4)
            "#,
        )
        .bind("restaurante-bom-sabor") // Already exists in fixtures
        .bind("Duplicate Tenant")
        .bind("restaurant")
        .bind("duplicate@example.com")
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail with duplicate slug");
    }

    #[tokio::test]
    async fn test_create_tenant_duplicate_cnpj_fails() {
        let pool = setup_test_db().await;

        // Use unique CNPJ for this test (different from fixtures)
        let unique_cnpj = "55.444.333/0001-22";

        // Create/update first tenant with CNPJ using upsert
        sqlx::query(
            r#"
            INSERT INTO tenants (id, slug, name, business_type, cnpj, contact_email)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (id) DO UPDATE SET
                cnpj = EXCLUDED.cnpj,
                updated_at = NOW()
            "#,
        )
        .bind(TEST_TENANT_DUP_CNPJ_1)
        .bind("tenant-dup-cnpj-one")
        .bind("Tenant Dup CNPJ One")
        .bind("restaurant")
        .bind(unique_cnpj)
        .bind("dup-one@example.com")
        .execute(&pool)
        .await
        .expect("First tenant should be created");

        // Try to create second tenant with same CNPJ (should fail)
        let result = sqlx::query(
            r#"
            INSERT INTO tenants (id, slug, name, business_type, cnpj, contact_email)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(TEST_TENANT_DUP_CNPJ_2)
        .bind("tenant-dup-cnpj-two")
        .bind("Tenant Dup CNPJ Two")
        .bind("restaurant")
        .bind(unique_cnpj) // Same CNPJ - should fail
        .bind("dup-two@example.com")
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail with duplicate CNPJ");
    }

    #[tokio::test]
    async fn test_find_tenant_by_id() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Use TENANT_PUB which is not modified by other tests
        let tenant: Option<(String, String)> =
            sqlx::query_as("SELECT slug, name FROM tenants WHERE id = $1")
                .bind(fixtures::TENANT_PUB)
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(tenant.is_some(), "Tenant should exist");
        let (slug, name) = tenant.unwrap();
        assert_eq!(slug, "pub-irlandes");
        assert_eq!(name, "The Irish Pub");
    }

    #[tokio::test]
    async fn test_find_tenant_by_slug() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let tenant: Option<(Uuid, String)> =
            sqlx::query_as("SELECT id, name FROM tenants WHERE slug = $1")
                .bind("pub-irlandes")
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(tenant.is_some(), "Tenant should exist");
        let (id, name) = tenant.unwrap();
        assert_eq!(id, fixtures::TENANT_PUB);
        assert_eq!(name, "The Irish Pub");
    }

    #[tokio::test]
    async fn test_find_tenant_not_found() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let tenant: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM tenants WHERE id = $1")
            .bind(Uuid::new_v4()) // Random UUID that doesn't exist
            .fetch_optional(&pool)
            .await
            .expect("Query should succeed");

        assert!(tenant.is_none(), "Tenant should not exist");
    }

    #[tokio::test]
    async fn test_list_tenants_with_pagination() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Get first 2 tenants
        let tenants: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, slug FROM tenants ORDER BY created_at LIMIT $1 OFFSET $2")
                .bind(2i64)
                .bind(0i64)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(tenants.len(), 2, "Should return 2 tenants");

        // Get next page
        let page2: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, slug FROM tenants ORDER BY created_at LIMIT $1 OFFSET $2")
                .bind(2i64)
                .bind(2i64)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        assert!(page2.len() <= 2, "Should return at most 2 tenants");
    }

    #[tokio::test]
    async fn test_count_tenants() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tenants")
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert!(count >= 3, "Should have at least 3 tenants from fixtures");
    }

    #[tokio::test]
    async fn test_update_tenant() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Update tenant
        sqlx::query(
            r#"
            UPDATE tenants
            SET name = $2, phone = $3, updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind("Restaurante Bom Sabor - Updated")
        .bind("(11) 99999-9999")
        .execute(&pool)
        .await
        .expect("Update should succeed");

        // Verify update
        let tenant: (String, Option<String>) =
            sqlx::query_as("SELECT name, phone FROM tenants WHERE id = $1")
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(tenant.0, "Restaurante Bom Sabor - Updated");
        assert_eq!(tenant.1, Some("(11) 99999-9999".to_string()));
    }

    #[tokio::test]
    async fn test_update_tenant_status() {
        let pool = setup_test_db().await;

        // Create a dedicated tenant for this test using upsert
        let test_tenant_id = Uuid::from_u128(0xaaaa0001_0001_0001_0001_000000000011);
        sqlx::query(
            r#"
            INSERT INTO tenants (id, slug, name, business_type, contact_email, status)
            VALUES ($1, $2, $3, $4, $5, 'active')
            ON CONFLICT (id) DO UPDATE SET
                status = 'active',
                updated_at = NOW()
            "#,
        )
        .bind(test_tenant_id)
        .bind("test-status-tenant")
        .bind("Test Status Tenant")
        .bind("restaurant")
        .bind("status-test@example.com")
        .execute(&pool)
        .await
        .expect("Should create test tenant");

        // Suspend tenant
        sqlx::query(
            r#"
            UPDATE tenants
            SET status = $2, updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(test_tenant_id)
        .bind("suspended")
        .execute(&pool)
        .await
        .expect("Update should succeed");

        // Verify status
        let (status,): (String,) = sqlx::query_as("SELECT status FROM tenants WHERE id = $1")
            .bind(test_tenant_id)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(status, "suspended");
    }

    #[tokio::test]
    async fn test_update_tenant_subscription() {
        let pool = setup_test_db().await;

        // Create a dedicated tenant for this test using upsert
        let test_tenant_id = Uuid::from_u128(0xaaaa0001_0001_0001_0001_000000000010);
        sqlx::query(
            r#"
            INSERT INTO tenants (id, slug, name, business_type, contact_email)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (id) DO UPDATE SET
                subscription_plan = 'trial',
                billing_type = 'per_unit',
                payment_mode = 'manual',
                updated_at = NOW()
            "#,
        )
        .bind(test_tenant_id)
        .bind("test-subscription-tenant")
        .bind("Test Subscription Tenant")
        .bind("restaurant")
        .bind("subscription-test@example.com")
        .execute(&pool)
        .await
        .expect("Should create test tenant");

        // Update subscription
        sqlx::query(
            r#"
            UPDATE tenants
            SET subscription_plan = $2, billing_type = $3, payment_mode = $4, updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(test_tenant_id)
        .bind("professional")
        .bind("per_order")
        .bind("integrated")
        .execute(&pool)
        .await
        .expect("Update should succeed");

        // Verify subscription
        let (plan, billing, payment): (String, String, String) = sqlx::query_as(
            "SELECT subscription_plan, billing_type, payment_mode FROM tenants WHERE id = $1",
        )
        .bind(test_tenant_id)
        .fetch_one(&pool)
        .await
        .expect("Query should succeed");

        assert_eq!(plan, "professional");
        assert_eq!(billing, "per_order");
        assert_eq!(payment, "integrated");
    }

    #[tokio::test]
    async fn test_update_tenant_settings() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let new_settings = serde_json::json!({
            "roles": [
                {
                    "system_role": "waiter",
                    "display_name_pt": "Atendente",
                    "display_name_en": "Attendant",
                    "is_enabled": true
                }
            ],
            "theme": {
                "primary_color": "#FF5733"
            }
        });

        // Update settings
        sqlx::query(
            r#"
            UPDATE tenants
            SET settings = $2, updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(&new_settings)
        .execute(&pool)
        .await
        .expect("Update should succeed");

        // Verify settings
        let (settings,): (serde_json::Value,) =
            sqlx::query_as("SELECT settings FROM tenants WHERE id = $1")
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(settings["theme"]["primary_color"], "#FF5733");
    }

    #[tokio::test]
    async fn test_tenant_business_types() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Verify each business type exists
        let restaurant: (String,) =
            sqlx::query_as("SELECT business_type FROM tenants WHERE id = $1")
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");
        assert_eq!(restaurant.0, "restaurant");

        let pub_tenant: (String,) =
            sqlx::query_as("SELECT business_type FROM tenants WHERE id = $1")
                .bind(fixtures::TENANT_PUB)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");
        assert_eq!(pub_tenant.0, "pub");

        let hybrid: (String,) = sqlx::query_as("SELECT business_type FROM tenants WHERE id = $1")
            .bind(fixtures::TENANT_HYBRID)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");
        assert_eq!(hybrid.0, "hybrid");
    }

    #[tokio::test]
    async fn test_filter_tenants_by_status() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Get all active tenants
        let active_tenants: Vec<(Uuid,)> =
            sqlx::query_as("SELECT id FROM tenants WHERE status = $1")
                .bind("active")
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        assert!(
            !active_tenants.is_empty(),
            "Should have at least one active tenant"
        );
    }
}

// ============================================================================
// Service Tests (Business Logic)
// ============================================================================

mod service_tests {
    use super::*;

    #[tokio::test]
    async fn test_slug_uniqueness_check() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Check if existing slug is detected
        let (exists,): (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM tenants WHERE slug = $1)")
                .bind("restaurante-bom-sabor")
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(exists, "Existing slug should be detected");

        // Check if new slug is available
        let (exists,): (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM tenants WHERE slug = $1)")
                .bind("new-unique-slug")
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(!exists, "New slug should be available");
    }

    #[tokio::test]
    async fn test_cnpj_uniqueness_check_with_exclusion() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        // Use a unique CNPJ that doesn't exist in fixtures
        let unique_cnpj = "88.888.888/0001-88";

        // Create tenant with CNPJ
        let (tenant_id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO tenants (slug, name, business_type, cnpj, contact_email)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id
            "#,
        )
        .bind("tenant-cnpj-exclusion-test")
        .bind("CNPJ Exclusion Test Tenant")
        .bind("restaurant")
        .bind(unique_cnpj)
        .bind("cnpj-exclusion@example.com")
        .fetch_one(&pool)
        .await
        .expect("Insert should succeed");

        // Check CNPJ exists (without exclusion)
        let (exists,): (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM tenants WHERE cnpj = $1)")
                .bind(unique_cnpj)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(exists, "CNPJ should exist");

        // Check CNPJ with exclusion (for update scenario)
        let (exists,): (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM tenants WHERE cnpj = $1 AND id != $2)")
                .bind(unique_cnpj)
                .bind(tenant_id)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(!exists, "CNPJ should not exist when excluding own tenant");
    }

    #[tokio::test]
    async fn test_tenant_default_values() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        // Create tenant with minimal data
        let (id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO tenants (slug, name, business_type, contact_email)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
        )
        .bind("minimal-tenant")
        .bind("Minimal Tenant")
        .bind("restaurant")
        .bind("minimal@example.com")
        .fetch_one(&pool)
        .await
        .expect("Insert should succeed");

        // Verify defaults
        let tenant: (String, String, String, String, String) = sqlx::query_as(
            "SELECT status, subscription_plan, billing_type, payment_mode, default_language FROM tenants WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&pool)
        .await
        .expect("Query should succeed");

        assert_eq!(tenant.0, "active", "Default status should be active");
        assert_eq!(tenant.1, "trial", "Default plan should be trial");
        assert_eq!(tenant.2, "per_unit", "Default billing should be per_unit");
        assert_eq!(tenant.3, "manual", "Default payment mode should be manual");
        assert_eq!(tenant.4, "pt-BR", "Default language should be pt-BR");
    }
}

// ============================================================================
// Validation Tests
// ============================================================================

mod validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_business_type_constraint() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        // Valid business types
        for business_type in ["restaurant", "bar", "pub", "hybrid"] {
            let result = sqlx::query(
                r#"
                INSERT INTO tenants (slug, name, business_type, contact_email)
                VALUES ($1, $2, $3, $4)
                "#,
            )
            .bind(format!("test-{}", business_type))
            .bind(format!("Test {}", business_type))
            .bind(business_type)
            .bind(format!("{}@example.com", business_type))
            .execute(&pool)
            .await;

            assert!(
                result.is_ok(),
                "Business type '{}' should be valid",
                business_type
            );
        }

        // Invalid business type
        let result = sqlx::query(
            r#"
            INSERT INTO tenants (slug, name, business_type, contact_email)
            VALUES ($1, $2, $3, $4)
            "#,
        )
        .bind("test-invalid")
        .bind("Test Invalid")
        .bind("invalid_type")
        .bind("invalid@example.com")
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Invalid business type should fail");
    }

    #[tokio::test]
    async fn test_status_constraint() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Valid statuses
        for status in ["active", "suspended", "cancelled", "trial"] {
            let result = sqlx::query("UPDATE tenants SET status = $1 WHERE id = $2")
                .bind(status)
                .bind(fixtures::TENANT_RESTAURANT)
                .execute(&pool)
                .await;

            assert!(result.is_ok(), "Status '{}' should be valid", status);
        }

        // Reset to active for other tests
        sqlx::query("UPDATE tenants SET status = 'active' WHERE id = $1")
            .bind(fixtures::TENANT_RESTAURANT)
            .execute(&pool)
            .await
            .expect("Reset should succeed");

        // Invalid status
        let result = sqlx::query("UPDATE tenants SET status = $1 WHERE id = $2")
            .bind("invalid_status")
            .bind(fixtures::TENANT_RESTAURANT)
            .execute(&pool)
            .await;

        assert!(result.is_err(), "Invalid status should fail");
    }

    #[tokio::test]
    async fn test_billing_type_constraint() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Valid billing types
        for billing_type in ["per_unit", "per_order"] {
            let result = sqlx::query("UPDATE tenants SET billing_type = $1 WHERE id = $2")
                .bind(billing_type)
                .bind(fixtures::TENANT_RESTAURANT)
                .execute(&pool)
                .await;

            assert!(
                result.is_ok(),
                "Billing type '{}' should be valid",
                billing_type
            );
        }

        // Invalid billing type
        let result = sqlx::query("UPDATE tenants SET billing_type = $1 WHERE id = $2")
            .bind("invalid_billing")
            .bind(fixtures::TENANT_RESTAURANT)
            .execute(&pool)
            .await;

        assert!(result.is_err(), "Invalid billing type should fail");
    }

    #[tokio::test]
    async fn test_payment_mode_constraint() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Valid payment modes
        for payment_mode in ["manual", "integrated"] {
            let result = sqlx::query("UPDATE tenants SET payment_mode = $1 WHERE id = $2")
                .bind(payment_mode)
                .bind(fixtures::TENANT_RESTAURANT)
                .execute(&pool)
                .await;

            assert!(
                result.is_ok(),
                "Payment mode '{}' should be valid",
                payment_mode
            );
        }

        // Invalid payment mode
        let result = sqlx::query("UPDATE tenants SET payment_mode = $1 WHERE id = $2")
            .bind("invalid_mode")
            .bind(fixtures::TENANT_RESTAURANT)
            .execute(&pool)
            .await;

        assert!(result.is_err(), "Invalid payment mode should fail");
    }
}
