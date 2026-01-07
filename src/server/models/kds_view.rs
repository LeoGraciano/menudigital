//! KDS View Models
//!
//! DTOs for Kitchen Display System (KDS) operations.
//! These models are optimized for display purposes and include
//! calculated fields like time status and color indices.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================================
// Enums
// ============================================================================

/// Time status for orders based on elapsed time
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeStatus {
    /// Within expected time (green)
    Ok,
    /// Approaching time limit (yellow)
    Warning,
    /// Exceeded time limit (red)
    Critical,
}

impl TimeStatus {
    /// Calculate time status based on elapsed minutes and thresholds
    pub fn from_elapsed(elapsed_minutes: i64, warning_minutes: i32, critical_minutes: i32) -> Self {
        if elapsed_minutes >= critical_minutes as i64 {
            TimeStatus::Critical
        } else if elapsed_minutes >= warning_minutes as i64 {
            TimeStatus::Warning
        } else {
            TimeStatus::Ok
        }
    }
}

// ============================================================================
// KDS Order Response (for Kitchen Panel)
// ============================================================================

/// Main response for KDS kitchen view
#[derive(Debug, Serialize)]
pub struct KdsOrdersResponse {
    pub orders: Vec<KdsOrderResponse>,
    pub summary: KdsOrdersSummary,
}

/// Summary of orders in KDS view
#[derive(Debug, Serialize)]
pub struct KdsOrdersSummary {
    pub total_confirmed: i64,
    pub total_preparing: i64,
    pub oldest_minutes: i64,
}

/// Individual order in KDS view
#[derive(Debug, Clone, Serialize)]
pub struct KdsOrderResponse {
    pub id: Uuid,
    pub order_number: i32,
    pub status: String,
    pub customer_reference: String,
    pub elapsed_minutes: i64,
    pub time_status: TimeStatus,
    pub notes: Option<String>,
    pub items: Vec<KdsOrderItemGroup>,
    pub created_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
}

/// Items grouped by menu_item for batch preparation view
#[derive(Debug, Clone, Serialize)]
pub struct KdsOrderItemGroup {
    pub menu_item_id: Uuid,
    pub menu_item_name: String,
    pub total_quantity: i32,
    pub color_index: u32,
    pub destination: String,
    pub items: Vec<KdsOrderItemDetail>,
}

/// Individual item detail within a group
#[derive(Debug, Clone, Serialize)]
pub struct KdsOrderItemDetail {
    pub id: Uuid,
    pub quantity: i32,
    pub notes: Option<String>,
    pub status: String,
}

// ============================================================================
// Expedition Response (for Cumim/Waiter Panel)
// ============================================================================

/// Response for expedition view (ready orders grouped by table)
#[derive(Debug, Serialize)]
pub struct ExpeditionResponse {
    pub groups: Vec<ExpeditionGroupResponse>,
    pub total_ready_orders: i64,
}

/// Orders grouped by table/customer for expedition
#[derive(Debug, Serialize)]
pub struct ExpeditionGroupResponse {
    pub table_number: Option<i32>,
    pub table_name: Option<String>,
    pub customer_reference: String,
    pub orders: Vec<ExpeditionOrderResponse>,
    pub oldest_ready_minutes: i64,
    pub total_items: i32,
}

/// Order in expedition view
#[derive(Debug, Serialize)]
pub struct ExpeditionOrderResponse {
    pub id: Uuid,
    pub order_number: i32,
    pub ready_since_minutes: i64,
    pub items_summary: String,
    pub ready_at: Option<DateTime<Utc>>,
}

// ============================================================================
// KDS Configuration
// ============================================================================

/// KDS time configuration with cascade info
#[derive(Debug, Clone, Serialize)]
pub struct KdsConfigResponse {
    pub warning_minutes: i32,
    pub critical_minutes: i32,
    pub source: ConfigSource,
}

/// Source of configuration values
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigSource {
    Unit,
    Tenant,
}

