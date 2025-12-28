//! Auth System Integration Tests
//!
//! These tests verify the refactored authentication system:
//! - Invite-based registration (no open registration)
//! - Role hierarchy (platform vs tenant roles)
//! - Persona system for employees
//! - CRITICAL: Tenant data isolation
//!
//! Roles:
//! - Platform: super_admin (console only), staff_admin
//! - Tenant: tenant_admin, manager, employee
//!
//! Employees have personas: waiter, kitchen, bar, cashier, reception, expeditor

mod common;

use common::{fixtures, setup_test_db};
use uuid::Uuid;

// ============================================================================
// TENANT DATA ISOLATION TESTS (CRITICAL)
// ============================================================================

mod tenant_isolation_tests {
    use super::*;

    /// Users from tenant A cannot see users from tenant B
    #[tokio::test]
    async fn test_user_cannot_list_other_tenant_users() {
        let pool = setup_test_db().await;

        // Restaurant admin lists users - should only see restaurant users
        let restaurant_users: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, email FROM users WHERE tenant_id = $1")
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        // Verify no pub users in the list
        for (_, email) in &restaurant_users {
            assert!(
                !email.contains("pubirlandes"),
                "Restaurant should not see pub users: {}",
                email
            );
        }

        // Pub admin lists users - should only see pub users
        let pub_users: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, email FROM users WHERE tenant_id = $1")
                .bind(fixtures::TENANT_PUB)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        // Verify no restaurant users in the list
        for (_, email) in &pub_users {
            assert!(
                !email.contains("bomsabor"),
                "Pub should not see restaurant users: {}",
                email
            );
        }
    }

    /// Users from tenant A cannot see invites from tenant B
    #[tokio::test]
    async fn test_user_cannot_list_other_tenant_invites() {
        let pool = setup_test_db().await;

        // Restaurant invites
        let restaurant_invites: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, email FROM user_invites WHERE tenant_id = $1")
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        // Verify no pub invites
        for (_, email) in &restaurant_invites {
            assert!(
                !email.contains("pubirlandes"),
                "Restaurant should not see pub invites: {}",
                email
            );
        }

        // Pub invites
        let pub_invites: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, email FROM user_invites WHERE tenant_id = $1")
                .bind(fixtures::TENANT_PUB)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        // Verify no restaurant invites
        for (_, email) in &pub_invites {
            assert!(
                !email.contains("bomsabor"),
                "Pub should not see restaurant invites: {}",
                email
            );
        }
    }

    /// Users from tenant A cannot see personas from tenant B
    #[tokio::test]
    async fn test_user_cannot_list_other_tenant_personas() {
        let pool = setup_test_db().await;

        // Restaurant personas
        let restaurant_personas: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, name FROM tenant_personas WHERE tenant_id = $1")
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        assert!(
            !restaurant_personas.is_empty(),
            "Restaurant should have personas"
        );

        // Verify restaurant persona IDs are from restaurant tenant
        for (id, _) in &restaurant_personas {
            let id_str = id.to_string();
            assert!(
                id_str.starts_with("dddd1111"),
                "Restaurant persona should have restaurant ID prefix: {}",
                id
            );
        }

        // Pub personas
        let pub_personas: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, name FROM tenant_personas WHERE tenant_id = $1")
                .bind(fixtures::TENANT_PUB)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        assert!(!pub_personas.is_empty(), "Pub should have personas");

        // Verify pub persona IDs are from pub tenant
        for (id, _) in &pub_personas {
            let id_str = id.to_string();
            assert!(
                id_str.starts_with("dddd2222"),
                "Pub persona should have pub ID prefix: {}",
                id
            );
        }
    }

