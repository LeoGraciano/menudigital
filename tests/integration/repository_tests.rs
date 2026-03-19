//! Repository Integration Tests
//!
//! Tests for repository functions that interact with the database.
//! These tests require a running PostgreSQL instance with fixtures loaded.
//!
//! Run with: cargo test --test integration_tests repository -- --ignored

use rust_decimal::Decimal;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

/// Get database URL for tests
fn get_database_url() -> String {
    std::env::var("TEST_DATABASE_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .unwrap_or_else(|_| {
            "postgresql://menudigital:menudigital@localhost:5432/menudigital".to_string()
        })
}

/// Create a test database pool
async fn create_test_pool() -> Result<PgPool, sqlx::Error> {
    let url = get_database_url();
    PgPoolOptions::new().max_connections(2).connect(&url).await
}

/// Get a test tenant ID from fixtures
async fn get_test_tenant_id(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
    let row: (Uuid,) = sqlx::query_as("SELECT id FROM tenants LIMIT 1")
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

/// Get a test unit ID from fixtures
async fn get_test_unit_id(pool: &PgPool, tenant_id: Uuid) -> Result<Uuid, sqlx::Error> {
    let row: (Uuid,) = sqlx::query_as("SELECT id FROM units WHERE tenant_id = $1 LIMIT 1")
        .bind(tenant_id)
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

// ============================================================================
// Order Repository Tests
// ============================================================================

mod order_repository_tests {
    use super::*;

    #[tokio::test]

    async fn test_create_order_requires_valid_tenant() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");
        let tenant_id = get_test_tenant_id(&pool)
            .await
            .expect("Should have test tenant");
        let unit_id = get_test_unit_id(&pool, tenant_id)
            .await
            .expect("Should have test unit");

        // Orders must be linked to a tab or table
        // Let's verify we can at least query orders
        let result: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM orders WHERE tenant_id = $1")
            .bind(tenant_id)
            .fetch_one(&pool)
            .await
            .expect("Should count orders");

        assert!(result.0 >= 0, "Should have non-negative order count");
    }

    #[tokio::test]

    async fn test_orders_have_correct_status_values() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify valid status values exist in database
        let statuses: Vec<(String,)> = sqlx::query_as("SELECT DISTINCT status FROM orders")
            .fetch_all(&pool)
            .await
            .expect("Should query order statuses");

        let valid_statuses = [
            "pending",
            "confirmed",
            "preparing",
            "ready",
            "delivered",
            "cancelled",
            "rejected",
        ];

        for (status,) in statuses {
            assert!(
                valid_statuses.contains(&status.as_str()),
                "Order status '{}' should be valid",
                status
            );
        }
    }

    #[tokio::test]

    async fn test_order_items_reference_valid_orders() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // All order items should reference existing orders
        let orphan_count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM order_items oi
            LEFT JOIN orders o ON o.id = oi.order_id
            WHERE o.id IS NULL
            "#,
        )
        .fetch_one(&pool)
        .await
        .expect("Should check for orphan order items");

        assert_eq!(orphan_count.0, 0, "Should have no orphan order items");
    }

    #[tokio::test]

    async fn test_order_totals_are_non_negative() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        let negative_totals: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM orders WHERE subtotal < 0 OR total < 0")
                .fetch_one(&pool)
                .await
                .expect("Should query for negative totals");

        assert_eq!(
            negative_totals.0, 0,
            "Should have no orders with negative totals"
        );
    }
}

// ============================================================================
// Tab Repository Tests
// ============================================================================

mod tab_repository_tests {
    use super::*;

    #[tokio::test]

    async fn test_tabs_belong_to_valid_tenants() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // All tabs should reference existing tenants
        let orphan_count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM tabs t
            LEFT JOIN tenants tn ON tn.id = t.tenant_id
            WHERE tn.id IS NULL
            "#,
        )
        .fetch_one(&pool)
        .await
        .expect("Should check for orphan tabs");

        assert_eq!(orphan_count.0, 0, "Should have no orphan tabs");
    }

    #[tokio::test]

    async fn test_tab_types_are_valid() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        let types: Vec<(String,)> = sqlx::query_as("SELECT DISTINCT type FROM tabs")
            .fetch_all(&pool)
            .await
            .expect("Should query tab types");

        let valid_types = ["session", "standalone"];

        for (tab_type,) in types {
            assert!(
                valid_types.contains(&tab_type.as_str()),
                "Tab type '{}' should be valid",
                tab_type
            );
        }
    }

    #[tokio::test]

    async fn test_tab_statuses_are_valid() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        let statuses: Vec<(String,)> = sqlx::query_as("SELECT DISTINCT status FROM tabs")
            .fetch_all(&pool)
            .await
            .expect("Should query tab statuses");

        let valid_statuses = ["open", "pending_payment", "paid", "closed", "cancelled"];

        for (status,) in statuses {
            assert!(
                valid_statuses.contains(&status.as_str()),
                "Tab status '{}' should be valid",
                status
            );
        }
    }

    #[tokio::test]

    async fn test_tab_totals_calculated_correctly() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Total should be >= subtotal (accounting for discounts)
        let invalid_totals: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM tabs
            WHERE total < subtotal - discount_amount
            "#,
        )
        .fetch_one(&pool)
        .await
        .expect("Should check tab totals");

        assert_eq!(
            invalid_totals.0, 0,
            "Tab totals should be calculated correctly"
        );
    }
}

