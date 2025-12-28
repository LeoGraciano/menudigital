//! Unit CRUD Integration Tests
//!
//! These tests verify the complete unit (branch/location) management functionality:
//! - Create unit for a tenant
//! - List units with pagination
//! - Get unit by ID
//! - Update unit data
//! - Update unit status (activate/deactivate)
//! - Count active units (for billing)
//!
//! Note: Units cannot be deleted, only deactivated.

mod common;

use common::{cleanup_test_db, fixtures, load_fixtures, setup_test_db};
use uuid::Uuid;

// ============================================================================
// Repository Tests
// ============================================================================

mod repository_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_unit() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let result = sqlx::query(
            r#"
            INSERT INTO units (tenant_id, name, city, state)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind("New Branch")
        .bind("Rio de Janeiro")
        .bind("RJ")
        .fetch_one(&pool)
        .await;

        assert!(result.is_ok(), "Should create unit successfully");
    }

    #[tokio::test]
    async fn test_create_unit_with_full_address() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let result = sqlx::query(
            r#"
            INSERT INTO units (tenant_id, name, full_address, city, state, zip_code, phone)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind("Downtown Branch")
        .bind("Av. Paulista, 1000 - Bela Vista")
        .bind("Sao Paulo")
        .bind("SP")
        .bind("01310-100")
        .bind("(11) 99999-0000")
        .fetch_one(&pool)
        .await;

        assert!(result.is_ok(), "Should create unit with full address");
    }

    #[tokio::test]
    async fn test_find_unit_by_id() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Use UNIT_PUB which is not modified by other tests
        let unit: Option<(String, Uuid)> =
            sqlx::query_as("SELECT name, tenant_id FROM units WHERE id = $1")
                .bind(fixtures::UNIT_PUB)
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(unit.is_some(), "Unit should exist");
        let (name, tenant_id) = unit.unwrap();
        assert_eq!(name, "Vila Madalena");
        assert_eq!(tenant_id, fixtures::TENANT_PUB);
    }

    #[tokio::test]
    async fn test_find_unit_scoped_by_tenant() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Try to find restaurant unit with pub tenant_id - should fail
        let unit: Option<(Uuid,)> =
            sqlx::query_as("SELECT id FROM units WHERE id = $1 AND tenant_id = $2")
                .bind(fixtures::UNIT_RESTAURANT_CENTRO)
                .bind(fixtures::TENANT_PUB) // Wrong tenant
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(unit.is_none(), "Unit should not be found with wrong tenant");

        // Find with correct tenant - should succeed
        let unit: Option<(Uuid,)> =
            sqlx::query_as("SELECT id FROM units WHERE id = $1 AND tenant_id = $2")
                .bind(fixtures::UNIT_RESTAURANT_CENTRO)
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(unit.is_some(), "Unit should be found with correct tenant");
    }

    #[tokio::test]
    async fn test_list_units_by_tenant() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let units: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, name FROM units WHERE tenant_id = $1 ORDER BY name")
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        assert!(units.len() >= 2, "Restaurant should have at least 2 units");
    }

    #[tokio::test]
    async fn test_list_units_pagination() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Get first unit
        let page1: Vec<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM units WHERE tenant_id = $1 ORDER BY name LIMIT $2 OFFSET $3",
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(1i64)
        .bind(0i64)
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        assert_eq!(page1.len(), 1, "First page should have 1 unit");

        // Get second unit
        let page2: Vec<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM units WHERE tenant_id = $1 ORDER BY name LIMIT $2 OFFSET $3",
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(1i64)
        .bind(1i64)
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        assert_eq!(page2.len(), 1, "Second page should have 1 unit");

        // Units should be different
        assert_ne!(page1[0].0, page2[0].0, "Units should be different");
    }

    #[tokio::test]
    async fn test_count_units_by_tenant() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM units WHERE tenant_id = $1")
            .bind(fixtures::TENANT_RESTAURANT)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert!(count >= 2, "Restaurant should have at least 2 units");
    }

    #[tokio::test]
    async fn test_count_active_units() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM units WHERE tenant_id = $1 AND is_active = true")
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(count >= 1, "Should have at least 1 active unit");
    }

    #[tokio::test]
    async fn test_update_unit() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Update unit
        sqlx::query(
            r#"
            UPDATE units
            SET name = $2, phone = $3, updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind("Centro - Matriz")
        .bind("(11) 88888-8888")
        .execute(&pool)
        .await
        .expect("Update should succeed");

        // Verify update
        let unit: (String, Option<String>) =
            sqlx::query_as("SELECT name, phone FROM units WHERE id = $1")
                .bind(fixtures::UNIT_RESTAURANT_CENTRO)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(unit.0, "Centro - Matriz");
        assert_eq!(unit.1, Some("(11) 88888-8888".to_string()));
    }

    #[tokio::test]
    async fn test_update_unit_status() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Deactivate unit
        sqlx::query("UPDATE units SET is_active = $2 WHERE id = $1")
            .bind(fixtures::UNIT_RESTAURANT_CENTRO)
            .bind(false)
            .execute(&pool)
            .await
            .expect("Update should succeed");

        // Verify status
        let (is_active,): (bool,) = sqlx::query_as("SELECT is_active FROM units WHERE id = $1")
            .bind(fixtures::UNIT_RESTAURANT_CENTRO)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert!(!is_active, "Unit should be inactive");

        // Reactivate unit
        sqlx::query("UPDATE units SET is_active = $2 WHERE id = $1")
            .bind(fixtures::UNIT_RESTAURANT_CENTRO)
            .bind(true)
            .execute(&pool)
            .await
            .expect("Update should succeed");

        let (is_active,): (bool,) = sqlx::query_as("SELECT is_active FROM units WHERE id = $1")
            .bind(fixtures::UNIT_RESTAURANT_CENTRO)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert!(is_active, "Unit should be active again");
    }

    #[tokio::test]
    async fn test_update_unit_operating_hours() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let hours = serde_json::json!({
            "monday": {"open": "09:00", "close": "22:00", "is_closed": false},
            "tuesday": {"open": "09:00", "close": "22:00", "is_closed": false},
            "wednesday": {"open": "09:00", "close": "22:00", "is_closed": false},
            "thursday": {"open": "09:00", "close": "22:00", "is_closed": false},
            "friday": {"open": "09:00", "close": "23:00", "is_closed": false},
            "saturday": {"open": "10:00", "close": "23:00", "is_closed": false},
            "sunday": {"open": "10:00", "close": "20:00", "is_closed": false}
        });

        sqlx::query("UPDATE units SET operating_hours = $2 WHERE id = $1")
            .bind(fixtures::UNIT_RESTAURANT_CENTRO)
            .bind(&hours)
            .execute(&pool)
            .await
            .expect("Update should succeed");

        let (operating_hours,): (Option<serde_json::Value>,) =
            sqlx::query_as("SELECT operating_hours FROM units WHERE id = $1")
                .bind(fixtures::UNIT_RESTAURANT_CENTRO)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(operating_hours.is_some());
        let hours = operating_hours.unwrap();
        assert_eq!(hours["monday"]["open"], "09:00");
        assert_eq!(hours["friday"]["close"], "23:00");
    }

    #[tokio::test]
    async fn test_update_unit_settings() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let settings = serde_json::json!({
            "allow_reservations": true,
            "max_reservations_per_day": 50,
            "default_prep_time_minutes": 20
        });

        sqlx::query("UPDATE units SET settings = $2 WHERE id = $1")
            .bind(fixtures::UNIT_RESTAURANT_CENTRO)
            .bind(&settings)
            .execute(&pool)
            .await
            .expect("Update should succeed");

        let (unit_settings,): (Option<serde_json::Value>,) =
            sqlx::query_as("SELECT settings FROM units WHERE id = $1")
                .bind(fixtures::UNIT_RESTAURANT_CENTRO)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(unit_settings.is_some());
        let settings = unit_settings.unwrap();
        assert_eq!(settings["allow_reservations"], true);
    }
}