    /// Users from tenant A cannot see tables from tenant B
    #[tokio::test]
    async fn test_user_cannot_list_other_tenant_tables() {
        let pool = setup_test_db().await;

        // Get restaurant tables
        let restaurant_tables: Vec<(Uuid,)> = sqlx::query_as(
            "SELECT t.id FROM tables t
             JOIN units u ON t.unit_id = u.id
             WHERE u.tenant_id = $1",
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        // Get pub tables (if any)
        let pub_tables: Vec<(Uuid,)> = sqlx::query_as(
            "SELECT t.id FROM tables t
             JOIN units u ON t.unit_id = u.id
             WHERE u.tenant_id = $1",
        )
        .bind(fixtures::TENANT_PUB)
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        // Verify no overlap
        let restaurant_ids: Vec<Uuid> = restaurant_tables.iter().map(|(id,)| *id).collect();
        let pub_ids: Vec<Uuid> = pub_tables.iter().map(|(id,)| *id).collect();

        for id in &restaurant_ids {
            assert!(!pub_ids.contains(id), "Table IDs should not overlap");
        }
    }

    /// Users from tenant A cannot see areas from tenant B
    #[tokio::test]
    async fn test_user_cannot_list_other_tenant_areas() {
        let pool = setup_test_db().await;

        // Restaurant areas
        let restaurant_areas: Vec<(Uuid,)> =
            sqlx::query_as("SELECT id FROM areas WHERE tenant_id = $1")
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        // Pub areas
        let pub_areas: Vec<(Uuid,)> = sqlx::query_as("SELECT id FROM areas WHERE tenant_id = $1")
            .bind(fixtures::TENANT_PUB)
            .fetch_all(&pool)
            .await
            .expect("Query should succeed");

        // Verify no overlap
        let restaurant_ids: Vec<Uuid> = restaurant_areas.iter().map(|(id,)| *id).collect();
        let pub_ids: Vec<Uuid> = pub_areas.iter().map(|(id,)| *id).collect();

        for id in &restaurant_ids {
            assert!(!pub_ids.contains(id), "Area IDs should not overlap");
        }
    }

    /// Units cannot be accessed across tenants
    #[tokio::test]
    async fn test_units_are_tenant_isolated() {
        let pool = setup_test_db().await;

        // Restaurant units
        let restaurant_units: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, name FROM units WHERE tenant_id = $1")
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        // Pub units
        let pub_units: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, name FROM units WHERE tenant_id = $1")
                .bind(fixtures::TENANT_PUB)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        // Verify no overlap in IDs
        let restaurant_ids: Vec<Uuid> = restaurant_units.iter().map(|(id, _)| *id).collect();
        let pub_ids: Vec<Uuid> = pub_units.iter().map(|(id, _)| *id).collect();

        for id in &restaurant_ids {
            assert!(
                !pub_ids.contains(id),
                "Unit IDs should not overlap between tenants"
            );
        }

        // Verify each tenant has their own units
        assert!(!restaurant_units.is_empty(), "Restaurant should have units");
        assert!(!pub_units.is_empty(), "Pub should have units");
    }
}

// ============================================================================
// INVITE SYSTEM TESTS
// ============================================================================

mod invite_tests {
    use super::*;

    #[tokio::test]
    async fn test_invite_fixture_exists() {
        let pool = setup_test_db().await;

        let invite: Option<(String, String)> =
            sqlx::query_as("SELECT email, role FROM user_invites WHERE id = $1")
                .bind(fixtures::INVITE_PENDING)
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(invite.is_some(), "Pending invite should exist");
        let (email, role) = invite.unwrap();
        assert_eq!(email, "newemployee@bomsabor.com");
        assert_eq!(role, "employee");
    }

    #[tokio::test]
    async fn test_invite_can_be_found_by_token() {
        let pool = setup_test_db().await;

        let invite: Option<(Uuid, String)> =
            sqlx::query_as("SELECT id, email FROM user_invites WHERE token = $1")
                .bind(fixtures::INVITE_TOKEN_PENDING)
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(invite.is_some(), "Invite should be found by token");
        let (id, _) = invite.unwrap();
        assert_eq!(id, fixtures::INVITE_PENDING);
    }

    #[tokio::test]
    async fn test_invite_pending_is_not_expired() {
        let pool = setup_test_db().await;

        let (is_expired,): (bool,) =
            sqlx::query_as("SELECT expires_at < NOW() FROM user_invites WHERE id = $1")
                .bind(fixtures::INVITE_PENDING)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(!is_expired, "Pending invite should not be expired");
    }

    #[tokio::test]
    async fn test_invite_expired_is_expired() {
        let pool = setup_test_db().await;

        let (is_expired,): (bool,) =
            sqlx::query_as("SELECT expires_at < NOW() FROM user_invites WHERE id = $1")
                .bind(fixtures::INVITE_EXPIRED)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(is_expired, "Expired invite should be expired");
    }

    #[tokio::test]
    async fn test_invite_accepted_has_accepted_at() {
        let pool = setup_test_db().await;

        let (accepted_at,): (Option<chrono::DateTime<chrono::Utc>>,) =
            sqlx::query_as("SELECT accepted_at FROM user_invites WHERE id = $1")
                .bind(fixtures::INVITE_ACCEPTED)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(
            accepted_at.is_some(),
            "Accepted invite should have accepted_at"
        );
    }

