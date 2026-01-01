//! WebSocket Module
//!
//! Real-time communication infrastructure for KDS and other features.
//!
//! This module provides:
//! - WebSocket connection handling
//! - KDS Hub for managing kitchen display connections
//! - Event broadcasting to connected clients

pub mod events;
pub mod kds_hub;
pub mod handler;

pub use events::*;
pub use kds_hub::KdsHub;
pub use handler::*;

// Re-export shared WebSocket types for frontend compatibility
pub use menudigital_shared::websocket::events::{
    KdsClientEvent as SharedKdsClientEvent,
    KdsServerEvent as SharedKdsServerEvent,
};
