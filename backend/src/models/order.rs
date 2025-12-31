//! Order (Pedido) Model
//!
//! Orders represent customer requests for menu items within a Tab.
//! They track the preparation and delivery status of each request.
//!
//! Flow: pending -> confirmed -> preparing -> ready -> delivered
//!       (can be cancelled at pending/confirmed/preparing stages)

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ============================================================================
// Enums
// ============================================================================

/// Order status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Pending,
    Confirmed,
    Preparing,
    Ready,
    Delivered,
    Cancelled,
    Rejected,
}

impl std::fmt::Display for OrderStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrderStatus::Pending => write!(f, "pending"),
            OrderStatus::Confirmed => write!(f, "confirmed"),
            OrderStatus::Preparing => write!(f, "preparing"),
            OrderStatus::Ready => write!(f, "ready"),
            OrderStatus::Delivered => write!(f, "delivered"),
            OrderStatus::Cancelled => write!(f, "cancelled"),
            OrderStatus::Rejected => write!(f, "rejected"),
        }
    }
}

impl std::str::FromStr for OrderStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "pending" => Ok(OrderStatus::Pending),
            "confirmed" => Ok(OrderStatus::Confirmed),
            "preparing" => Ok(OrderStatus::Preparing),
            "ready" => Ok(OrderStatus::Ready),
            "delivered" => Ok(OrderStatus::Delivered),
            "cancelled" => Ok(OrderStatus::Cancelled),
            "rejected" => Ok(OrderStatus::Rejected),
            _ => Err(format!("Invalid order status: {}", s)),
        }
    }
}

impl OrderStatus {
    /// Check if status transition is valid
    pub fn can_transition_to(&self, to: OrderStatus) -> bool {
        match (self, to) {
            // From pending
            (OrderStatus::Pending, OrderStatus::Confirmed) => true,
            (OrderStatus::Pending, OrderStatus::Cancelled) => true,
            (OrderStatus::Pending, OrderStatus::Rejected) => true,
            // From confirmed
            (OrderStatus::Confirmed, OrderStatus::Preparing) => true,
            (OrderStatus::Confirmed, OrderStatus::Cancelled) => true,
            // From preparing
            (OrderStatus::Preparing, OrderStatus::Ready) => true,
            (OrderStatus::Preparing, OrderStatus::Cancelled) => true,
            // From ready
            (OrderStatus::Ready, OrderStatus::Delivered) => true,
            // Reversion: allow kitchen to revert ready back to preparing (accidental advance)
            (OrderStatus::Ready, OrderStatus::Preparing) => true,
            // Terminal states - no transitions allowed
            (OrderStatus::Delivered, _) => false,
            (OrderStatus::Cancelled, _) => false,
            (OrderStatus::Rejected, _) => false,
            // All other transitions are invalid
            _ => false,
        }
    }
}

/// Order destination (where it should be prepared)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "varchar", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum OrderDestination {
    Kitchen,
    Bar,
    Both,
}

impl std::fmt::Display for OrderDestination {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrderDestination::Kitchen => write!(f, "kitchen"),
            OrderDestination::Bar => write!(f, "bar"),
            OrderDestination::Both => write!(f, "both"),
        }
    }
}

impl std::str::FromStr for OrderDestination {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "kitchen" => Some(OrderDestination::Kitchen),
            "bar" => Some(OrderDestination::Bar),
            "both" => Some(OrderDestination::Both),
            _ => None,
        }
        .ok_or_else(|| format!("Invalid order destination: {}", s))
    }
}

impl Default for OrderDestination {
    fn default() -> Self {
        OrderDestination::Kitchen
    }
}

// ============================================================================
// Entities
// ============================================================================

