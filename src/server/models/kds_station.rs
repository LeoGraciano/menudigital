//! KDS Station models and DTOs
//!
//! KDS (Kitchen Display System) stations display orders for kitchen/bar staff.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// KDS Station type
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum KdsStationType {
    Kitchen,
    Bar,
    Expedition,
    General,
}

impl std::fmt::Display for KdsStationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            KdsStationType::Kitchen => write!(f, "kitchen"),
            KdsStationType::Bar => write!(f, "bar"),
            KdsStationType::Expedition => write!(f, "expedition"),
            KdsStationType::General => write!(f, "general"),
        }
    }
}

/// KDS Station entity
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct KdsStation {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    pub name: String,
    #[sqlx(rename = "type")]
    pub station_type: String,
    pub category_filter: Option<Vec<Uuid>>,
    pub warning_minutes: Option<i32>,
    pub critical_minutes: Option<i32>,
    pub is_active: Option<bool>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// Request to create a KDS station
#[derive(Debug, Deserialize)]
pub struct CreateKdsStationRequest {
    pub unit_id: Uuid,
    pub name: String,
    #[serde(rename = "type")]
    pub station_type: KdsStationType,
    #[serde(default)]
    pub category_filter: Option<Vec<Uuid>>,
    #[serde(default = "default_warning_minutes")]
    pub warning_minutes: i32,
    #[serde(default = "default_critical_minutes")]
    pub critical_minutes: i32,
}

fn default_warning_minutes() -> i32 {
    15
}

fn default_critical_minutes() -> i32 {
    25
}

/// Request to update a KDS station
#[derive(Debug, Deserialize)]
pub struct UpdateKdsStationRequest {
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub station_type: Option<KdsStationType>,
    pub category_filter: Option<Vec<Uuid>>,
    pub warning_minutes: Option<i32>,
    pub critical_minutes: Option<i32>,
    pub is_active: Option<bool>,
}

/// KDS Station response DTO
#[derive(Debug, Serialize)]
pub struct KdsStationResponse {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    pub name: String,
    #[serde(rename = "type")]
    pub station_type: String,
    pub category_filter: Vec<Uuid>,
    pub warning_minutes: i32,
    pub critical_minutes: i32,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<KdsStation> for KdsStationResponse {
    fn from(station: KdsStation) -> Self {
        Self {
            id: station.id,
            tenant_id: station.tenant_id,
            unit_id: station.unit_id,
            name: station.name,
            station_type: station.station_type,
            category_filter: station.category_filter.unwrap_or_default(),
            warning_minutes: station.warning_minutes.unwrap_or(15),
            critical_minutes: station.critical_minutes.unwrap_or(25),
            is_active: station.is_active.unwrap_or(true),
            created_at: station.created_at.unwrap_or_else(Utc::now),
            updated_at: station.updated_at.unwrap_or_else(Utc::now),
        }
    }
}

/// List response for KDS stations
#[derive(Debug, Serialize)]
pub struct KdsStationListResponse {
    pub stations: Vec<KdsStationResponse>,
    pub total: i64,
}

/// Query parameters for listing KDS stations
#[derive(Debug, Deserialize, Default)]
pub struct KdsStationQuery {
    pub unit_id: Option<Uuid>,
    #[serde(rename = "type")]
    pub station_type: Option<String>,
    pub is_active: Option<bool>,
}