// ============================================================================
// Service Tests (Business Logic)
// ============================================================================

mod service_tests {
    use super::*;

    #[tokio::test]
    async fn test_unit_name_uniqueness_per_tenant() {
        let pool = setup_test_db().await;

        // Test-specific UUID
        let test_unit_id = Uuid::from_u128(0xbbbb0001_0001_0001_0001_000000000002);
        let test_name = "Test Unique Name Unit";

        // Create a unit with known name using upsert
        sqlx::query(
            r#"
            INSERT INTO units (id, tenant_id, name)
            VALUES ($1, $2, $3)
            ON CONFLICT (id) DO UPDATE SET
                name = EXCLUDED.name,
                updated_at = NOW()
            "#,
        )
        .bind(test_unit_id)
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(test_name)
        .execute(&pool)
        .await
        .expect("Should create test unit");

        // Check if existing name is detected
        let (exists,): (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM units WHERE tenant_id = $1 AND name = $2)")
                .bind(fixtures::TENANT_RESTAURANT)
                .bind(test_name)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(exists, "Existing name should be detected");

        // Same name in different tenant should be allowed
        let (exists,): (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM units WHERE tenant_id = $1 AND name = $2)")
                .bind(fixtures::TENANT_PUB)
                .bind(test_name)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(!exists, "Same name should be allowed in different tenant");
    }

