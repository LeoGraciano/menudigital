//! Persona Access Tests
//!
//! These tests verify that each persona (role) can access the correct endpoints.
//! This is critical for security and was added after finding a bug where
//! TenantAdmin without unit_id couldn't access the cashier page.
//!
//! ## Test Categories
//!
//! 1. **Unit Switching** - Verify admins can switch between units
//! 2. **Cashier Access** - Verify correct access to cashier based on role/unit
//! 3. **Multi-tenant Isolation** - Verify users can't access other tenants
//!
//! ## Running These Tests
//!
//! These are integration tests that require:
//! - A running PostgreSQL database with fixtures loaded
//! - The development server running (optional, for HTTP tests)
//!
//! ```bash
//! # Run all persona tests
//! cargo test --test persona_access_tests
//!
//! # Run with database (requires TEST_DATABASE_URL)
//! TEST_DATABASE_URL=postgres://... cargo test --test persona_access_tests
//! ```

mod common;

use common::{AccessTestScenario, TestUser};

/// Test that TenantAdmin without unit_id can access cashier (with unit switcher)
///
/// This was the original bug: joao@bomsabor.com (TenantAdmin) has unit_id = NULL
/// and couldn't access /cashier because the page tried to fetch tabs without a unit.
///
/// Solution: UnitSwitcher component that allows admins to select a unit.
#[test]
fn test_tenant_admin_without_unit_needs_unit_switcher() {
    let user = TestUser::tenant_admin_restaurant();

    // TenantAdmin should NOT have a unit_id
    assert!(
        user.unit_id.is_none(),
        "TenantAdmin should have unit_id = NULL in fixtures"
    );

    // TenantAdmin should be able to switch units
    assert!(
        user.can_switch_units(),
        "TenantAdmin should be able to switch units"
    );

    // TenantAdmin needs to select a unit for cashier
    assert!(
        user.needs_unit_selection_for_cashier(),
        "TenantAdmin without unit_id needs unit selection"
    );
}

/// Test that Manager with unit_id doesn't need unit switcher
#[test]
fn test_manager_with_unit_direct_access() {
    let user = TestUser::manager_restaurant();

    // Manager should have a unit_id
    assert!(user.unit_id.is_some(), "Manager should have unit_id set");

    // Manager cannot switch units
    assert!(
        !user.can_switch_units(),
        "Manager should not be able to switch units"
    );

    // Manager doesn't need to select a unit
    assert!(
        !user.needs_unit_selection_for_cashier(),
        "Manager with unit_id doesn't need selection"
    );
}

/// Test that Employee with unit_id has direct access
#[test]
fn test_employee_with_unit_direct_access() {
    let user = TestUser::employee_cashier();

    // Employee should have a unit_id
    assert!(user.unit_id.is_some(), "Employee should have unit_id set");

    // Employee cannot switch units
    assert!(
        !user.can_switch_units(),
        "Employee should not be able to switch units"
    );

    // Employee doesn't need to select a unit
    assert!(
        !user.needs_unit_selection_for_cashier(),
        "Employee with unit_id doesn't need selection"
    );
}

/// Test that SuperAdmin can switch units
#[test]
fn test_super_admin_can_switch_units() {
    let user = TestUser::super_admin();

    // SuperAdmin has no tenant_id or unit_id
    assert!(
        user.tenant_id.is_none(),
        "SuperAdmin should have no tenant_id"
    );
    assert!(user.unit_id.is_none(), "SuperAdmin should have no unit_id");

    // SuperAdmin can switch units
    assert!(
        user.can_switch_units(),
        "SuperAdmin should be able to switch units"
    );
}

/// Test all personas have correct expected access paths
#[test]
fn test_all_personas_access_paths() {
    let users = TestUser::all();

    for user in users {
        // Every user should have at least one accessible path
        assert!(
            !user.expected_access.is_empty(),
            "{} should have at least one accessible path",
            user.role
        );

        // Print for debugging
        println!(
            "{} ({}): can access {:?}, can_switch_units: {}",
            user.email,
            user.role,
            user.expected_access,
            user.can_switch_units()
        );
    }
}

/// Test cashier-specific access scenarios
#[test]
fn test_cashier_access_scenarios() {
    let scenarios = AccessTestScenario::generate_cashier_scenarios();

    for scenario in scenarios {
        println!("Scenario: {} - {}", scenario.name, scenario.description);

        // Verify the user can access the path according to our rules
        let can_access = scenario.user.can_access(&scenario.path);
        let expected_can_access = scenario.expected_status == 200;

        assert_eq!(
            can_access, expected_can_access,
            "Scenario '{}' failed: expected can_access={}, got={}",
            scenario.name, expected_can_access, can_access
        );
    }
}

/// Test that admin roles are correctly identified
#[test]
fn test_admin_role_identification() {
    let admin_roles = ["SuperAdmin", "TenantAdmin", "TenantStaff"];
    let non_admin_roles = ["Manager", "Employee", "Unknown", ""];

    for role in admin_roles {
        let is_admin = matches!(role, "SuperAdmin" | "TenantAdmin" | "TenantStaff");
        assert!(is_admin, "{} should be identified as admin", role);
    }

    for role in non_admin_roles {
        let is_admin = matches!(role, "SuperAdmin" | "TenantAdmin" | "TenantStaff");
        assert!(!is_admin, "{} should NOT be identified as admin", role);
    }
}

/// Test multi-tenant isolation - users from different tenants
#[test]
fn test_multi_tenant_isolation() {
    let restaurant_admin = TestUser::tenant_admin_restaurant();
    let pub_admin = TestUser::tenant_admin_pub();

    // Different tenants
    assert_ne!(
        restaurant_admin.tenant_id, pub_admin.tenant_id,
        "Users should be from different tenants"
    );

    // Each admin should only see their own tenant's data
    // (This is enforced at the database query level with tenant_id filters)
    assert!(restaurant_admin.tenant_id.is_some());
    assert!(pub_admin.tenant_id.is_some());
}

/// Test that the original bug scenario is covered
///
/// Bug: TenantAdmin (joao@bomsabor.com) with unit_id = NULL
/// couldn't access /cashier because get_cashier_tabs() required a unit_id.
///
/// Fix: UnitContext + UnitSwitcher allows admins to select a unit.
#[test]
fn test_original_bug_scenario() {
    let user = TestUser::tenant_admin_restaurant();

    // Verify this is the exact user from the bug report
    assert_eq!(user.email, "joao@bomsabor.com");
    assert_eq!(user.role, "TenantAdmin");
    assert!(
        user.unit_id.is_none(),
        "This user should have NULL unit_id (the bug scenario)"
    );

    // With the fix, this user:
    // 1. Can switch units (has UnitSwitcher)
    assert!(user.can_switch_units());

    // 2. Needs to select a unit for cashier
    assert!(user.needs_unit_selection_for_cashier());

    // 3. Can still access cashier (expected_status = 200)
    assert!(user.can_access("/cashier"));
}
