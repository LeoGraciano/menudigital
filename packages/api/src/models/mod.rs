//! Data models, entities, and DTOs for the Menu Digital system.
//!
//! This module contains:
//! - Database entities mapped from PostgreSQL tables
//! - Request DTOs for API endpoints (Create*, Update*, etc.)
//! - Response DTOs for API responses (*Response, *ListResponse)
//! - Filter and pagination structures
//!
//! Many DTOs are prepared for future API endpoints and may not be in use yet.
//! They follow consistent patterns for maintainability when the APIs are implemented.

#![allow(dead_code)]

pub mod active_session;
pub mod area;
pub mod category;
pub mod customer_session;
pub mod device_token;
pub mod menu_item;
pub mod order;
pub mod order_item;
pub mod payment;
pub mod qr_code;
pub mod tab;
pub mod table;
pub mod table_session;
pub mod tag;
pub mod tenant;
pub mod tenant_config;
pub mod tenant_persona;
pub mod unit;
pub mod unit_security_settings;
pub mod user;
pub mod user_invite;
pub mod user_persona;

pub use active_session::*;
pub use customer_session::*;
pub use order::*;
pub use order_item::*;
pub use payment::*;
pub use tab::*;
pub use unit_security_settings::*;

// Re-export shared types for convenience
pub use crate::shared::models::order::OrderStatus;
pub use crate::shared::models::tab::{TabStatus, TabType};