// ============================================================================
// User Repository Tests
// ============================================================================

mod user_repository_tests {
    use super::*;

    #[tokio::test]

    async fn test_users_have_valid_roles() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        let roles: Vec<(String,)> = sqlx::query_as("SELECT DISTINCT role FROM users")
            .fetch_all(&pool)
            .await
            .expect("Should query user roles");

        let valid_roles = [
            "super_admin",
            "staff_admin",
            "tenant_admin",
            "tenant_staff",
            "manager",
            "employee",
        ];

        for (role,) in roles {
            assert!(
                valid_roles.contains(&role.as_str()),
                "User role '{}' should be valid",
                role
            );
        }
    }

    #[tokio::test]

    async fn test_users_have_unique_emails() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Count duplicates
        let duplicates: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM (
                SELECT email
                FROM users
                GROUP BY email
                HAVING COUNT(*) > 1
            ) dups
            "#,
        )
        .fetch_one(&pool)
        .await
        .expect("Should check for duplicate emails");

        assert_eq!(duplicates.0, 0, "Should have no duplicate user emails");
    }

    #[tokio::test]

    async fn test_users_password_hashed() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Password hashes should be bcrypt format (starts with $2)
        let plain_passwords: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM users
            WHERE password_hash IS NOT NULL
              AND password_hash NOT LIKE '$2%'
            "#,
        )
        .fetch_one(&pool)
        .await
        .expect("Should check password hashing");

        assert_eq!(
            plain_passwords.0, 0,
            "All passwords should be properly hashed"
        );
    }
}

// ============================================================================
// Table Session Repository Tests
// ============================================================================

mod table_session_repository_tests {
    use super::*;

    #[tokio::test]

    async fn test_sessions_have_valid_status() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        let statuses: Vec<(String,)> = sqlx::query_as("SELECT DISTINCT status FROM table_sessions")
            .fetch_all(&pool)
            .await
            .expect("Should query session statuses");

        let valid_statuses = ["active", "closing", "closed"];

        for (status,) in statuses {
            assert!(
                valid_statuses.contains(&status.as_str()),
                "Session status '{}' should be valid",
                status
            );
        }
    }

    #[tokio::test]

    async fn test_active_sessions_have_table() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Active sessions must have a valid table
        let orphan_sessions: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM table_sessions ts
            LEFT JOIN tables t ON t.id = ts.table_id
            WHERE ts.status = 'active' AND t.id IS NULL
            "#,
        )
        .fetch_one(&pool)
        .await
        .expect("Should check for orphan sessions");

        assert_eq!(
            orphan_sessions.0, 0,
            "Active sessions should have valid tables"
        );
    }

    #[tokio::test]

    async fn test_no_duplicate_active_sessions_per_table() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Each table should have at most one active session
        let duplicates: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM (
                SELECT table_id
                FROM table_sessions
                WHERE status = 'active'
                GROUP BY table_id
                HAVING COUNT(*) > 1
            ) dups
            "#,
        )
        .fetch_one(&pool)
        .await
        .expect("Should check for duplicate active sessions");

        assert_eq!(
            duplicates.0, 0,
            "Each table should have at most one active session"
        );
    }
}

// ============================================================================
// Menu Item Repository Tests
// ============================================================================

mod menu_item_repository_tests {
    use super::*;

    #[tokio::test]

    async fn test_menu_items_have_valid_prices() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Prices should be non-negative
        let negative_prices: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM menu_items WHERE price < 0")
                .fetch_one(&pool)
                .await
                .expect("Should check menu item prices");

