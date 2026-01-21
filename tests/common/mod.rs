//! Common test utilities and fixtures
//!
//! Provides shared helpers for integration tests.
//! Following Dioxus 0.7 testing patterns.

use std::collections::HashMap;

/// Test user credentials and expected access
#[derive(Debug, Clone)]
pub struct TestUser {
    pub email: String,
    pub password: String,
    pub role: String,
    pub tenant_id: Option<String>,
    pub unit_id: Option<String>,
    pub expected_access: Vec<String>,
}

impl TestUser {
    /// Super Admin - platform level access
    pub fn super_admin() -> Self {
        Self {
            email: "admin@menudigital.com".to_string(),
            password: "Test@123".to_string(),
            role: "SuperAdmin".to_string(),
            tenant_id: None,
            unit_id: None,
            expected_access: vec![
                "/dashboard".to_string(),
                "/admin".to_string(),
                "/cashier".to_string(),
                "/tables".to_string(),
                "/orders".to_string(),
                "/kds".to_string(),
            ],
        }
    }

    /// Tenant Admin (Restaurant) - no unit_id, can switch units
    pub fn tenant_admin_restaurant() -> Self {
        Self {
            email: "joao@bomsabor.com".to_string(),
            password: "Test@123".to_string(),
            role: "TenantAdmin".to_string(),
            tenant_id: Some("11111111-1111-1111-1111-111111111111".to_string()),
            unit_id: None, // Important: TenantAdmin has no unit_id
            expected_access: vec![
                "/dashboard".to_string(),
                "/admin".to_string(),
                "/cashier".to_string(),
                "/tables".to_string(),
                "/orders".to_string(),
            ],
        }
    }

    /// Manager (Restaurant Centro) - has unit_id
    pub fn manager_restaurant() -> Self {
        Self {
            email: "maria@bomsabor.com".to_string(),
            password: "Test@123".to_string(),
            role: "Manager".to_string(),
            tenant_id: Some("11111111-1111-1111-1111-111111111111".to_string()),
            unit_id: Some("aaaa1111-1111-1111-1111-111111111111".to_string()),
            expected_access: vec![
                "/dashboard".to_string(),
                "/cashier".to_string(),
                "/tables".to_string(),
                "/orders".to_string(),
            ],
        }
    }

    /// Employee/Waiter (Restaurant Centro) - has unit_id
    pub fn employee_waiter() -> Self {
        Self {
            email: "pedro@bomsabor.com".to_string(),
            password: "Test@123".to_string(),
            role: "Employee".to_string(),
            tenant_id: Some("11111111-1111-1111-1111-111111111111".to_string()),
            unit_id: Some("aaaa1111-1111-1111-1111-111111111111".to_string()),
            expected_access: vec!["/tables".to_string(), "/orders".to_string()],
        }
    }

    /// Employee/Cashier (Restaurant Centro) - has unit_id
    pub fn employee_cashier() -> Self {
        Self {
            email: "caixa@bomsabor.com".to_string(),
            password: "Test@123".to_string(),
            role: "Employee".to_string(),
            tenant_id: Some("11111111-1111-1111-1111-111111111111".to_string()),
            unit_id: Some("aaaa1111-1111-1111-1111-111111111111".to_string()),
            expected_access: vec!["/cashier".to_string(), "/orders".to_string()],
        }
    }

    /// Tenant Admin (Pub) - no unit_id, can switch units
    pub fn tenant_admin_pub() -> Self {
        Self {
            email: "patrick@pubirlandes.com".to_string(),
            password: "Test@123".to_string(),
            role: "TenantAdmin".to_string(),
            tenant_id: Some("22222222-2222-2222-2222-222222222222".to_string()),
            unit_id: None,
            expected_access: vec![
                "/dashboard".to_string(),
                "/admin".to_string(),
                "/cashier".to_string(),
                "/tables".to_string(),
                "/orders".to_string(),
            ],
        }
    }

    /// Get all test users for comprehensive testing
    pub fn all() -> Vec<TestUser> {
        vec![
            Self::super_admin(),
            Self::tenant_admin_restaurant(),
            Self::manager_restaurant(),
            Self::employee_waiter(),
            Self::employee_cashier(),
            Self::tenant_admin_pub(),
        ]
    }

