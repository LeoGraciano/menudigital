//! Customer Session Model
//!
//! Represents sessions for customers who scanned a QR code.
//!
//! IMPORTANT: The session follows the CUSTOMER, not the table!
//! A customer can change tables and the session follows them.
//!
//! Used for:
//! - Linking customer to their orders and tab
//! - Security validation (geolocation, IP, rate limiting)
//! - Table change tracking

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Geolocation data captured when customer scans QR
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Geolocation {
    pub lat: f64,
    pub long: f64,
    pub accuracy: Option<f64>,
    pub timestamp: DateTime<Utc>,
}

/// Customer session entity
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerSession {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,

    /// Table where customer first scanned QR (historical reference)
    pub initial_table_id: Uuid,
    /// Current table (may change if customer moves)
    pub current_table_id: Uuid,

    /// Table session linking orders and tab
    pub table_session_id: Uuid,

    /// SHA-256 hash of the customer token
    pub token_hash: String,

    /// Client IP address
    pub ip_address: Option<String>,
    /// User agent string
    pub user_agent: Option<String>,
    /// Device fingerprint hash
    pub device_fingerprint: Option<String>,
    /// Geolocation captured when scanning QR
    pub initial_geolocation: Option<serde_json::Value>,

    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub last_activity_at: DateTime<Utc>,

    /// Rate limiting: number of orders placed
    pub orders_count: i32,
    /// Last order timestamp for rate limiting
    pub last_order_at: Option<DateTime<Utc>>,

    /// Whether session is still active
    pub is_active: bool,
}

impl CustomerSession {
    /// Check if session is still valid
    pub fn is_valid(&self) -> bool {
        self.is_active && self.expires_at > Utc::now()
    }

    /// Check if session is expired
    pub fn is_expired(&self) -> bool {
        self.expires_at <= Utc::now()
    }

    /// Get geolocation as struct
    pub fn get_geolocation(&self) -> Option<Geolocation> {
        self.initial_geolocation
            .as_ref()
            .and_then(|v| serde_json::from_value(v.clone()).ok())
    }

    /// Check if customer has moved tables
    pub fn has_changed_table(&self) -> bool {
        self.initial_table_id != self.current_table_id
    }
}

/// Request to create a new customer session
#[derive(Debug, Deserialize)]
pub struct CreateCustomerSessionRequest {
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    pub table_id: Uuid,
    pub table_session_id: Uuid,
    pub token_hash: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub device_fingerprint: Option<String>,
    pub geolocation: Option<Geolocation>,
    pub expires_at: DateTime<Utc>,
}

/// Request to update customer's current table
#[derive(Debug, Deserialize)]
pub struct UpdateCustomerTableRequest {
    pub new_table_id: Uuid,
}

/// Request to increment order count (rate limiting)
#[derive(Debug, Deserialize)]
pub struct IncrementOrderCountRequest {
    pub session_id: Uuid,
}

/// Response for customer session info
#[derive(Debug, Serialize)]
pub struct CustomerSessionResponse {
    pub id: Uuid,
    pub unit_id: Uuid,
    pub initial_table_id: Uuid,
    pub current_table_id: Uuid,
    pub table_session_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub orders_count: i32,
    pub has_changed_table: bool,
    pub is_valid: bool,
}

impl CustomerSession {
    pub fn into_response(self) -> CustomerSessionResponse {
        CustomerSessionResponse {
            id: self.id,
            unit_id: self.unit_id,
            initial_table_id: self.initial_table_id,
            current_table_id: self.current_table_id,
            table_session_id: self.table_session_id,
            created_at: self.created_at,
            expires_at: self.expires_at,
            orders_count: self.orders_count,
            has_changed_table: self.initial_table_id != self.current_table_id,
            is_valid: self.is_active && self.expires_at > Utc::now(),
        }
    }
}
