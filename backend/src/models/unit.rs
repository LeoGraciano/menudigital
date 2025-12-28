//! Unit Model
//!
//! Represents a physical location (branch/store) of a tenant.
//! Each tenant can have multiple units.
//!
//! Examples:
//! - Restaurant with multiple locations
//! - Pub chain with different branches

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Unit entity representing a physical location
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Unit {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub full_address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub zip_code: Option<String>,
    pub phone: Option<String>,
    pub operating_hours: Option<serde_json::Value>,
    pub settings: Option<serde_json::Value>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Request to create a new unit
#[derive(Debug, Deserialize)]
pub struct CreateUnitRequest {
    pub name: String,
    pub full_address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub zip_code: Option<String>,
    pub phone: Option<String>,
    pub operating_hours: Option<serde_json::Value>,
}

/// Request to update a unit
#[derive(Debug, Deserialize)]
pub struct UpdateUnitRequest {
    pub name: String,
    pub full_address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub zip_code: Option<String>,
    pub phone: Option<String>,
    pub operating_hours: Option<serde_json::Value>,
    pub settings: Option<serde_json::Value>,
}

/// Request to update unit status
#[derive(Debug, Deserialize)]
pub struct UpdateUnitStatusRequest {
    pub is_active: bool,
}

/// Public response for unit data
#[derive(Debug, Serialize)]
pub struct UnitResponse {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub full_address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub zip_code: Option<String>,
    pub phone: Option<String>,
    pub operating_hours: Option<serde_json::Value>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

impl From<Unit> for UnitResponse {
    fn from(unit: Unit) -> Self {
        Self {
            id: unit.id,
            tenant_id: unit.tenant_id,
            name: unit.name,
            full_address: unit.full_address,
            city: unit.city,
            state: unit.state,
            zip_code: unit.zip_code,
            phone: unit.phone,
            operating_hours: unit.operating_hours,
            is_active: unit.is_active,
            created_at: unit.created_at,
        }
    }
}

/// Detailed response including settings (for admins)
#[derive(Debug, Serialize)]
pub struct UnitDetailResponse {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub full_address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub zip_code: Option<String>,
    pub phone: Option<String>,
    pub operating_hours: Option<serde_json::Value>,
    pub settings: Option<serde_json::Value>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Unit> for UnitDetailResponse {
    fn from(unit: Unit) -> Self {
        Self {
            id: unit.id,
            tenant_id: unit.tenant_id,
            name: unit.name,
            full_address: unit.full_address,
            city: unit.city,
            state: unit.state,
            zip_code: unit.zip_code,
            phone: unit.phone,
            operating_hours: unit.operating_hours,
            settings: unit.settings,
            is_active: unit.is_active,
            created_at: unit.created_at,
            updated_at: unit.updated_at,
        }
    }
}

/// Operating hours structure for a day
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DayHours {
    pub open: String,  // HH:MM format
    pub close: String, // HH:MM format
    pub is_closed: bool,
}

/// Weekly operating hours
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperatingHours {
    pub monday: Option<DayHours>,
    pub tuesday: Option<DayHours>,
    pub wednesday: Option<DayHours>,
    pub thursday: Option<DayHours>,
    pub friday: Option<DayHours>,
    pub saturday: Option<DayHours>,
    pub sunday: Option<DayHours>,
}