// ============================================================================
// Status Update Request
// ============================================================================

/// Request to update order status via KDS
#[derive(Debug, Deserialize)]
pub struct KdsUpdateOrderStatusRequest {
    pub status: String,
    /// Optional reason for status change (used for reversions)
    #[serde(default)]
    pub reason: Option<String>,
}

/// Request to update order item status via KDS
#[derive(Debug, Deserialize)]
pub struct KdsUpdateItemStatusRequest {
    pub status: String,
}

// ============================================================================
// Query Parameters
// ============================================================================

/// Query parameters for station orders
#[derive(Debug, Default, Deserialize)]
pub struct KdsStationOrdersQuery {
    /// Filter by order status (confirmed, preparing)
    #[serde(default)]
    pub status: Option<String>,
    /// Limit number of results
    #[serde(default)]
    pub limit: Option<i64>,
}

/// Query parameters for expedition orders
#[derive(Debug, Default, Deserialize)]
pub struct ExpeditionOrdersQuery {
    /// Filter by table ID
    #[serde(default)]
    pub table_id: Option<Uuid>,
    /// Limit number of results
    #[serde(default)]
    pub limit: Option<i64>,
}

// ============================================================================
// Database Row Types (for sqlx FromRow)
// ============================================================================

/// Raw order data from database for KDS view
#[derive(Debug, sqlx::FromRow)]
pub struct KdsOrderRow {
    pub id: Uuid,
    pub order_number: i32,
    pub status: String,
    pub notes: Option<String>,
    pub table_id: Option<Uuid>,
    pub table_number: Option<i32>,
    pub table_name: Option<String>,
    pub customer_name: Option<String>,
    pub created_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub ready_at: Option<DateTime<Utc>>,
}

/// Raw order item data from database for KDS view
#[derive(Debug, sqlx::FromRow)]
pub struct KdsOrderItemRow {
    pub id: Uuid,
    pub order_id: Uuid,
    pub menu_item_id: Uuid,
    pub menu_item_name: String,
    pub category_id: Option<Uuid>,
    pub quantity: i32,
    pub notes: Option<String>,
    pub status: String,
    pub destination: String,
}

/// KDS time configuration from database
#[derive(Debug, sqlx::FromRow)]
pub struct KdsTimeConfigRow {
    pub unit_warning: Option<i32>,
    pub unit_critical: Option<i32>,
    pub tenant_warning: i32,
    pub tenant_critical: i32,
}

impl KdsTimeConfigRow {
    /// Get effective config using cascade (unit > tenant)
    pub fn to_response(&self) -> KdsConfigResponse {
        if self.unit_warning.is_some() || self.unit_critical.is_some() {
            KdsConfigResponse {
                warning_minutes: self.unit_warning.unwrap_or(self.tenant_warning),
                critical_minutes: self.unit_critical.unwrap_or(self.tenant_critical),
                source: ConfigSource::Unit,
            }
        } else {
            KdsConfigResponse {
                warning_minutes: self.tenant_warning,
                critical_minutes: self.tenant_critical,
                source: ConfigSource::Tenant,
            }
        }
    }
}

// ============================================================================
// WebSocket Events
// ============================================================================

/// Events sent from server to KDS clients
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "payload")]
#[serde(rename_all = "snake_case")]
pub enum KdsServerEvent {
    /// New order confirmed and ready for preparation
    OrderNew(KdsOrderResponse),
    /// Order status changed
    OrderStatusChanged {
        order_id: Uuid,
        old_status: String,
        new_status: String,
    },
    /// Order cancelled
    OrderCancelled {
        order_id: Uuid,
        reason: Option<String>,
    },
    /// Individual item status changed
    ItemStatusChanged {
        order_id: Uuid,
        item_id: Uuid,
        new_status: String,
    },
    /// KDS configuration updated
    ConfigUpdated(KdsConfigResponse),
}

