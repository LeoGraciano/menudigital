mod common;

use common::{fixtures, load_fixtures, setup_test_db};

#[tokio::test]
async fn test_database_connection() {
    let pool = setup_test_db().await;

    let result = sqlx::query("SELECT 1 as value").fetch_one(&pool).await;

    assert!(result.is_ok(), "Database connection should work");
}

#[tokio::test]
async fn test_fixtures_load() {
    let pool = setup_test_db().await;
    load_fixtures(&pool).await;

    // Verify tenants were loaded
    let tenant_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tenants")
        .fetch_one(&pool)
        .await
        .expect("Failed to count tenants");

    assert!(
        tenant_count.0 >= 3,
        "Should have at least 3 tenants from fixtures"
    );
}

#[tokio::test]
async fn test_fixture_users_exist() {
    let pool = setup_test_db().await;
    load_fixtures(&pool).await;

    // Verify super admin exists
    let user: Option<(String,)> = sqlx::query_as("SELECT email FROM users WHERE id = $1")
        .bind(fixtures::USER_SUPER_ADMIN)
        .fetch_optional(&pool)
        .await
        .expect("Failed to query user");

    assert!(user.is_some(), "Super admin should exist");
    assert_eq!(user.unwrap().0, "admin@menudigital.com");
}

#[tokio::test]
async fn test_fixture_tenant_restaurant() {
    let pool = setup_test_db().await;
    load_fixtures(&pool).await;

    let tenant: Option<(String, String)> =
        sqlx::query_as("SELECT slug, business_type FROM tenants WHERE id = $1")
            .bind(fixtures::TENANT_RESTAURANT)
            .fetch_optional(&pool)
            .await
            .expect("Failed to query tenant");

    assert!(tenant.is_some(), "Restaurant tenant should exist");
    let (slug, business_type) = tenant.unwrap();
    assert_eq!(slug, "restaurante-bom-sabor");
    assert_eq!(business_type, "restaurant");
}

#[tokio::test]
async fn test_fixture_tenant_pub() {
    let pool = setup_test_db().await;
    load_fixtures(&pool).await;

    let tenant: Option<(String, String)> =
        sqlx::query_as("SELECT slug, business_type FROM tenants WHERE id = $1")
            .bind(fixtures::TENANT_PUB)
            .fetch_optional(&pool)
            .await
            .expect("Failed to query tenant");

    assert!(tenant.is_some(), "Pub tenant should exist");
    let (slug, business_type) = tenant.unwrap();
    assert_eq!(slug, "pub-irlandes");
    assert_eq!(business_type, "pub");
}