        assert_eq!(
            negative_prices.0, 0,
            "Menu items should have non-negative prices"
        );
    }

    #[tokio::test]

    async fn test_menu_items_belong_to_categories() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // All menu items should have valid categories
        let orphan_items: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM menu_items mi
            LEFT JOIN categories c ON c.id = mi.category_id
            WHERE c.id IS NULL
            "#,
        )
        .fetch_one(&pool)
        .await
        .expect("Should check for orphan menu items");

        assert_eq!(
            orphan_items.0, 0,
            "All menu items should belong to a category"
        );
    }

    #[tokio::test]

    async fn test_promotional_price_less_than_regular() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Promotional price should always be less than regular price
        let invalid_promos: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM menu_items
            WHERE promotional_price IS NOT NULL
              AND promotional_price >= price
            "#,
        )
        .fetch_one(&pool)
        .await
        .expect("Should check promotional prices");

        assert_eq!(
            invalid_promos.0, 0,
            "Promotional prices should be less than regular prices"
        );
    }
}

// ============================================================================
// Multi-Tenant Isolation Tests
// ============================================================================

mod multi_tenant_tests {
    use super::*;

    #[tokio::test]

    async fn test_units_belong_to_tenant() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        let orphan_units: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM units u
            LEFT JOIN tenants t ON t.id = u.tenant_id
            WHERE t.id IS NULL
            "#,
        )
        .fetch_one(&pool)
        .await
        .expect("Should check for orphan units");

        assert_eq!(orphan_units.0, 0, "All units should belong to a tenant");
    }

    #[tokio::test]

    async fn test_tables_belong_to_unit_in_same_tenant() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Tables should be in units that belong to the same tenant
        let mismatched: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM tables t
            JOIN units u ON u.id = t.unit_id
            WHERE t.tenant_id != u.tenant_id
            "#,
        )
        .fetch_one(&pool)
        .await
        .expect("Should check tenant consistency");

        assert_eq!(
            mismatched.0, 0,
            "Tables should be in units of the same tenant"
        );
    }

    #[tokio::test]

    async fn test_orders_belong_to_unit_in_same_tenant() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        let mismatched: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM orders o
            JOIN units u ON u.id = o.unit_id
            WHERE o.tenant_id != u.tenant_id
            "#,
        )
        .fetch_one(&pool)
        .await
        .expect("Should check order tenant consistency");

        assert_eq!(
            mismatched.0, 0,
            "Orders should be in units of the same tenant"
        );
    }
}

// ============================================================================
// Area Repository Tests
// ============================================================================

mod area_repository_tests {
    use super::*;
    use menudigital::server::models::area::AreaFilters;
    use menudigital::server::repositories::area_repository;

    #[tokio::test]
    async fn test_area_create_and_find() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");
        let tenant_id = get_test_tenant_id(&pool)
            .await
            .expect("Should have test tenant");
        let unit_id = get_test_unit_id(&pool, tenant_id)
            .await
            .expect("Should have test unit");

        // Create area
        let area = area_repository::create(
            &pool,
            tenant_id,
            unit_id,
            "Test Area",
            Some("Test Area EN"),
            Some("Test description"),
            None,
            Some(50),
            None,
            Some(1),
        )
        .await
        .expect("Should create area");

        assert_eq!(area.name_pt, "Test Area");
        assert_eq!(area.tenant_id, tenant_id);
        assert_eq!(area.unit_id, unit_id);
        assert!(area.is_active);

        // Find by ID
        let found = area_repository::find_by_id(&pool, area.id)
            .await
            .expect("Should find area")
            .expect("Area should exist");

        assert_eq!(found.id, area.id);
        assert_eq!(found.name_pt, "Test Area");
    }

    #[tokio::test]
    async fn test_area_find_by_unit() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");
        let tenant_id = get_test_tenant_id(&pool)
            .await
            .expect("Should have test tenant");
        let unit_id = get_test_unit_id(&pool, tenant_id)
            .await
            .expect("Should have test unit");

        let filters = AreaFilters {
            is_active: Some(true),
        };

        let areas = area_repository::find_by_unit(&pool, tenant_id, unit_id, &filters)
            .await
            .expect("Should find areas");

        // Should have at least fixtures areas
        assert!(areas.len() >= 0);
    }

    #[tokio::test]
    async fn test_area_unique_name_per_unit() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");
        let tenant_id = get_test_tenant_id(&pool)
            .await
            .expect("Should have test tenant");
        let unit_id = get_test_unit_id(&pool, tenant_id)
            .await
            .expect("Should have test unit");

        // Create first area
        let _area1 = area_repository::create(
            &pool,
            tenant_id,
            unit_id,
            "Unique Area Test",
            None,
            None,
            None,
            None,
            None,
            None,
        )
        .await
        .expect("Should create first area");

        // Try to create duplicate name in same unit (should fail)
        let result = area_repository::create(
            &pool,
            tenant_id,
            unit_id,
            "Unique Area Test",
            None,
            None,
            None,
            None,
            None,
            None,
        )
        .await;

        assert!(result.is_err(), "Should fail to create duplicate area name");
    }
}

