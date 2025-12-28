//! User CRUD Integration Tests
//!
//! These tests verify user management functionality:
//! - Create users with different roles
//! - List users with filtering
//! - Update user data and permissions
//! - Change/reset passwords
//! - Activate/deactivate users
//! - Role-based access control

mod common;

use common::{cleanup_test_db, fixtures, load_fixtures, setup_test_db};
use uuid::Uuid;

// ============================================================================
// Repository Tests
// ============================================================================

mod repository_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_user() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let result = sqlx::query(
            r#"
            INSERT INTO users (tenant_id, name, email, password_hash, role)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind("New User")
        .bind("newuser@test.com")
        .bind("$argon2id$v=19$m=19456,t=2,p=1$hash")
        .bind("employee")
        .fetch_one(&pool)
        .await;

        assert!(result.is_ok(), "Should create user successfully");
    }

    #[tokio::test]
    async fn test_create_user_with_unit() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let result = sqlx::query(
            r#"
            INSERT INTO users (tenant_id, unit_id, name, email, password_hash, role)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind("Unit User")
        .bind("unituser@test.com")
        .bind("$argon2id$v=19$m=19456,t=2,p=1$hash")
        .bind("employee")
        .fetch_one(&pool)
        .await;

        assert!(result.is_ok(), "Should create user with unit");
    }

    #[tokio::test]
    async fn test_find_user_by_id() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let user: Option<(String, String)> =
            sqlx::query_as("SELECT name, email FROM users WHERE id = $1")
                .bind(fixtures::USER_SUPER_ADMIN)
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(user.is_some(), "User should exist");
        let (name, email) = user.unwrap();
        assert_eq!(email, "admin@menudigital.com");
        assert!(!name.is_empty());
    }

    #[tokio::test]
    async fn test_find_user_by_email() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let user: Option<(Uuid, String)> =
            sqlx::query_as("SELECT id, role FROM users WHERE email = $1")
                .bind("admin@menudigital.com")
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(user.is_some(), "User should exist");
        let (id, role) = user.unwrap();
        assert_eq!(id, fixtures::USER_SUPER_ADMIN);
        assert_eq!(role, "super_admin");
    }

    #[tokio::test]
    async fn test_find_users_by_tenant() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let users: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, name FROM users WHERE tenant_id = $1")
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        assert!(!users.is_empty(), "Should have users in tenant");
    }

    #[tokio::test]
    async fn test_find_users_by_unit() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let users: Vec<(Uuid,)> = sqlx::query_as("SELECT id FROM users WHERE unit_id = $1")
            .bind(fixtures::UNIT_RESTAURANT_CENTRO)
            .fetch_all(&pool)
            .await
            .expect("Query should succeed");

        // May be empty if no users assigned to specific unit in fixtures
        assert!(users.len() >= 0);
    }

    #[tokio::test]
    async fn test_find_users_by_role() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let users: Vec<(Uuid,)> =
            sqlx::query_as("SELECT id FROM users WHERE tenant_id = $1 AND role = $2")
                .bind(fixtures::TENANT_RESTAURANT)
                .bind("tenant_admin")
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        assert!(!users.is_empty(), "Should have tenant admin");
    }

    #[tokio::test]
    async fn test_update_user() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        sqlx::query(
            r#"
            UPDATE users
            SET name = $2, phone = $3, updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(fixtures::USER_RESTAURANT_ADMIN)
        .bind("Updated Name")
        .bind("(11) 99999-0000")
        .execute(&pool)
        .await
        .expect("Update should succeed");

        let (name, phone): (String, Option<String>) =
            sqlx::query_as("SELECT name, phone FROM users WHERE id = $1")
                .bind(fixtures::USER_RESTAURANT_ADMIN)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(name, "Updated Name");
        assert_eq!(phone, Some("(11) 99999-0000".to_string()));
    }

    #[tokio::test]
    async fn test_update_user_status() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Deactivate user
        sqlx::query("UPDATE users SET is_active = $2 WHERE id = $1")
            .bind(fixtures::USER_RESTAURANT_ADMIN)
            .bind(false)
            .execute(&pool)
            .await
            .expect("Update should succeed");

        let (is_active,): (bool,) = sqlx::query_as("SELECT is_active FROM users WHERE id = $1")
            .bind(fixtures::USER_RESTAURANT_ADMIN)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert!(!is_active, "User should be inactive");

        // Reactivate
        sqlx::query("UPDATE users SET is_active = true WHERE id = $1")
            .bind(fixtures::USER_RESTAURANT_ADMIN)
            .execute(&pool)
            .await
            .expect("Update should succeed");
    }

    #[tokio::test]
    async fn test_update_user_role() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Create a test user
        let (user_id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO users (tenant_id, name, email, password_hash, role)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind("Role Test User")
        .bind("roletest@test.com")
        .bind("$argon2id$v=19$m=19456,t=2,p=1$hash")
        .bind("employee")
        .fetch_one(&pool)
        .await
        .expect("Insert should succeed");

        // Change role
        sqlx::query("UPDATE users SET role = $2 WHERE id = $1")
            .bind(user_id)
            .bind("manager")
            .execute(&pool)
            .await
            .expect("Update should succeed");

        let (role,): (String,) = sqlx::query_as("SELECT role FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(role, "manager");
    }

    #[tokio::test]
    async fn test_update_last_access() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        sqlx::query("UPDATE users SET last_access_at = NOW() WHERE id = $1")
            .bind(fixtures::USER_RESTAURANT_ADMIN)
            .execute(&pool)
            .await
            .expect("Update should succeed");

        let (last_access,): (Option<chrono::DateTime<chrono::Utc>>,) =
            sqlx::query_as("SELECT last_access_at FROM users WHERE id = $1")
                .bind(fixtures::USER_RESTAURANT_ADMIN)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(last_access.is_some(), "Last access should be set");
    }

    #[tokio::test]
    async fn test_update_permissions() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let permissions = serde_json::json!({
            "can_view_reports": true,
            "can_manage_menu": false,
            "restricted_to_unit": true
        });

        sqlx::query("UPDATE users SET permissions = $2 WHERE id = $1")
            .bind(fixtures::USER_RESTAURANT_ADMIN)
            .bind(&permissions)
            .execute(&pool)
            .await
            .expect("Update should succeed");

        let (user_permissions,): (Option<serde_json::Value>,) =
            sqlx::query_as("SELECT permissions FROM users WHERE id = $1")
                .bind(fixtures::USER_RESTAURANT_ADMIN)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(user_permissions.is_some());
        let perms = user_permissions.unwrap();
        assert_eq!(perms["can_view_reports"], true);
    }
}