    #[tokio::test]
    async fn test_unit_name_uniqueness_check_with_exclusion() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // When updating, should exclude own ID
        let (exists,): (bool,) = sqlx::query_as(
            "SELECT EXISTS(SELECT 1 FROM units WHERE tenant_id = $1 AND name = $2 AND id != $3)",
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind("Centro")
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .fetch_one(&pool)
        .await
        .expect("Query should succeed");

        assert!(!exists, "Should not find conflict when excluding own ID");
    }

    #[tokio::test]
    async fn test_unit_default_values() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Create unit with minimal data
        let (id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO units (tenant_id, name)
            VALUES ($1, $2)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind("Minimal Unit")
        .fetch_one(&pool)
        .await
        .expect("Insert should succeed");

        // Verify defaults
        let (is_active,): (bool,) = sqlx::query_as("SELECT is_active FROM units WHERE id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert!(is_active, "Default is_active should be true");
    }

    #[tokio::test]
    async fn test_units_cascade_delete_with_tenant() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        // Create a tenant
        let (tenant_id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO tenants (slug, name, business_type, contact_email)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
        )
        .bind("cascade-test")
        .bind("Cascade Test")
        .bind("restaurant")
        .bind("cascade@test.com")
        .fetch_one(&pool)
        .await
        .expect("Insert should succeed");

        // Create units for this tenant
        sqlx::query("INSERT INTO units (tenant_id, name) VALUES ($1, $2), ($1, $3)")
            .bind(tenant_id)
            .bind("Unit A")
            .bind("Unit B")
            .execute(&pool)
            .await
            .expect("Insert should succeed");

        // Verify units exist
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM units WHERE tenant_id = $1")
            .bind(tenant_id)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(count, 2, "Should have 2 units");

        // Delete tenant (CASCADE should delete units)
        sqlx::query("DELETE FROM tenants WHERE id = $1")
            .bind(tenant_id)
            .execute(&pool)
            .await
            .expect("Delete should succeed");

        // Verify units are deleted
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM units WHERE tenant_id = $1")
            .bind(tenant_id)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(count, 0, "Units should be deleted with tenant");
    }
}

// ============================================================================
// Validation Tests
// ============================================================================

mod validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_unit_requires_tenant() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        // Try to create unit without tenant
        let result = sqlx::query(
            r#"
            INSERT INTO units (name)
            VALUES ($1)
            "#,
        )
        .bind("Orphan Unit")
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail without tenant_id");
    }

    #[tokio::test]
    async fn test_unit_requires_name() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Try to create unit without name
        let result = sqlx::query(
            r#"
            INSERT INTO units (tenant_id)
            VALUES ($1)
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail without name");
    }

    #[tokio::test]
    async fn test_unit_invalid_tenant_fails() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        // Try to create unit with non-existent tenant
        let result = sqlx::query(
            r#"
            INSERT INTO units (tenant_id, name)
            VALUES ($1, $2)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind("Ghost Unit")
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail with invalid tenant_id");
    }
}

// ============================================================================
// Billing Tests
// ============================================================================

mod billing_tests {
    use super::*;

    // Test-specific UUID for billing test
    const TEST_UNIT_BILLING: Uuid = Uuid::from_u128(0xbbbb0001_0001_0001_0001_000000000001);

    #[tokio::test]
    async fn test_count_active_units_for_billing() {
        let pool = setup_test_db().await;

        // Create a dedicated unit for this test using upsert
        sqlx::query(
            r#"
            INSERT INTO units (id, tenant_id, name, is_active)
            VALUES ($1, $2, $3, true)
            ON CONFLICT (id) DO UPDATE SET
                is_active = true,
                updated_at = NOW()
            "#,
        )
        .bind(TEST_UNIT_BILLING)
        .bind(fixtures::TENANT_RESTAURANT)
        .bind("Test Billing Unit")
        .execute(&pool)
        .await
        .expect("Should create test unit");

        // Verify the unit is active
        let (is_active,): (bool,) = sqlx::query_as("SELECT is_active FROM units WHERE id = $1")
            .bind(TEST_UNIT_BILLING)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert!(is_active, "Unit should be active after creation");

        // Deactivate the test unit
        sqlx::query("UPDATE units SET is_active = false WHERE id = $1")
            .bind(TEST_UNIT_BILLING)
            .execute(&pool)
            .await
            .expect("Update should succeed");

        // Verify the unit is now inactive
        let (is_active_after,): (bool,) =
            sqlx::query_as("SELECT is_active FROM units WHERE id = $1")
                .bind(TEST_UNIT_BILLING)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(
            !is_active_after,
            "Unit should be inactive after deactivation"
        );

        // Also verify it doesn't appear in active count for this specific unit
        let (active_count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM units WHERE id = $1 AND is_active = true")
                .bind(TEST_UNIT_BILLING)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(
            active_count, 0,
            "Deactivated unit should not be counted as active"
        );
    }
}