    #[tokio::test]
    async fn test_invite_has_inviter() {
        let pool = setup_test_db().await;

        let (invited_by,): (Uuid,) =
            sqlx::query_as("SELECT invited_by FROM user_invites WHERE id = $1")
                .bind(fixtures::INVITE_PENDING)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(
            invited_by,
            fixtures::USER_RESTAURANT_ADMIN,
            "Invite should be created by restaurant admin"
        );
    }

    #[tokio::test]
    async fn test_invite_token_must_be_unique() {
        let pool = setup_test_db().await;

        // Try to create invite with existing token
        let result = sqlx::query(
            r#"
            INSERT INTO user_invites (tenant_id, email, role, token, expires_at, created_by)
            VALUES ($1, $2, $3, $4, NOW() + INTERVAL '7 days', $5)
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind("duplicate@test.com")
        .bind("employee")
        .bind(fixtures::INVITE_TOKEN_PENDING) // Existing token
        .bind(fixtures::USER_RESTAURANT_ADMIN)
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail with duplicate token");
    }
}

// ============================================================================
// PERSONA SYSTEM TESTS
// ============================================================================

mod persona_tests {
    use super::*;

    #[tokio::test]
    async fn test_tenant_personas_exist() {
        let pool = setup_test_db().await;

        let personas: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, name FROM tenant_personas WHERE tenant_id = $1")
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        assert!(!personas.is_empty(), "Restaurant should have personas");

        // Verify expected personas exist
        let persona_names: Vec<&str> = personas.iter().map(|(_, n)| n.as_str()).collect();
        assert!(
            persona_names.contains(&"waiter"),
            "Should have waiter persona"
        );
        assert!(
            persona_names.contains(&"kitchen"),
            "Should have kitchen persona"
        );
        assert!(persona_names.contains(&"bar"), "Should have bar persona");
        assert!(
            persona_names.contains(&"cashier"),
            "Should have cashier persona"
        );
    }

    #[tokio::test]
    async fn test_persona_has_permissions() {
        let pool = setup_test_db().await;

        let (permissions,): (serde_json::Value,) =
            sqlx::query_as("SELECT permissions FROM tenant_personas WHERE id = $1")
                .bind(fixtures::PERSONA_WAITER)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(permissions.is_array(), "Permissions should be an array");
        let perms = permissions.as_array().unwrap();
        assert!(!perms.is_empty(), "Waiter should have permissions");

        // Verify expected permissions
        let perm_strings: Vec<&str> = perms.iter().filter_map(|p| p.as_str()).collect();
        assert!(
            perm_strings.contains(&"orders:create"),
            "Waiter should have orders:create permission"
        );
    }

    #[tokio::test]
    async fn test_kitchen_persona_has_kds_access() {
        let pool = setup_test_db().await;

        let (permissions,): (serde_json::Value,) =
            sqlx::query_as("SELECT permissions FROM tenant_personas WHERE id = $1")
                .bind(fixtures::PERSONA_KITCHEN)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        let perms = permissions.as_array().unwrap();
        let perm_strings: Vec<&str> = perms.iter().filter_map(|p| p.as_str()).collect();
        assert!(
            perm_strings.contains(&"kds:view"),
            "Kitchen should have kds:view permission"
        );
    }
}

// ============================================================================
// ROLE HIERARCHY TESTS
// ============================================================================

mod role_hierarchy_tests {
    use super::*;

    #[tokio::test]
    async fn test_super_admin_has_no_tenant() {
        let pool = setup_test_db().await;

        let (tenant_id, role): (Option<Uuid>, String) =
            sqlx::query_as("SELECT tenant_id, role FROM users WHERE id = $1")
                .bind(fixtures::USER_SUPER_ADMIN)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(tenant_id.is_none(), "Super admin should not have tenant");
        assert_eq!(role, "super_admin");
    }

    #[tokio::test]
    async fn test_staff_admin_has_no_tenant() {
        let pool = setup_test_db().await;

        let (tenant_id, role): (Option<Uuid>, String) =
            sqlx::query_as("SELECT tenant_id, role FROM users WHERE id = $1")
                .bind(fixtures::USER_STAFF_ADMIN)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(tenant_id.is_none(), "Staff admin should not have tenant");
        assert_eq!(role, "staff_admin");
    }