/// Order entity from database
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Order {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    pub table_id: Option<Uuid>,
    pub tab_id: Option<Uuid>,
    pub area_id: Option<Uuid>,
    pub order_number: i32,
    pub customer_name: Option<String>,
    pub customer_phone: Option<String>,
    pub status: String,
    pub subtotal: Decimal,
    pub discount: Decimal,
    pub service_fee: Decimal,
    pub total: Decimal,
    pub notes: Option<String>,
    pub cancellation_reason: Option<String>,
    pub estimated_time_minutes: Option<i32>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub prep_started_at: Option<DateTime<Utc>>,
    pub ready_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub attendant_id: Option<Uuid>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

// ============================================================================
// Request DTOs
// ============================================================================

/// Item input for creating an order
#[derive(Debug, Deserialize)]
pub struct CreateOrderItemInput {
    pub menu_item_id: Uuid,
    pub quantity: i32,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub customizations: Option<Vec<OrderItemCustomizationInput>>,
}

/// Customization input for order item
#[derive(Debug, Deserialize)]
pub struct OrderItemCustomizationInput {
    pub customization_option_id: Uuid,
}

/// Create order request
#[derive(Debug, Deserialize)]
pub struct CreateOrderRequest {
    pub items: Vec<CreateOrderItemInput>,
    #[serde(default)]
    pub customer_name: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
}

/// Update order status request
#[derive(Debug, Deserialize)]
pub struct UpdateOrderStatusRequest {
    pub status: String,
}

/// Cancel order request
#[derive(Debug, Deserialize)]
pub struct CancelOrderRequest {
    #[serde(default)]
    pub reason: Option<String>,
}

// ============================================================================
// Response DTOs
// ============================================================================

/// Order response
#[derive(Debug, Serialize)]
pub struct OrderResponse {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    pub tab_id: Option<Uuid>,
    pub table_id: Option<Uuid>,
    pub order_number: i32,
    pub status: String,
    pub customer_name: Option<String>,
    pub attendant_id: Option<Uuid>,
    pub notes: Option<String>,
    pub subtotal: Decimal,
    pub discount: Decimal,
    pub service_fee: Decimal,
    pub total: Decimal,
    pub estimated_time_minutes: Option<i32>,
    pub created_at: Option<DateTime<Utc>>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub prep_started_at: Option<DateTime<Utc>>,
    pub ready_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancellation_reason: Option<String>,
}

impl From<Order> for OrderResponse {
    fn from(order: Order) -> Self {
        OrderResponse {
            id: order.id,
            tenant_id: order.tenant_id,
            unit_id: order.unit_id,
            tab_id: order.tab_id,
            table_id: order.table_id,
            order_number: order.order_number,
            status: order.status,
            customer_name: order.customer_name,
            attendant_id: order.attendant_id,
            notes: order.notes,
            subtotal: order.subtotal,
            discount: order.discount,
            service_fee: order.service_fee,
            total: order.total,
            estimated_time_minutes: order.estimated_time_minutes,
            created_at: order.created_at,
            confirmed_at: order.confirmed_at,
            prep_started_at: order.prep_started_at,
            ready_at: order.ready_at,
            delivered_at: order.delivered_at,
            cancellation_reason: order.cancellation_reason,
        }
    }
}

/// Order with items response
#[derive(Debug, Serialize)]
pub struct OrderWithItemsResponse {
    #[serde(flatten)]
    pub order: OrderResponse,
    pub items: Vec<super::order_item::OrderItemResponse>,
}

/// Order list item (summary for lists)
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct OrderListItem {
    pub id: Uuid,
    pub order_number: i32,
    pub status: String,
    pub items_count: i64,
    pub subtotal: Decimal,
    pub total: Decimal,
    pub customer_name: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
}

/// Order list response with pagination
#[derive(Debug, Serialize)]
pub struct OrderListResponse {
    pub orders: Vec<OrderListItem>,
    pub pagination: OrderPagination,
}

#[derive(Debug, Serialize)]
pub struct OrderPagination {
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

// ============================================================================
// Query Filters
// ============================================================================

/// Filter for listing orders
#[derive(Debug, Default, Clone, Deserialize)]
pub struct OrderFilter {
    pub status: Option<String>,
    pub destination: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}
