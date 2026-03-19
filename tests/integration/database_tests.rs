//! Database Integration Tests
//!
//! Tests that verify database connectivity and basic operations.
//! These tests require a running PostgreSQL instance.
//!
//! Following Dioxus 0.7 testing patterns with feature flags.
//!
//! Run with: cargo test --test integration_tests -- --ignored
//! Or set TEST_DATABASE_URL environment variable

#[cfg(feature = "server")]
mod server_tests {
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

    #[tokio::test]

    async fn test_database_connection() {
        let pool = create_test_pool().await;
        assert!(pool.is_ok(), "Should connect to database");

        let pool = pool.unwrap();

        // Simple query to verify connection
        let result: (i32,) = sqlx::query_as("SELECT 1")
            .fetch_one(&pool)
            .await
            .expect("Should execute simple query");

        assert_eq!(result.0, 1);
    }

    #[tokio::test]

    async fn test_tenants_table_exists() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify tenants table exists
        let result: Option<(i64,)> = sqlx::query_as("SELECT COUNT(*) FROM tenants")
            .fetch_optional(&pool)
            .await
            .expect("Should query tenants table");

        assert!(result.is_some(), "Tenants table should exist");
    }

    #[tokio::test]

    async fn test_units_table_exists() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify units table exists
        let result: Option<(i64,)> = sqlx::query_as("SELECT COUNT(*) FROM units")
            .fetch_optional(&pool)
            .await
            .expect("Should query units table");

        assert!(result.is_some(), "Units table should exist");
    }

    #[tokio::test]

    async fn test_users_table_exists() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify users table exists
        let result: Option<(i64,)> = sqlx::query_as("SELECT COUNT(*) FROM users")
            .fetch_optional(&pool)
            .await
            .expect("Should query users table");

        assert!(result.is_some(), "Users table should exist");
    }

    #[tokio::test]

    async fn test_categories_table_exists() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify categories table exists
        let result: Option<(i64,)> = sqlx::query_as("SELECT COUNT(*) FROM categories")
            .fetch_optional(&pool)
            .await
            .expect("Should query categories table");

        assert!(result.is_some(), "Categories table should exist");
    }

    #[tokio::test]

    async fn test_menu_items_table_exists() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify menu_items table exists
        let result: Option<(i64,)> = sqlx::query_as("SELECT COUNT(*) FROM menu_items")
            .fetch_optional(&pool)
            .await
            .expect("Should query menu_items table");

        assert!(result.is_some(), "Menu items table should exist");
    }

    #[tokio::test]

    async fn test_tables_table_exists() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify tables table exists
        let result: Option<(i64,)> = sqlx::query_as("SELECT COUNT(*) FROM tables")
            .fetch_optional(&pool)
            .await
            .expect("Should query tables table");

        assert!(result.is_some(), "Tables table should exist");
    }

    #[tokio::test]

    async fn test_orders_table_exists() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify orders table exists
        let result: Option<(i64,)> = sqlx::query_as("SELECT COUNT(*) FROM orders")
            .fetch_optional(&pool)
            .await
            .expect("Should query orders table");

        assert!(result.is_some(), "Orders table should exist");
    }

    #[tokio::test]

    async fn test_order_items_table_exists() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify order_items table exists
        let result: Option<(i64,)> = sqlx::query_as("SELECT COUNT(*) FROM order_items")
            .fetch_optional(&pool)
            .await
            .expect("Should query order_items table");

        assert!(result.is_some(), "Order items table should exist");
    }

    #[tokio::test]

    async fn test_tabs_table_exists() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify tabs table exists
        let result: Option<(i64,)> = sqlx::query_as("SELECT COUNT(*) FROM tabs")
            .fetch_optional(&pool)
            .await
            .expect("Should query tabs table");

        assert!(result.is_some(), "Tabs table should exist");
    }

    #[tokio::test]

    async fn test_table_sessions_table_exists() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify table_sessions table exists
        let result: Option<(i64,)> = sqlx::query_as("SELECT COUNT(*) FROM table_sessions")
            .fetch_optional(&pool)
            .await
            .expect("Should query table_sessions table");

        assert!(result.is_some(), "Table sessions table should exist");
    }

    #[tokio::test]

    async fn test_active_sessions_table_exists() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify active_sessions table exists
        let result: Option<(i64,)> = sqlx::query_as("SELECT COUNT(*) FROM active_sessions")
            .fetch_optional(&pool)
            .await
            .expect("Should query active_sessions table");

        assert!(result.is_some(), "Active sessions table should exist");
    }

    #[tokio::test]

    async fn test_foreign_key_constraints() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify foreign key constraints exist
        let constraints: Vec<(String, String, String)> = sqlx::query_as(
            r#"
            SELECT 
                tc.table_name,
                kcu.column_name,
                ccu.table_name AS foreign_table_name
            FROM information_schema.table_constraints AS tc
            JOIN information_schema.key_column_usage AS kcu
                ON tc.constraint_name = kcu.constraint_name
            JOIN information_schema.constraint_column_usage AS ccu
                ON ccu.constraint_name = tc.constraint_name
            WHERE tc.constraint_type = 'FOREIGN KEY'
            LIMIT 10
            "#,
        )
        .fetch_all(&pool)
        .await
        .expect("Should query foreign keys");

        // Should have foreign key constraints
        assert!(
            !constraints.is_empty(),
            "Should have foreign key constraints"
        );
    }
}
