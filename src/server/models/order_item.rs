//! Order Item Model
//!
//! OrderItems represent individual menu items within an Order.
//! Each item tracks quantity, price at time of order, and preparation status.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ============================================================================
// Enums
// ============================================================================

/// Order item status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum OrderItemStatus {
    Pending,
    Preparing,
    Ready,
    Delivered,
    Cancelled,
}

impl std::fmt::Display for OrderItemStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrderItemStatus::Pending => write!(f, "pending"),
            OrderItemStatus::Preparing => write!(f, "preparing"),
            OrderItemStatus::Ready => write!(f, "ready"),
            OrderItemStatus::Delivered => write!(f, "delivered"),
            OrderItemStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

impl std::str::FromStr for OrderItemStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "pending" => Ok(OrderItemStatus::Pending),
            "preparing" => Ok(OrderItemStatus::Preparing),
            "ready" => Ok(OrderItemStatus::Ready),
            "delivered" => Ok(OrderItemStatus::Delivered),
            "cancelled" => Ok(OrderItemStatus::Cancelled),
            _ => Err(format!("Invalid order item status: {}", s)),
        }
    }
}

/// Item destination (kitchen or bar)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "varchar", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum ItemDestination {
    Kitchen,
    Bar,
}

impl std::fmt::Display for ItemDestination {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ItemDestination::Kitchen => write!(f, "kitchen"),
            ItemDestination::Bar => write!(f, "bar"),
        }
    }
}

impl std::str::FromStr for ItemDestination {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "kitchen" => Ok(ItemDestination::Kitchen),
            "bar" => Ok(ItemDestination::Bar),
            _ => Err(format!("Invalid item destination: {}", s)),
        }
    }
}

impl Default for ItemDestination {
    fn default() -> Self {
        ItemDestination::Kitchen
    }
}

// ============================================================================
// Entities
// ============================================================================

/// Order item entity from database
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct OrderItem {
    pub id: Uuid,
    pub order_id: Uuid,
    pub menu_item_id: Uuid,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub total_price: Decimal,
    pub notes: Option<String>,
    pub status: String,
    pub destination: String,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// Order item customization entity
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct OrderItemCustomization {
    pub id: Uuid,
    pub order_item_id: Uuid,
    pub customization_option_id: Uuid,
    pub option_name: String,
    pub additional_price: Decimal,
    pub created_at: Option<DateTime<Utc>>,
}

// ============================================================================
// Request DTOs
// ============================================================================

/// Update order item request
#[derive(Debug, Deserialize)]
pub struct UpdateOrderItemRequest {
    #[serde(default)]
    pub quantity: Option<i32>,
    #[serde(default)]
    pub notes: Option<String>,
}

/// Cancel order item request
#[derive(Debug, Deserialize)]
pub struct CancelOrderItemRequest {
    #[serde(default)]
    pub reason: Option<String>,
}

// ============================================================================
// Response DTOs
// ============================================================================

/// Order item response
#[derive(Debug, Serialize)]
pub struct OrderItemResponse {
    pub id: Uuid,
    pub order_id: Uuid,
    pub menu_item_id: Uuid,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub total_price: Decimal,
    pub notes: Option<String>,
    pub status: String,
    pub destination: String,
    pub created_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub menu_item: Option<OrderItemMenuItemInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customizations: Option<Vec<OrderItemCustomizationResponse>>,
}

/// Menu item info embedded in order item response
#[derive(Debug, Serialize)]
pub struct OrderItemMenuItemInfo {
    pub id: Uuid,
    pub name: String,
    pub price: Decimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
}

impl From<OrderItem> for OrderItemResponse {
    fn from(item: OrderItem) -> Self {
        OrderItemResponse {
            id: item.id,
            order_id: item.order_id,
            menu_item_id: item.menu_item_id,
            quantity: item.quantity,
            unit_price: item.unit_price,
            total_price: item.total_price,
            notes: item.notes,
            status: item.status,
            destination: item.destination,
            created_at: item.created_at,
            menu_item: None,
            customizations: None,
        }
    }
}

/// Customization response
#[derive(Debug, Serialize)]
pub struct OrderItemCustomizationResponse {
    pub id: Uuid,
    pub customization_option_id: Uuid,
    pub option_name: String,
    pub additional_price: Decimal,
}

impl From<OrderItemCustomization> for OrderItemCustomizationResponse {
    fn from(c: OrderItemCustomization) -> Self {
        OrderItemCustomizationResponse {
            id: c.id,
            customization_option_id: c.customization_option_id,
            option_name: c.option_name,
            additional_price: c.additional_price,
        }
    }
}

/// Order item with menu item details (for queries with JOIN)
#[derive(Debug, Clone, FromRow)]
pub struct OrderItemWithMenuItem {
    // OrderItem fields
    pub id: Uuid,
    pub order_id: Uuid,
    pub menu_item_id: Uuid,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub total_price: Decimal,
    pub notes: Option<String>,
    pub status: String,
    pub destination: String,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    // MenuItem fields
    pub menu_item_name: String,
    pub menu_item_price: Decimal,
    pub menu_item_category: Option<String>,
}

impl OrderItemWithMenuItem {
    pub fn to_response(
        self,
        customizations: Option<Vec<OrderItemCustomizationResponse>>,
    ) -> OrderItemResponse {
        OrderItemResponse {
            id: self.id,
            order_id: self.order_id,
            menu_item_id: self.menu_item_id,
            quantity: self.quantity,
            unit_price: self.unit_price,
            total_price: self.total_price,
            notes: self.notes,
            status: self.status,
            destination: self.destination,
            created_at: self.created_at,
            menu_item: Some(OrderItemMenuItemInfo {
                id: self.menu_item_id,
                name: self.menu_item_name,
                price: self.menu_item_price,
                category: self.menu_item_category,
            }),
            customizations,
        }
    }
}
