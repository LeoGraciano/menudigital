//! User Persona Model
//!
//! Represents the association between users and personas.
//! Employees can have multiple personas (e.g., waiter + cashier).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// User Persona association entity
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct UserPersona {
    pub id: Uuid,
    pub user_id: Uuid,
    pub persona_id: Uuid,
    pub created_at: DateTime<Utc>,
}

/// Request to assign personas to a user
#[derive(Debug, Deserialize)]
pub struct AssignPersonasRequest {
    pub persona_ids: Vec<Uuid>,
}

/// User with personas joined
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct UserWithPersona {
    // User fields
    pub id: Uuid,
    pub tenant_id: Option<Uuid>,
    pub unit_id: Option<Uuid>,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub role: String,
    pub avatar_url: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    // Persona fields (nullable for LEFT JOIN)
    pub persona_id: Option<Uuid>,
    pub persona_name: Option<String>,
    pub persona_display_name: Option<String>,
}
