//! Auth Database Integration Tests
//!
//! Verifica a estrutura do banco de dados relacionada a autenticação:
//! usuários, sessões ativas, personas e roles.
//!
//! Requer banco com fixtures carregadas.
//!
//! Run: cargo test -p api --test integration_tests integration::auth_db --features server

#[cfg(feature = "server")]
mod tests {
    use crate::common::create_test_pool;

    #[tokio::test]
    async fn test_fixture_users_exist() {
        let pool = create_test_pool().await;

        let result: Option<(String,)> =
            sqlx::query_as("SELECT email FROM users WHERE email = $1")
                .bind("admin@menudigital.com")
                .fetch_optional(&pool)
                .await
                .expect("Should query user");

        assert!(
            result.is_some(),
            "Admin user deve existir nas fixtures (run --with-fixtures)"
        );
    }

    #[tokio::test]
    async fn test_users_have_password_hashes() {
        let pool = create_test_pool().await;

        let (count,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM users WHERE password_hash IS NOT NULL AND password_hash != ''",
        )
        .fetch_one(&pool)
        .await
        .expect("Should count users");

        assert!(count > 0, "Deve haver usuários com password_hash definido");
    }

    #[tokio::test]
    async fn test_active_sessions_table_structure() {
        let pool = create_test_pool().await;

        let columns: Vec<(String,)> = sqlx::query_as(
            r#"
            SELECT column_name::text
            FROM information_schema.columns
            WHERE table_name = 'active_sessions'
            ORDER BY ordinal_position
            "#,
        )
        .fetch_all(&pool)
        .await
        .expect("Should query columns");

        let names: Vec<&str> = columns.iter().map(|(c,)| c.as_str()).collect();

        assert!(names.contains(&"id"));
        assert!(names.contains(&"user_id"));
        assert!(names.contains(&"access_token_hash"));
        assert!(names.contains(&"expires_at"));
    }

    #[tokio::test]
    async fn test_user_personas_table_exists() {
        let pool = create_test_pool().await;

        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM user_personas")
            .fetch_one(&pool)
            .await
            .expect("user_personas table should exist");

        assert!(count >= 0, "user_personas deve existir");
    }

    #[tokio::test]
    async fn test_personas_defined() {
        let pool = create_test_pool().await;

        let personas: Vec<(String,)> = sqlx::query_as("SELECT name FROM tenant_personas ORDER BY name")
            .fetch_all(&pool)
            .await
            .expect("Should fetch personas");

        assert!(!personas.is_empty(), "Deve haver personas definidas");

        let names: Vec<&str> = personas.iter().map(|(n,)| n.as_str()).collect();
        // Personas esperadas do sistema
        for expected in ["waiter", "cashier", "kitchen", "bar"] {
            assert!(
                names.contains(&expected),
                "Persona '{}' deve existir",
                expected
            );
        }
    }

    #[tokio::test]
    async fn test_user_roles_present() {
        let pool = create_test_pool().await;

        let roles: Vec<(String,)> =
            sqlx::query_as("SELECT DISTINCT role FROM users ORDER BY role")
                .fetch_all(&pool)
                .await
                .expect("Should fetch roles");

        assert!(!roles.is_empty(), "Deve haver usuários com roles");

        let role_names: Vec<&str> = roles.iter().map(|(r,)| r.as_str()).collect();
        assert!(
            role_names.contains(&"platform_admin"),
            "Deve existir um platform_admin"
        );
    }

    #[tokio::test]
    async fn test_session_cleanup_query_works() {
        let pool = create_test_pool().await;

        // Verifica que a query de limpeza de sessões expiradas é válida
        let result = sqlx::query(
            r#"
            DELETE FROM active_sessions
            WHERE expires_at < NOW() - INTERVAL '24 hours'
            AND revoked_at IS NOT NULL
            "#,
        )
        .execute(&pool)
        .await;

        assert!(result.is_ok(), "Query de limpeza de sessões deve funcionar");
    }

    #[tokio::test]
    async fn test_non_platform_users_have_tenant() {
        let pool = create_test_pool().await;

        let users: Vec<(String, Option<uuid::Uuid>, String)> = sqlx::query_as(
            r#"
            SELECT email, tenant_id, role
            FROM users
            WHERE is_active = true
            LIMIT 20
            "#,
        )
        .fetch_all(&pool)
        .await
        .expect("Should fetch users");

        for (email, tenant_id, role) in &users {
            if role != "platform_admin" {
                assert!(
                    tenant_id.is_some(),
                    "Usuário {} (role: {}) deve ter tenant_id",
                    email,
                    role
                );
            }
        }
    }

    #[tokio::test]
    async fn test_fixture_tenant_exists() {
        let pool = create_test_pool().await;

        let result: Option<(uuid::Uuid,)> = sqlx::query_as(
            "SELECT id FROM tenants WHERE id = '11111111-1111-1111-1111-111111111111'",
        )
        .fetch_optional(&pool)
        .await
        .expect("Should query tenant");

        assert!(
            result.is_some(),
            "Tenant Bom Sabor deve existir nas fixtures"
        );
    }
}
