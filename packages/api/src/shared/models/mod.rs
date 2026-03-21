//! Shared Models
//!
//! Domain models shared between backend and frontend (server and WASM).
//! These types are used in Server Functions for type-safe RPC communication.
//!
//! Models include:
//! - cashier: Cashier modes and payment DTOs
//! - category: Menu categories
//! - menu_item: Menu items with translations
//! - order: Order status and responses
//! - tab: Tab (comanda) status and types
//! - table: Table status and responses
//! - tenant: Multi-tenant configuration
//! - user: User roles and authentication
//!
//! Some helper methods on enums are prepared for future use.

#![allow(dead_code)]

pub mod cashier;
pub mod category;
pub mod menu_item;
pub mod order;
pub mod qr_code;
pub mod tab;
pub mod table;
pub mod tenant;
pub mod user;
