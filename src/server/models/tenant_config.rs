use serde::{Deserialize, Serialize};

/// Default system roles (internal identifiers - never change)
pub const SYSTEM_ROLES: [&str; 7] = [
    "super_admin",
    "tenant_admin",
    "manager",
    "waiter",
    "kitchen",
    "cashier",
    "reception",
];

/// Role configuration - how tenant wants to call each role
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleConfig {
    pub system_role: String,     // Internal identifier (never changes)
    pub display_name_pt: String, // Display name in Portuguese
    pub display_name_en: String, // Display name in English
    pub is_enabled: bool,        // If this role is used by tenant
}

/// Default role configurations
impl RoleConfig {
    pub fn defaults() -> Vec<RoleConfig> {
        vec![
            RoleConfig {
                system_role: "tenant_admin".to_string(),
                display_name_pt: "Administrador".to_string(),
                display_name_en: "Administrator".to_string(),
                is_enabled: true,
            },
            RoleConfig {
                system_role: "manager".to_string(),
                display_name_pt: "Gerente".to_string(),
                display_name_en: "Manager".to_string(),
                is_enabled: true,
            },
            RoleConfig {
                system_role: "waiter".to_string(),
                display_name_pt: "Garçom".to_string(),
                display_name_en: "Waiter".to_string(),
                is_enabled: true,
            },
            RoleConfig {
                system_role: "kitchen".to_string(),
                display_name_pt: "Cozinha".to_string(),
                display_name_en: "Kitchen".to_string(),
                is_enabled: true,
            },
            RoleConfig {
                system_role: "cashier".to_string(),
                display_name_pt: "Caixa".to_string(),
                display_name_en: "Cashier".to_string(),
                is_enabled: true,
            },
            RoleConfig {
                system_role: "reception".to_string(),
                display_name_pt: "Recepção".to_string(),
                display_name_en: "Reception".to_string(),
                is_enabled: true,
            },
        ]
    }
}

/// Order status configuration - how tenant wants to call each status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderStatusConfig {
    pub system_status: String,
    pub display_name_pt: String,
    pub display_name_en: String,
    pub color: String, // Hex color for UI
}

impl OrderStatusConfig {
    pub fn defaults() -> Vec<OrderStatusConfig> {
        vec![
            OrderStatusConfig {
                system_status: "pending".to_string(),
                display_name_pt: "Pendente".to_string(),
                display_name_en: "Pending".to_string(),
                color: "#FFA500".to_string(),
            },
            OrderStatusConfig {
                system_status: "confirmed".to_string(),
                display_name_pt: "Confirmado".to_string(),
                display_name_en: "Confirmed".to_string(),
                color: "#3B82F6".to_string(),
            },
            OrderStatusConfig {
                system_status: "preparing".to_string(),
                display_name_pt: "Preparando".to_string(),
                display_name_en: "Preparing".to_string(),
                color: "#8B5CF6".to_string(),
            },
            OrderStatusConfig {
                system_status: "ready".to_string(),
                display_name_pt: "Pronto".to_string(),
                display_name_en: "Ready".to_string(),
                color: "#10B981".to_string(),
            },
            OrderStatusConfig {
                system_status: "delivered".to_string(),
                display_name_pt: "Entregue".to_string(),
                display_name_en: "Delivered".to_string(),
                color: "#059669".to_string(),
            },
            OrderStatusConfig {
                system_status: "cancelled".to_string(),
                display_name_pt: "Cancelado".to_string(),
                display_name_en: "Cancelled".to_string(),
                color: "#EF4444".to_string(),
            },
        ]
    }
}

/// Complete tenant settings/configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TenantSettings {
    // Role customization
    #[serde(default = "RoleConfig::defaults")]
    pub roles: Vec<RoleConfig>,

    // Order status customization
    #[serde(default = "OrderStatusConfig::defaults")]
    pub order_statuses: Vec<OrderStatusConfig>,

    // Service fee settings
    #[serde(default)]
    pub service_fee_enabled: bool,
    #[serde(default = "default_service_fee")]
    pub service_fee_percentage: f64,

    // Minimum consumption (for tabs)
    #[serde(default)]
    pub minimum_consumption_enabled: bool,
    #[serde(default)]
    pub minimum_consumption_value: f64,

    // Photo requirement for tabs
    #[serde(default = "default_true")]
    pub require_photo_for_tab: bool,

    // Order settings
    #[serde(default = "default_true")]
    pub allow_order_notes: bool,
    #[serde(default = "default_max_items")]
    pub max_items_per_order: i32,

    // Notification settings
    #[serde(default)]
    pub notify_on_new_order: bool,
    #[serde(default)]
    pub notify_on_order_ready: bool,

    // Theme customization
    #[serde(default = "default_primary_color")]
    pub primary_color: String,
    #[serde(default = "default_secondary_color")]
    pub secondary_color: String,
}

fn default_service_fee() -> f64 {
    10.0
}

fn default_true() -> bool {
    true
}

fn default_max_items() -> i32 {
    50
}

fn default_primary_color() -> String {
    "#3B82F6".to_string()
}

fn default_secondary_color() -> String {
    "#10B981".to_string()
}

impl TenantSettings {
    pub fn new() -> Self {
        Self {
            roles: RoleConfig::defaults(),
            order_statuses: OrderStatusConfig::defaults(),
            service_fee_enabled: false,
            service_fee_percentage: 10.0,
            minimum_consumption_enabled: false,
            minimum_consumption_value: 0.0,
            require_photo_for_tab: true,
            allow_order_notes: true,
            max_items_per_order: 50,
            notify_on_new_order: true,
            notify_on_order_ready: true,
            primary_color: "#3B82F6".to_string(),
            secondary_color: "#10B981".to_string(),
        }
    }

    /// Get display name for a role in specific language
    pub fn get_role_display_name(&self, system_role: &str, lang: &str) -> Option<String> {
        self.roles
            .iter()
            .find(|r| r.system_role == system_role)
            .map(|r| {
                if lang == "en" {
                    r.display_name_en.clone()
                } else {
                    r.display_name_pt.clone()
                }
            })
    }

    /// Get display name for order status in specific language
    pub fn get_status_display_name(&self, system_status: &str, lang: &str) -> Option<String> {
        self.order_statuses
            .iter()
            .find(|s| s.system_status == system_status)
            .map(|s| {
                if lang == "en" {
                    s.display_name_en.clone()
                } else {
                    s.display_name_pt.clone()
                }
            })
    }

    /// Check if a role is enabled for this tenant
    pub fn is_role_enabled(&self, system_role: &str) -> bool {
        self.roles
            .iter()
            .find(|r| r.system_role == system_role)
            .map(|r| r.is_enabled)
            .unwrap_or(false)
    }
}
