//! User Invite Model
//!
//! Represents invitations to join the system.
//! Users can only be created through invites (except super_admin via console).

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Default invite expiration in days
pub const INVITE_EXPIRATION_DAYS: i64 = 7;

/// User Invite entity
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct UserInvite {
    pub id: Uuid,
    pub tenant_id: Option<Uuid>,
    pub email: String,
    pub role: String,
    pub unit_id: Option<Uuid>,
    pub persona_ids: Option<Vec<Uuid>>,
    pub invited_by: Uuid,
    #[serde(skip_serializing)]
    pub token: String,
    pub expires_at: DateTime<Utc>,
    pub accepted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl UserInvite {
    /// Check if invite is expired
    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }

    /// Check if invite is already accepted
    pub fn is_accepted(&self) -> bool {
        self.accepted_at.is_some()
    }

    /// Check if invite is valid (not expired and not accepted)
    pub fn is_valid(&self) -> bool {
        !self.is_expired() && !self.is_accepted()
    }

    /// Get default expiration datetime
    pub fn default_expiration() -> DateTime<Utc> {
        Utc::now() + Duration::days(INVITE_EXPIRATION_DAYS)
    }
}

/// Request to create an invite
#[derive(Debug, Deserialize)]
pub struct CreateInviteRequest {
    pub email: String,
    pub role: String,
    pub unit_id: Option<Uuid>,
    pub persona_ids: Option<Vec<Uuid>>,
}

/// Request to accept an invite
#[derive(Debug, Deserialize)]
pub struct AcceptInviteRequest {
    pub token: String,
    pub name: String,
    pub password: String,
    pub phone: Option<String>,
}

/// Response for invite
#[derive(Debug, Serialize)]
pub struct InviteResponse {
    pub id: Uuid,
    pub tenant_id: Option<Uuid>,
    pub email: String,
    pub role: String,
    pub unit_id: Option<Uuid>,
    pub persona_ids: Vec<Uuid>,
    pub invited_by: Uuid,
    pub expires_at: DateTime<Utc>,
    pub accepted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub is_expired: bool,
    pub is_accepted: bool,
}

impl From<UserInvite> for InviteResponse {
    fn from(invite: UserInvite) -> Self {
        let is_expired = invite.is_expired();
        let is_accepted = invite.is_accepted();

        Self {
            id: invite.id,
            tenant_id: invite.tenant_id,
            email: invite.email,
            role: invite.role,
            unit_id: invite.unit_id,
            persona_ids: invite.persona_ids.unwrap_or_default(),
            invited_by: invite.invited_by,
            expires_at: invite.expires_at,
            accepted_at: invite.accepted_at,
            created_at: invite.created_at,
            is_expired,
            is_accepted,
        }
    }
}

/// Response for invite with token (only returned on creation)
#[derive(Debug, Serialize)]
pub struct InviteWithTokenResponse {
    pub id: Uuid,
    pub email: String,
    pub role: String,
    pub token: String,
    pub invite_url: String,
    pub expires_at: DateTime<Utc>,
}

/// Invite status for listing
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum InviteStatus {
    Pending,
    Accepted,
    Expired,
}

impl UserInvite {
    pub fn status(&self) -> InviteStatus {
        if self.is_accepted() {
            InviteStatus::Accepted
        } else if self.is_expired() {
            InviteStatus::Expired
        } else {
            InviteStatus::Pending
        }
    }
}

/// Query params for listing invites
#[derive(Debug, Deserialize, Default)]
pub struct ListInvitesQuery {
    pub status: Option<InviteStatus>,
    pub email: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}