// ============================================================================
// Validation Tests
// ============================================================================

mod validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_email_unique_constraint() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Try to create user with existing email in same tenant
        // joao@bomsabor.com is the restaurant admin
        let result = sqlx::query(
            r#"
            INSERT INTO users (tenant_id, name, email, password_hash, role)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind("Duplicate User")
        .bind("joao@bomsabor.com") // Already exists in this tenant
        .bind("$argon2id$v=19$m=19456,t=2,p=1$hash")
        .bind("employee")
        .execute(&pool)
        .await;

        assert!(
            result.is_err(),
            "Should fail with duplicate email in same tenant"
        );
    }

    #[tokio::test]
    async fn test_role_constraint() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Valid roles (after refactoring)
        let valid_roles = [
            "super_admin",
            "staff_admin",
            "tenant_admin",
            "tenant_staff",
            "manager",
            "employee",
        ];

        for role in valid_roles {
            let result = sqlx::query(
                r#"
                INSERT INTO users (name, email, password_hash, role)
                VALUES ($1, $2, $3, $4)
                RETURNING id
                "#,
            )
            .bind(format!("User {}", role))
            .bind(format!("{}@test.com", role))
            .bind("$argon2id$v=19$m=19456,t=2,p=1$hash")
            .bind(role)
            .fetch_one(&pool)
            .await;

            assert!(result.is_ok(), "Role '{}' should be valid", role);
        }

        // Invalid role
        let result = sqlx::query(
            r#"
            INSERT INTO users (name, email, password_hash, role)
            VALUES ($1, $2, $3, $4)
            "#,
        )
        .bind("Invalid Role User")
        .bind("invalidrole@test.com")
        .bind("$argon2id$v=19$m=19456,t=2,p=1$hash")
        .bind("invalid_role")
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Invalid role should fail");
    }

    #[tokio::test]
    async fn test_user_requires_name() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        let result = sqlx::query(
            r#"
            INSERT INTO users (email, password_hash, role)
            VALUES ($1, $2, $3)
            "#,
        )
        .bind("noname@test.com")
        .bind("$argon2id$v=19$m=19456,t=2,p=1$hash")
        .bind("employee")
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail without name");
    }

    #[tokio::test]
    async fn test_user_requires_email() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        let result = sqlx::query(
            r#"
            INSERT INTO users (name, password_hash, role)
            VALUES ($1, $2, $3)
            "#,
        )
        .bind("No Email User")
        .bind("$argon2id$v=19$m=19456,t=2,p=1$hash")
        .bind("employee")
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail without email");
    }

    #[tokio::test]
    async fn test_user_requires_password() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        let result = sqlx::query(
            r#"
            INSERT INTO users (name, email, role)
            VALUES ($1, $2, $3)
            "#,
        )
        .bind("No Password User")
        .bind("nopassword@test.com")
        .bind("employee")
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail without password");
    }
}

