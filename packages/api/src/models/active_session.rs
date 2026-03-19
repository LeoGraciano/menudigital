//! Active Session Model
//!
//! Represents active login sessions for staff users.
//! Used for:
//! - Session management and revocation
//! - Security auditing
//! - Device tracking
//!
//! Tokens are stored as SHA-256 hashes for security.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Reason for session revocation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RevokedReason {
    Logout,
    LogoutAll,
    Expired,
    Stolen,
    AdminAction,
    PasswordChange,
    PasswordChanged,
    UserDeactivated,
    TokenRotation,
    ManualRevocation,
}

impl RevokedReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            RevokedReason::Logout => "logout",
            RevokedReason::LogoutAll => "logout_all",
            RevokedReason::Expired => "expired",
            RevokedReason::Stolen => "stolen",
            RevokedReason::AdminAction => "admin_action",
            RevokedReason::PasswordChange => "password_change",
            RevokedReason::PasswordChanged => "password_changed",
            RevokedReason::UserDeactivated => "user_deactivated",
            RevokedReason::TokenRotation => "token_rotation",
            RevokedReason::ManualRevocation => "manual_revocation",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "logout" => Some(RevokedReason::Logout),
            "logout_all" => Some(RevokedReason::LogoutAll),
            "expired" => Some(RevokedReason::Expired),
            "stolen" => Some(RevokedReason::Stolen),
            "admin_action" => Some(RevokedReason::AdminAction),
            "password_change" => Some(RevokedReason::PasswordChange),
            "password_changed" => Some(RevokedReason::PasswordChanged),
            "user_deactivated" => Some(RevokedReason::UserDeactivated),
            "token_rotation" => Some(RevokedReason::TokenRotation),
            "manual_revocation" => Some(RevokedReason::ManualRevocation),
            _ => None,
        }
    }
}

/// Active session entity for staff users
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct ActiveSession {
    pub id: Uuid,
    pub user_id: Uuid,
    pub tenant_id: Uuid,

    /// SHA-256 hash of the access token
    pub access_token_hash: String,
    /// SHA-256 hash of the refresh token
    pub refresh_token_hash: String,

    /// Client IP address
    pub ip_address: Option<String>,
    /// User agent string
    pub user_agent: Option<String>,
    /// Device fingerprint hash
    pub device_fingerprint: Option<String>,

    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub last_activity_at: DateTime<Utc>,

    /// When session was revoked (None = still active)
    pub revoked_at: Option<DateTime<Utc>>,
    /// Reason for revocation
    pub revoked_reason: Option<String>,
    /// Who revoked the session
    pub revoked_by: Option<Uuid>,
}

impl ActiveSession {
    /// Check if session is still valid
    pub fn is_valid(&self) -> bool {
        self.revoked_at.is_none() && self.expires_at > Utc::now()
    }

    /// Check if session is expired
    pub fn is_expired(&self) -> bool {
        self.expires_at <= Utc::now()
    }

    /// Check if session was revoked
    pub fn is_revoked(&self) -> bool {
        self.revoked_at.is_some()
    }

    /// Get revoked reason as enum
    pub fn get_revoked_reason(&self) -> Option<RevokedReason> {
        self.revoked_reason
            .as_ref()
            .and_then(|r| RevokedReason::from_str(r))
    }
}

/// Request to create a new session
#[derive(Debug, Deserialize)]
pub struct CreateSessionRequest {
    pub user_id: Uuid,
    pub tenant_id: Uuid,
    pub access_token_hash: String,
    pub refresh_token_hash: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub device_fingerprint: Option<String>,
    pub expires_at: DateTime<Utc>,
}

/// Request to revoke a session
#[derive(Debug, Deserialize)]
pub struct RevokeSessionRequest {
    pub reason: RevokedReason,
    pub revoked_by: Option<Uuid>,
}

/// Response for session info
#[derive(Debug, Serialize)]
pub struct SessionResponse {
    pub id: Uuid,
    pub user_id: Uuid,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub last_activity_at: DateTime<Utc>,
    pub is_current: bool,
}

impl ActiveSession {
    pub fn into_response(self, is_current: bool) -> SessionResponse {
        SessionResponse {
            id: self.id,
            user_id: self.user_id,
            ip_address: self.ip_address,
            user_agent: self.user_agent,
            created_at: self.created_at,
            expires_at: self.expires_at,
            last_activity_at: self.last_activity_at,
            is_current,
        }
    }
}