/// Events received from KDS clients
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", content = "payload")]
#[serde(rename_all = "snake_case")]
pub enum KdsClientEvent {
    /// Start preparing an order
    OrderStartPrep { order_id: Uuid },
    /// Mark order as ready
    OrderMarkReady { order_id: Uuid },
    /// Revert order back to preparing (from ready)
    OrderBackToPrep { order_id: Uuid, reason: Option<String> },
    /// Mark order as delivered
    OrderDelivered { order_id: Uuid },
    /// Mark individual item as ready
    ItemMarkReady { item_id: Uuid },
}

// ============================================================================
// Helpers
// ============================================================================

/// Calculate color index from menu_item_id for consistent coloring
pub fn calculate_color_index(menu_item_id: Uuid, palette_size: u32) -> u32 {
    // Use simple hash of UUID bytes to get consistent color
    let bytes = menu_item_id.as_bytes();
    let hash: u32 = bytes.iter().fold(0u32, |acc, &b| acc.wrapping_add(b as u32));
    hash % palette_size
}

/// Format customer reference from table and customer name
pub fn format_customer_reference(
    table_number: Option<i32>,
    table_name: Option<&str>,
    customer_name: Option<&str>,
) -> String {
    let table_part = match (table_number, table_name) {
        (Some(num), Some(name)) if !name.is_empty() => format!("{} ({})", name, num),
        (Some(num), _) => format!("Mesa {}", num),
        (None, Some(name)) if !name.is_empty() => name.to_string(),
        _ => "Sem mesa".to_string(),
    };

    match customer_name {
        Some(name) if !name.is_empty() => format!("{} - {}", table_part, name),
        _ => table_part,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_time_status_from_elapsed() {
        assert_eq!(TimeStatus::from_elapsed(5, 15, 25), TimeStatus::Ok);
        assert_eq!(TimeStatus::from_elapsed(15, 15, 25), TimeStatus::Warning);
        assert_eq!(TimeStatus::from_elapsed(20, 15, 25), TimeStatus::Warning);
        assert_eq!(TimeStatus::from_elapsed(25, 15, 25), TimeStatus::Critical);
        assert_eq!(TimeStatus::from_elapsed(30, 15, 25), TimeStatus::Critical);
    }

    #[test]
    fn test_color_index_consistency() {
        let id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap();
        let index1 = calculate_color_index(id, 10);
        let index2 = calculate_color_index(id, 10);
        assert_eq!(index1, index2);
    }

    #[test]
    fn test_customer_reference_formatting() {
        assert_eq!(
            format_customer_reference(Some(5), None, Some("João")),
            "Mesa 5 - João"
        );
        assert_eq!(
            format_customer_reference(Some(5), Some("VIP"), Some("João")),
            "VIP (5) - João"
        );
        assert_eq!(
            format_customer_reference(Some(5), None, None),
            "Mesa 5"
        );
        assert_eq!(
            format_customer_reference(None, None, Some("João")),
            "Sem mesa - João"
        );
    }

    #[test]
    fn test_kds_config_cascade() {
        // Unit config takes priority
        let config_with_unit = KdsTimeConfigRow {
            unit_warning: Some(10),
            unit_critical: Some(20),
            tenant_warning: 15,
            tenant_critical: 25,
        };
        let response = config_with_unit.to_response();
        assert_eq!(response.warning_minutes, 10);
        assert_eq!(response.critical_minutes, 20);
        assert_eq!(response.source, ConfigSource::Unit);

        // Fallback to tenant when unit is null
        let config_without_unit = KdsTimeConfigRow {
            unit_warning: None,
            unit_critical: None,
            tenant_warning: 15,
            tenant_critical: 25,
        };
        let response = config_without_unit.to_response();
        assert_eq!(response.warning_minutes, 15);
        assert_eq!(response.critical_minutes, 25);
        assert_eq!(response.source, ConfigSource::Tenant);
    }
}
