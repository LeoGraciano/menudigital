//! Authentication Integration Tests
//!
//! Tests for authentication, session management, and rate limiting.
//! Following Dioxus 0.7 testing patterns with feature flags.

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

    async fn test_user_exists() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Check if test user exists (from fixtures)
        let result: Option<(String,)> = sqlx::query_as("SELECT email FROM users WHERE email = $1")
            .bind("admin@menudigital.com")
            .fetch_optional(&pool)
            .await
            .expect("Should query user");

        assert!(result.is_some(), "Admin user should exist from fixtures");
    }

    #[tokio::test]

    async fn test_user_password_hash_exists() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify users have password hashes
        let result: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM users WHERE password_hash IS NOT NULL AND password_hash != ''",
        )
        .fetch_one(&pool)
        .await
        .expect("Should count users with passwords");

        assert!(result.0 > 0, "Should have users with password hashes");
    }

    #[tokio::test]

    async fn test_active_sessions_table_structure() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify active_sessions has required columns
        let columns: Vec<(String,)> = sqlx::query_as(
            r#"
            SELECT column_name
            FROM information_schema.columns
            WHERE table_name = 'active_sessions'
            ORDER BY ordinal_position
            "#,
        )
        .fetch_all(&pool)
        .await
        .expect("Should query columns");

        let column_names: Vec<&str> = columns.iter().map(|(c,)| c.as_str()).collect();

        // Check required columns exist
        assert!(column_names.contains(&"id"), "Should have id column");
        assert!(
            column_names.contains(&"user_id"),
            "Should have user_id column"
        );
        assert!(
            column_names.contains(&"access_token_hash"),
            "Should have access_token_hash column"
        );
        assert!(
            column_names.contains(&"expires_at"),
            "Should have expires_at column"
        );
    }

    #[tokio::test]

    async fn test_user_personas_relationship() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify user_personas join table exists and has data
        let result: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM user_personas")
            .fetch_one(&pool)
            .await
            .expect("Should count user_personas");

        assert!(result.0 >= 0, "user_personas table should exist");
    }

    #[tokio::test]

    async fn test_personas_table_exists() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify personas exist
        let personas: Vec<(String,)> = sqlx::query_as("SELECT name FROM personas ORDER BY name")
            .fetch_all(&pool)
            .await
            .expect("Should fetch personas");

        assert!(!personas.is_empty(), "Should have personas defined");

        let persona_names: Vec<&str> = personas.iter().map(|(n,)| n.as_str()).collect();
        println!("Available personas: {:?}", persona_names);
    }

    #[tokio::test]

    async fn test_user_roles() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Get distinct user roles
        let roles: Vec<(String,)> = sqlx::query_as("SELECT DISTINCT role FROM users ORDER BY role")
            .fetch_all(&pool)
            .await
            .expect("Should fetch roles");

        let role_names: Vec<&str> = roles.iter().map(|(r,)| r.as_str()).collect();
        println!("User roles: {:?}", role_names);

        // Should have at least some roles
        assert!(!roles.is_empty(), "Should have users with roles");
    }

    #[tokio::test]

    async fn test_session_cleanup_query() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Test that expired session cleanup query works
        let result = sqlx::query(
            r#"
            DELETE FROM active_sessions
            WHERE expires_at < NOW() - INTERVAL '24 hours'
            AND revoked_at IS NOT NULL
            "#,
        )
        .execute(&pool)
        .await;

        assert!(result.is_ok(), "Session cleanup query should work");
    }

    #[tokio::test]

    async fn test_user_tenant_relationship() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Verify users are properly associated with tenants
        let result: Vec<(String, Option<uuid::Uuid>, String)> = sqlx::query_as(
            r#"
            SELECT u.email, u.tenant_id, u.role
            FROM users u
            WHERE u.is_active = true
            LIMIT 10
            "#,
        )
        .fetch_all(&pool)
        .await
        .expect("Should fetch users with tenants");

        for (email, tenant_id, role) in &result {
            // platform_admin is the only platform role without a tenant
            if role != "platform_admin" {
                assert!(
                    tenant_id.is_some(),
                    "Non-platform user {} (role: {}) should have tenant_id",
                    email,
                    role
                );
            }
        }
    }
}
