//! Shared QR Code Types
//!
//! Response DTOs used by both the REST API and the mobile client.

use serde::{Deserialize, Serialize};

/// Response returned by `GET /api/qr/:hash` after scanning a QR code.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QrLookupResponse {
    /// Internal QR code UUID
    pub id: String,
    /// Human-readable code printed on the physical QR
    pub code: String,
    /// QR type: "fixed" | "session" | "dynamic"
    pub qr_type: String,
    /// QR status: "inactive" | "ready" | "in_use" | "lost" | "damaged" | "retired"
    pub status: String,
    /// Unit (establishment) this QR belongs to
    pub unit_id: String,
    /// Tab currently linked to this QR, if any
    pub current_tab_id: Option<String>,
    /// Human-readable status message
    pub message: String,
}
