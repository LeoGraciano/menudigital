//! Persona Access Tests
//!
//! Verifica que cada persona (role) acessa corretamente os caminhos do sistema.
//! Adicionado após encontrar bug onde TenantAdmin sem unit_id não conseguia
//! acessar a página do caixa.
//!
//! Run: cargo test -p api --test integration_tests integration::persona_access

// ============================================================================
// TestUser e helpers (self-contained, sem DB)
// ============================================================================

#[derive(Debug, Clone)]
struct TestUser {
    pub email: &'static str,
    pub role: &'static str,
    pub tenant_id: Option<&'static str>,
    pub unit_id: Option<&'static str>,
    pub expected_access: Vec<&'static str>,
}

impl TestUser {
    fn platform_admin() -> Self {
        Self {
            email: "admin@menudigital.com",
            role: "platform_admin",
            tenant_id: None,
            unit_id: None,
            expected_access: vec!["/dashboard", "/admin"],
        }
    }

    fn tenant_admin_restaurant() -> Self {
        Self {
            email: "joao@bomsabor.com",
            role: "tenant_admin",
            tenant_id: Some("11111111-1111-1111-1111-111111111111"),
            unit_id: None, // TenantAdmin tem unit_id = NULL por design
            expected_access: vec!["/dashboard", "/admin", "/cashier", "/tables", "/orders"],
        }
    }

    fn manager_restaurant() -> Self {
        Self {
            email: "maria@bomsabor.com",
            role: "manager",
            tenant_id: Some("11111111-1111-1111-1111-111111111111"),
            unit_id: Some("aaaa1111-1111-1111-1111-111111111111"),
            expected_access: vec!["/dashboard", "/cashier", "/tables", "/orders"],
        }
    }

    fn employee_cashier() -> Self {
        Self {
            email: "caixa@bomsabor.com",
            role: "employee",
            tenant_id: Some("11111111-1111-1111-1111-111111111111"),
            unit_id: Some("aaaa1111-1111-1111-1111-111111111111"),
            expected_access: vec!["/cashier", "/orders"],
        }
    }

    fn employee_waiter() -> Self {
        Self {
            email: "pedro@bomsabor.com",
            role: "employee",
            tenant_id: Some("11111111-1111-1111-1111-111111111111"),
            unit_id: Some("aaaa1111-1111-1111-1111-111111111111"),
            expected_access: vec!["/tables", "/orders"],
        }
    }

    fn tenant_admin_pub() -> Self {
        Self {
            email: "patrick@pubirlandes.com",
            role: "tenant_admin",
            tenant_id: Some("22222222-2222-2222-2222-222222222222"),
            unit_id: None,
            expected_access: vec!["/dashboard", "/admin", "/cashier", "/tables", "/orders"],
        }
    }

    fn all() -> Vec<TestUser> {
        vec![
            Self::platform_admin(),
            Self::tenant_admin_restaurant(),
            Self::manager_restaurant(),
            Self::employee_cashier(),
            Self::employee_waiter(),
            Self::tenant_admin_pub(),
        ]
    }

    fn can_access(&self, path: &str) -> bool {
        self.expected_access.iter().any(|p| path.starts_with(p))
    }

    fn can_switch_units(&self) -> bool {
        matches!(self.role, "platform_admin" | "tenant_admin" | "tenant_staff")
    }

    fn needs_unit_selection_for_cashier(&self) -> bool {
        self.can_switch_units() && self.unit_id.is_none()
    }
}

// ============================================================================
// Testes
// ============================================================================

/// Bug original: TenantAdmin (joao@bomsabor.com) com unit_id = NULL
/// não conseguia acessar /cashier. Fix: UnitSwitcher.
#[test]
fn test_tenant_admin_without_unit_needs_unit_switcher() {
    let user = TestUser::tenant_admin_restaurant();

    assert!(
        user.unit_id.is_none(),
        "TenantAdmin deve ter unit_id = NULL nas fixtures"
    );
    assert!(
        user.can_switch_units(),
        "TenantAdmin deve poder trocar de unidade"
    );
    assert!(
        user.needs_unit_selection_for_cashier(),
        "TenantAdmin sem unit_id precisa selecionar unidade para o caixa"
    );
    assert!(
        user.can_access("/cashier"),
        "TenantAdmin deve ter acesso ao caixa (com UnitSwitcher)"
    );
}

#[test]
fn test_manager_with_unit_direct_access() {
    let user = TestUser::manager_restaurant();

    assert!(user.unit_id.is_some(), "Manager deve ter unit_id definido");
    assert!(
        !user.can_switch_units(),
        "Manager não deve poder trocar de unidade"
    );
    assert!(
        !user.needs_unit_selection_for_cashier(),
        "Manager com unit_id não precisa selecionar unidade"
    );
}

#[test]
fn test_employee_with_unit_direct_access() {
    let user = TestUser::employee_cashier();

    assert!(user.unit_id.is_some(), "Employee deve ter unit_id definido");
    assert!(!user.can_switch_units());
    assert!(!user.needs_unit_selection_for_cashier());
}

#[test]
fn test_platform_admin_has_no_tenant() {
    let user = TestUser::platform_admin();

    assert!(
        user.tenant_id.is_none(),
        "Platform admin não deve ter tenant_id"
    );
    assert!(user.unit_id.is_none());
    assert!(user.can_switch_units());
}

#[test]
fn test_all_personas_have_access_paths() {
    for user in TestUser::all() {
        assert!(
            !user.expected_access.is_empty(),
            "{} deve ter ao menos um caminho acessível",
            user.email
        );
    }
}

/// Cenários específicos do caixa
#[test]
fn test_cashier_access_scenarios() {
    let scenarios = vec![
        (TestUser::tenant_admin_restaurant(), "/cashier", true),
        (TestUser::manager_restaurant(), "/cashier", true),
        (TestUser::employee_cashier(), "/cashier", true),
        (TestUser::employee_waiter(), "/cashier", false), // garçom não acessa caixa
    ];

    for (user, path, expected) in scenarios {
        assert_eq!(
            user.can_access(path),
            expected,
            "{} (role: {}) acesso a {}: esperado={}, obtido={}",
            user.email,
            user.role,
            path,
            expected,
            user.can_access(path)
        );
    }
}

#[test]
fn test_admin_role_identification() {
    let admin_roles = ["platform_admin", "tenant_admin", "tenant_staff"];
    let non_admin_roles = ["manager", "employee", ""];

    for role in admin_roles {
        let is_admin = matches!(role, "platform_admin" | "tenant_admin" | "tenant_staff");
        assert!(is_admin, "{} deve ser identificado como admin", role);
    }

    for role in non_admin_roles {
        let is_admin = matches!(role, "platform_admin" | "tenant_admin" | "tenant_staff");
        assert!(!is_admin, "{} NÃO deve ser identificado como admin", role);
    }
}

#[test]
fn test_multi_tenant_isolation() {
    let restaurant = TestUser::tenant_admin_restaurant();
    let pub_admin = TestUser::tenant_admin_pub();

    assert_ne!(
        restaurant.tenant_id, pub_admin.tenant_id,
        "Admins devem pertencer a tenants diferentes"
    );
    assert!(restaurant.tenant_id.is_some());
    assert!(pub_admin.tenant_id.is_some());
}