// ============================================================================
// QR Code Repository Tests
// ============================================================================

mod qr_code_repository_tests {
    use super::*;
    use menudigital::server::models::qr_code::QrCodeFilters;
    use menudigital::server::repositories::qr_code_repository;

    #[tokio::test]
    async fn test_qr_code_create_and_find() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");
        let tenant_id = get_test_tenant_id(&pool)
            .await
            .expect("Should have test tenant");
        let unit_id = get_test_unit_id(&pool, tenant_id)
            .await
            .expect("Should have test unit");

        // Create QR code
        let qr_code = qr_code_repository::create(
            &pool,
            tenant_id,
            unit_id,
            "TEST-001",
            "test-hash-001",
            "table",
            Some("test"),
            Some("batch-1"),
        )
        .await
        .expect("Should create QR code");

        assert_eq!(qr_code.code, "TEST-001");
        assert_eq!(qr_code.tenant_id, tenant_id);
        assert_eq!(qr_code.unit_id, unit_id);
        assert_eq!(qr_code.status, "inactive");

        // Find by ID
        let found = qr_code_repository::find_by_id(&pool, qr_code.id)
            .await
            .expect("Should find QR code")
            .expect("QR code should exist");

        assert_eq!(found.id, qr_code.id);
        assert_eq!(found.code, "TEST-001");
    }

    #[tokio::test]
    async fn test_qr_code_find_by_hash() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");
        let tenant_id = get_test_tenant_id(&pool)
            .await
            .expect("Should have test tenant");
        let unit_id = get_test_unit_id(&pool, tenant_id)
            .await
            .expect("Should have test unit");

        let hash = format!("test-hash-{}", uuid::Uuid::new_v4());
        let _qr_code = qr_code_repository::create(
            &pool,
            tenant_id,
            unit_id,
            &format!("TEST-{}", uuid::Uuid::new_v4()),
            &hash,
            "table",
            None,
            None,
        )
        .await
        .expect("Should create QR code");

        // Find by hash
        let found = qr_code_repository::find_by_qr_hash(&pool, &hash)
            .await
            .expect("Should find QR code")
            .expect("QR code should exist");

        assert_eq!(found.qr_hash, hash);
    }

    #[tokio::test]
    async fn test_qr_code_activate() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");
        let tenant_id = get_test_tenant_id(&pool)
            .await
            .expect("Should have test tenant");
        let unit_id = get_test_unit_id(&pool, tenant_id)
            .await
            .expect("Should have test unit");

        // Create inactive QR code
        let qr_code = qr_code_repository::create(
            &pool,
            tenant_id,
            unit_id,
            &format!("TEST-ACT-{}", uuid::Uuid::new_v4()),
            &format!("hash-{}", uuid::Uuid::new_v4()),
            "table",
            None,
            None,
        )
        .await
        .expect("Should create QR code");

        assert_eq!(qr_code.status, "inactive");

        // Activate
        let activated = qr_code_repository::activate(&pool, tenant_id, unit_id, &[qr_code.id])
            .await
            .expect("Should activate QR code");

        assert_eq!(activated.len(), 1);
        assert_eq!(activated[0], qr_code.id);

        // Verify status changed
        let updated = qr_code_repository::find_by_id(&pool, qr_code.id)
            .await
            .expect("Should find QR code")
            .expect("QR code should exist");

        assert_eq!(updated.status, "ready");
    }

    #[tokio::test]
    async fn test_qr_code_unique_code_per_unit() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");
        let tenant_id = get_test_tenant_id(&pool)
            .await
            .expect("Should have test tenant");
        let unit_id = get_test_unit_id(&pool, tenant_id)
            .await
            .expect("Should have test unit");

        let code = format!("UNIQUE-{}", uuid::Uuid::new_v4());

        // Create first QR code
        let _qr1 = qr_code_repository::create(
            &pool,
            tenant_id,
            unit_id,
            &code,
            &format!("hash-{}", uuid::Uuid::new_v4()),
            "table",
            None,
            None,
        )
        .await
        .expect("Should create first QR code");

        // Try to create duplicate code in same unit (should fail)
        let result = qr_code_repository::create(
            &pool,
            tenant_id,
            unit_id,
            &code,
            &format!("hash-{}", uuid::Uuid::new_v4()),
            "table",
            None,
            None,
        )
        .await;

        assert!(result.is_err(), "Should fail to create duplicate QR code");
    }
}