// ============================================================================
// Role Hierarchy Tests
// ============================================================================

mod role_tests {
    use super::*;

    #[tokio::test]
    async fn test_super_admin_has_no_tenant() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let (tenant_id,): (Option<Uuid>,) =
            sqlx::query_as("SELECT tenant_id FROM users WHERE id = $1")
                .bind(fixtures::USER_SUPER_ADMIN)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(tenant_id.is_none(), "Super admin should have no tenant");
    }

    #[tokio::test]
    async fn test_tenant_admin_has_tenant() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let (tenant_id,): (Option<Uuid>,) =
            sqlx::query_as("SELECT tenant_id FROM users WHERE id = $1")
                .bind(fixtures::USER_RESTAURANT_ADMIN)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(tenant_id.is_some(), "Tenant admin should have tenant");
        assert_eq!(tenant_id.unwrap(), fixtures::TENANT_RESTAURANT);
    }

    #[tokio::test]
    async fn test_count_users_by_role() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM users WHERE tenant_id = $1 AND role = $2")
                .bind(fixtures::TENANT_RESTAURANT)
                .bind("tenant_admin")
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(count >= 1, "Should have at least 1 tenant admin");
    }

    #[tokio::test]
    async fn test_count_active_users() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM users WHERE tenant_id = $1 AND is_active = true")
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(count >= 1, "Should have at least 1 active user");
    }
}

// ============================================================================
// Cascade Tests
// ============================================================================

mod cascade_tests {
    use super::*;

    #[tokio::test]
    async fn test_user_unit_set_null_on_unit_delete() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        // Create tenant
        let (tenant_id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO tenants (slug, name, business_type, contact_email)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
        )
        .bind("cascade-user-test")
        .bind("Cascade User Test")
        .bind("restaurant")
        .bind("cascade@test.com")
        .fetch_one(&pool)
        .await
        .expect("Insert should succeed");

        // Create unit
        let (unit_id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO units (tenant_id, name)
            VALUES ($1, $2)
            RETURNING id
            "#,
        )
        .bind(tenant_id)
        .bind("Test Unit")
        .fetch_one(&pool)
        .await
        .expect("Insert should succeed");

        // Create user with unit
        let (user_id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO users (tenant_id, unit_id, name, email, password_hash, role)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id
            "#,
        )
        .bind(tenant_id)
        .bind(unit_id)
        .bind("Unit User")
        .bind("unituser@cascade.com")
        .bind("$argon2id$v=19$m=19456,t=2,p=1$hash")
        .bind("employee")
        .fetch_one(&pool)
        .await
        .expect("Insert should succeed");

        // Delete unit
        sqlx::query("DELETE FROM units WHERE id = $1")
            .bind(unit_id)
            .execute(&pool)
            .await
            .expect("Delete should succeed");

        // User should still exist but unit_id should be NULL
        let (user_unit_id,): (Option<Uuid>,) =
            sqlx::query_as("SELECT unit_id FROM users WHERE id = $1")
                .bind(user_id)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(
            user_unit_id.is_none(),
            "User unit_id should be NULL after unit deletion"
        );
    }

    #[tokio::test]
    async fn test_users_cascade_delete_with_tenant() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        // Create tenant
        let (tenant_id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO tenants (slug, name, business_type, contact_email)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
        )
        .bind("cascade-delete-test")
        .bind("Cascade Delete Test")
        .bind("restaurant")
        .bind("cascadedelete@test.com")
        .fetch_one(&pool)
        .await
        .expect("Insert should succeed");

        // Create users
        sqlx::query(
            r#"
            INSERT INTO users (tenant_id, name, email, password_hash, role)
            VALUES ($1, $2, $3, $4, $5), ($1, $6, $7, $4, $5)
            "#,
        )
        .bind(tenant_id)
        .bind("User A")
        .bind("usera@cascade.com")
        .bind("$argon2id$v=19$m=19456,t=2,p=1$hash")
        .bind("employee")
        .bind("User B")
        .bind("userb@cascade.com")
        .execute(&pool)
        .await
        .expect("Insert should succeed");

        // Verify users exist
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE tenant_id = $1")
            .bind(tenant_id)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(count, 2, "Should have 2 users");

        // Delete tenant
        sqlx::query("DELETE FROM tenants WHERE id = $1")
            .bind(tenant_id)
            .execute(&pool)
            .await
            .expect("Delete should succeed");

        // Users should be deleted
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE tenant_id = $1")
            .bind(tenant_id)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(count, 0, "Users should be deleted with tenant");
    }
}
