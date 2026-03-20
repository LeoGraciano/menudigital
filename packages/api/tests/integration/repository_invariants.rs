//! Repository Invariant Tests
//!
//! Pure SQL tests verifying core data integrity invariants in the database.
//! Ported from .old/tests/integration/repository_tests.rs.
//! These tests require a running PostgreSQL instance with fixtures loaded.

use crate::common::create_test_pool;

#[tokio::test]
async fn test_units_belong_to_tenant() {
    let pool = create_test_pool().await;

    // All units must belong to a valid tenant
    let orphan_count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM units u
        LEFT JOIN tenants t ON t.id = u.tenant_id
        WHERE t.id IS NULL
        "#,
    )
    .fetch_one(&pool)
    .await
    .expect("Should query orphaned units");

    assert_eq!(
        orphan_count.0, 0,
        "All units must belong to a valid tenant"
    );
}

#[tokio::test]
async fn test_tables_belong_to_unit_in_same_tenant() {
    let pool = create_test_pool().await;

    // All tables must belong to a unit within the same tenant
    let mismatch_count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM tables t
        INNER JOIN units u ON u.id = t.unit_id
        WHERE t.tenant_id != u.tenant_id
        "#,
    )
    .fetch_one(&pool)
    .await
    .expect("Should query tenant/unit mismatch in tables");

    assert_eq!(
        mismatch_count.0, 0,
        "All tables must have matching tenant_id with their unit"
    );
}

#[tokio::test]
async fn test_no_duplicate_active_sessions_per_table() {
    let pool = create_test_pool().await;

    // Each table can have at most one active or awaiting_payment session
    let duplicate_count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM (
            SELECT table_id, COUNT(*) as cnt
            FROM table_sessions
            WHERE status IN ('active', 'awaiting_payment')
            GROUP BY table_id
            HAVING COUNT(*) > 1
        ) duplicates
        "#,
    )
    .fetch_one(&pool)
    .await
    .expect("Should query duplicate active sessions");

    assert_eq!(
        duplicate_count.0, 0,
        "No table should have more than one active/awaiting_payment session"
    );
}

#[tokio::test]
async fn test_menu_items_have_valid_prices() {
    let pool = create_test_pool().await;

    // All menu items must have a price >= 0
    let invalid_price_count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM menu_items WHERE price < 0",
    )
    .fetch_one(&pool)
    .await
    .expect("Should query invalid prices");

    assert_eq!(
        invalid_price_count.0, 0,
        "All menu items must have a non-negative price"
    );

    // Promotional prices must be less than regular price when present
    let invalid_promo_count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM menu_items
        WHERE promotional_price IS NOT NULL
          AND promotional_price >= price
        "#,
    )
    .fetch_one(&pool)
    .await
    .expect("Should query invalid promotional prices");

    assert_eq!(
        invalid_promo_count.0, 0,
        "Promotional price must be less than regular price when present"
    );
}

#[tokio::test]
async fn test_users_have_valid_roles() {
    let pool = create_test_pool().await;

    let valid_roles = [
        "platform_admin",
        "tenant_admin",
        "tenant_staff",
        "manager",
        "employee",
    ];

    let roles: Vec<(String,)> = sqlx::query_as("SELECT DISTINCT role FROM users")
        .fetch_all(&pool)
        .await
        .expect("Should query user roles");

    for (role,) in roles {
        assert!(
            valid_roles.contains(&role.as_str()),
            "User role '{}' is not a valid role. Valid roles: {:?}",
            role,
            valid_roles
        );
    }
}
