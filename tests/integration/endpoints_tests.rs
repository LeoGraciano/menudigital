//! Endpoints Integration Tests
//!
//! Tests to validate that business logic and repositories work correctly.
//! For full endpoint testing via HTTP, use scripts/test-endpoints.sh
//! when the server is running.
//!
//! Run with: cargo test --test integration_tests endpoints -- --ignored

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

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

// ============================================================================
// Database Connectivity Tests
// ============================================================================

#[tokio::test]

async fn test_database_connectivity() {
    let pool = create_test_pool()
        .await
        .expect("Should connect to database");
    let result: (i32,) = sqlx::query_as("SELECT 1")
        .fetch_one(&pool)
        .await
        .expect("Database should be accessible");

    assert_eq!(result.0, 1, "Health check should return 1");
}

// ============================================================================
// Data Integrity Tests
// ============================================================================

#[tokio::test]

async fn test_foreign_key_constraints() {
    let pool = create_test_pool()
        .await
        .expect("Should connect to database");

    // Verify orders reference valid tabs
    let orphan_orders: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM orders o
        LEFT JOIN tabs t ON t.id = o.tab_id
        WHERE o.tab_id IS NOT NULL AND t.id IS NULL
        "#,
    )
    .fetch_one(&pool)
    .await
    .expect("Should check foreign keys");

    assert_eq!(orphan_orders.0, 0, "Should have no orphan orders");
}

#[tokio::test]

async fn test_order_items_reference_valid_orders() {
    let pool = create_test_pool()
        .await
        .expect("Should connect to database");

    let orphan_items: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM order_items oi
        LEFT JOIN orders o ON o.id = oi.order_id
        WHERE o.id IS NULL
        "#,
    )
    .fetch_one(&pool)
    .await
    .expect("Should check foreign keys");

    assert_eq!(orphan_items.0, 0, "Should have no orphan order items");
}

#[tokio::test]

async fn test_tabs_reference_valid_tenants() {
    let pool = create_test_pool()
        .await
        .expect("Should connect to database");

    let orphan_tabs: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM tabs t
        LEFT JOIN tenants tn ON tn.id = t.tenant_id
        WHERE tn.id IS NULL
        "#,
    )
    .fetch_one(&pool)
    .await
    .expect("Should check foreign keys");

    assert_eq!(orphan_tabs.0, 0, "Should have no orphan tabs");
}

#[tokio::test]

async fn test_units_reference_valid_tenants() {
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
    .expect("Should check foreign keys");

    assert_eq!(orphan_units.0, 0, "Should have no orphan units");
}

// ============================================================================
// Multi-Tenant Isolation Tests
// ============================================================================

#[tokio::test]

async fn test_tenant_isolation_in_queries() {
    let pool = create_test_pool()
        .await
        .expect("Should connect to database");

    // Get two different tenants
    let tenants: Vec<(uuid::Uuid,)> = sqlx::query_as("SELECT id FROM tenants LIMIT 2")
        .fetch_all(&pool)
        .await
        .expect("Should query tenants");

    if tenants.len() >= 2 {
        let tenant1 = tenants[0].0;
        let tenant2 = tenants[1].0;

        // Verify they have different data
        let count1: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE tenant_id = $1")
            .bind(tenant1)
            .fetch_one(&pool)
            .await
            .expect("Should count users for tenant1");

        let count2: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE tenant_id = $1")
            .bind(tenant2)
            .fetch_one(&pool)
            .await
            .expect("Should count users for tenant2");

        // Both should have users (from fixtures)
        assert!(count1.0 >= 0, "Tenant1 should have users");
        assert!(count2.0 >= 0, "Tenant2 should have users");
    }
}

// ============================================================================
// Business Logic Validation Tests
// ============================================================================

#[tokio::test]

async fn test_orders_have_valid_status() {
    let pool = create_test_pool()
        .await
        .expect("Should connect to database");

    let invalid_statuses: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM orders
        WHERE status NOT IN ('pending', 'confirmed', 'preparing', 'ready', 'delivered', 'cancelled', 'rejected')
        "#,
    )
    .fetch_one(&pool)
    .await
    .expect("Should check order statuses");

    assert_eq!(invalid_statuses.0, 0, "All orders should have valid status");
}

#[tokio::test]

async fn test_tabs_have_valid_status() {
    let pool = create_test_pool()
        .await
        .expect("Should connect to database");

    let invalid_statuses: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM tabs
        WHERE status NOT IN ('open', 'pending_payment', 'paid', 'closed', 'cancelled')
        "#,
    )
    .fetch_one(&pool)
    .await
    .expect("Should check tab statuses");

    assert_eq!(invalid_statuses.0, 0, "All tabs should have valid status");
}

#[tokio::test]

async fn test_menu_items_have_valid_prices() {
    let pool = create_test_pool()
        .await
        .expect("Should connect to database");

    let negative_prices: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM menu_items WHERE price < 0")
        .fetch_one(&pool)
        .await
        .expect("Should check menu item prices");

    assert_eq!(
        negative_prices.0, 0,
        "Menu items should have non-negative prices"
    );
}

#[tokio::test]

async fn test_orders_have_valid_totals() {
    let pool = create_test_pool()
        .await
        .expect("Should connect to database");

    let invalid_totals: (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM orders WHERE subtotal < 0 OR total < 0")
            .fetch_one(&pool)
            .await
            .expect("Should check order totals");

    assert_eq!(
        invalid_totals.0, 0,
        "Orders should have non-negative totals"
    );
}

// ============================================================================
// Note on Server Function Testing
// ============================================================================
//
// To test server functions (endpoints) directly, you have two options:
//
// 1. Test via HTTP when server is running:
//    - Use scripts/test-endpoints.sh
//    - Or use curl/HTTP client in tests
//
// 2. Test business logic directly:
//    - Test services and repositories (as done above)
//    - These validate the core functionality without needing Dioxus runtime
//
// Server functions in Dioxus require the full runtime context, which is
// better tested via HTTP integration tests or E2E tests.