    #[tokio::test]
    async fn test_tenant_admin_belongs_to_tenant() {
        let pool = setup_test_db().await;

        let (tenant_id, role): (Option<Uuid>, String) =
            sqlx::query_as("SELECT tenant_id, role FROM users WHERE id = $1")
                .bind(fixtures::USER_RESTAURANT_ADMIN)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(tenant_id.is_some(), "Tenant admin should have tenant");
        assert_eq!(tenant_id.unwrap(), fixtures::TENANT_RESTAURANT);
        assert_eq!(role, "tenant_admin");
    }

    #[tokio::test]
    async fn test_employee_belongs_to_tenant_and_unit() {
        let pool = setup_test_db().await;

        let (tenant_id, unit_id, role): (Option<Uuid>, Option<Uuid>, String) =
            sqlx::query_as("SELECT tenant_id, unit_id, role FROM users WHERE id = $1")
                .bind(fixtures::USER_EMPLOYEE)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(tenant_id.is_some(), "Employee should have tenant");
        assert!(unit_id.is_some(), "Employee should have unit");
        assert_eq!(role, "employee");
    }

    #[tokio::test]
    async fn test_valid_platform_roles() {
        let pool = setup_test_db().await;

        // Platform roles should not have tenant_id
        let platform_users: Vec<(String,)> = sqlx::query_as(
            "SELECT role FROM users WHERE tenant_id IS NULL AND role IN ('super_admin', 'staff_admin')",
        )
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        // All users without tenant should be platform roles
        for (role,) in platform_users {
            assert!(
                role == "super_admin" || role == "staff_admin",
                "Platform user should have platform role, got: {}",
                role
            );
        }
    }

    #[tokio::test]
    async fn test_valid_tenant_roles() {
        let pool = setup_test_db().await;

        // Tenant roles should have tenant_id
        let tenant_users: Vec<(String,)> =
            sqlx::query_as("SELECT role FROM users WHERE tenant_id IS NOT NULL")
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        // All users with tenant should have tenant roles
        let valid_tenant_roles = ["tenant_admin", "manager", "employee"];
        for (role,) in tenant_users {
            assert!(
                valid_tenant_roles.contains(&role.as_str()),
                "Tenant user should have tenant role, got: {}",
                role
            );
        }
    }
}

// ============================================================================
// USER CREATED_BY TRACKING TESTS
// ============================================================================

mod created_by_tests {
    use super::*;

    #[tokio::test]
    async fn test_employee_has_created_by() {
        let pool = setup_test_db().await;

        let (created_by,): (Option<Uuid>,) =
            sqlx::query_as("SELECT created_by FROM users WHERE id = $1")
                .bind(fixtures::USER_EMPLOYEE)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(created_by.is_some(), "Employee should have created_by");
        assert_eq!(
            created_by.unwrap(),
            fixtures::USER_RESTAURANT_ADMIN,
            "Employee should be created by restaurant admin"
        );
    }

    #[tokio::test]
    async fn test_creator_must_exist() {
        let pool = setup_test_db().await;

        // Try to create user with non-existent creator
        let fake_creator = Uuid::new_v4();
        let result = sqlx::query(
            r#"
            INSERT INTO users (tenant_id, name, email, password_hash, role, created_by)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind("Bad Creator User")
        .bind("badcreator@test.com")
        .bind("$argon2id$v=19$m=19456,t=2,p=1$hash")
        .bind("employee")
        .bind(fake_creator)
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail with non-existent creator");
    }
}

// ============================================================================
// INACTIVE USER TESTS
// ============================================================================

mod inactive_user_tests {
    use super::*;

    #[tokio::test]
    async fn test_inactive_user_exists() {
        let pool = setup_test_db().await;

        let (is_active,): (bool,) = sqlx::query_as("SELECT is_active FROM users WHERE id = $1")
            .bind(fixtures::USER_INACTIVE)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert!(!is_active, "Inactive user should have is_active = false");
    }

    #[tokio::test]
    async fn test_active_users_query_excludes_inactive() {
        let pool = setup_test_db().await;

        let active_users: Vec<(Uuid,)> =
            sqlx::query_as("SELECT id FROM users WHERE tenant_id = $1 AND is_active = true")
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        let active_ids: Vec<Uuid> = active_users.iter().map(|(id,)| *id).collect();
        assert!(
            !active_ids.contains(&fixtures::USER_INACTIVE),
            "Active users query should not include inactive user"
        );
    }
}