    /// Check if user should be able to access a path
    pub fn can_access(&self, path: &str) -> bool {
        self.expected_access.iter().any(|p| path.starts_with(p))
    }

    /// Check if user can switch units (admins without unit_id)
    pub fn can_switch_units(&self) -> bool {
        matches!(
            self.role.as_str(),
            "SuperAdmin" | "TenantAdmin" | "TenantStaff"
        )
    }

    /// Check if user needs to select a unit to access cashier
    pub fn needs_unit_selection_for_cashier(&self) -> bool {
        self.can_switch_units() && self.unit_id.is_none()
    }
}

/// Test scenarios for persona access validation
#[derive(Debug)]
pub struct AccessTestScenario {
    pub name: String,
    pub user: TestUser,
    pub path: String,
    pub expected_status: u16,
    pub description: String,
}

impl AccessTestScenario {
    /// Generate all access test scenarios
    pub fn generate_all() -> Vec<AccessTestScenario> {
        let mut scenarios = Vec::new();
        let paths = vec![
            ("/dashboard", "Dashboard page"),
            ("/admin", "Admin panel"),
            ("/cashier", "Cashier/register"),
            ("/tables", "Table management"),
            ("/orders", "Orders management"),
            ("/kds", "Kitchen Display System"),
        ];

        for user in TestUser::all() {
            for (path, desc) in &paths {
                let expected_status = if user.can_access(path) { 200 } else { 403 };

                scenarios.push(AccessTestScenario {
                    name: format!("{}_{}", user.role.to_lowercase(), path.replace("/", "")),
                    user: user.clone(),
                    path: path.to_string(),
                    expected_status,
                    description: format!("{} accessing {}", user.role, desc),
                });
            }
        }

        scenarios
    }

    /// Generate cashier-specific scenarios (the bug we found)
    pub fn generate_cashier_scenarios() -> Vec<AccessTestScenario> {
        vec![
            AccessTestScenario {
                name: "tenant_admin_no_unit_cashier".to_string(),
                user: TestUser::tenant_admin_restaurant(),
                path: "/cashier".to_string(),
                expected_status: 200, // Should work with unit switcher
                description: "TenantAdmin without unit_id should see unit switcher on cashier"
                    .to_string(),
            },
            AccessTestScenario {
                name: "manager_with_unit_cashier".to_string(),
                user: TestUser::manager_restaurant(),
                path: "/cashier".to_string(),
                expected_status: 200, // Direct access
                description: "Manager with unit_id should access cashier directly".to_string(),
            },
            AccessTestScenario {
                name: "employee_cashier_role_cashier".to_string(),
                user: TestUser::employee_cashier(),
                path: "/cashier".to_string(),
                expected_status: 200, // Has cashier persona
                description: "Employee with cashier persona should access cashier".to_string(),
            },
            AccessTestScenario {
                name: "employee_waiter_cashier".to_string(),
                user: TestUser::employee_waiter(),
                path: "/cashier".to_string(),
                expected_status: 403, // Waiter should not access cashier
                description: "Waiter should not access cashier page".to_string(),
            },
        ]
    }
}

/// Test database connection helper (server-only)
#[cfg(feature = "server")]
pub mod server_helpers {
    use sqlx::PgPool;
    use sqlx::postgres::PgPoolOptions;

    /// Get database URL for tests
    pub fn get_test_database_url() -> String {
        std::env::var("TEST_DATABASE_URL").unwrap_or_else(|_| {
            "postgres://menudigital:menudigital@localhost:5432/menudigital".to_string()
        })
    }

    /// Create a test database pool
    pub async fn create_test_pool() -> Result<PgPool, sqlx::Error> {
        let url = get_test_database_url();
        PgPoolOptions::new().max_connections(2).connect(&url).await
    }
}

/// Test server URL helper
pub fn get_test_server_url() -> String {
    std::env::var("TEST_SERVER_URL").unwrap_or_else(|_| "http://localhost:8080".to_string())
}
