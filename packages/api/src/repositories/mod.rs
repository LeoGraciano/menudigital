//! Data Access Layer - Repositories
//!
//! This module contains repository functions for database operations.
//! Each repository provides CRUD operations and specialized queries for its entity.
//!
//! Repositories:
//! - area_repository: Physical areas within units (e.g., indoor, outdoor, bar)
//! - category_repository: Menu categories and subcategories
//! - menu_item_repository: Menu items with prices, availability, and translations
//! - order_repository: Customer orders
//! - order_item_repository: Individual items within orders
//! - qr_code_repository: QR codes for table/tab identification
//! - tab_repository: Customer tabs (comandas)
//! - table_repository: Physical tables
//! - table_session_repository: Table sessions linking tables to tabs
//! - tag_repository: Tags for categorizing menu items
//! - tenant_*: Multi-tenant data
//! - user_*: User management
//!
//! Many repository functions are prepared for future API endpoints and CRUD operations.
//! They follow consistent patterns for maintainability when the features are implemented.

#![allow(dead_code)]

pub mod area_repository;
pub mod category_repository;
pub mod device_token_repository;
pub mod menu_item_repository;
pub mod order_item_repository;
pub mod order_repository;
pub mod qr_code_repository;
pub mod session_repository;
pub mod tab_repository;
pub mod table_repository;
pub mod table_session_repository;
pub mod tag_repository;
pub mod tenant_persona_repository;
pub mod tenant_repository;
pub mod unit_repository;
pub mod user_invite_repository;
pub mod user_persona_repository;
pub mod user_repository;
