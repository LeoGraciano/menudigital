//! Business Logic Layer - Services
//!
//! This module contains service functions that implement business rules.
//! Services orchestrate repository calls, apply validations, and handle complex operations.
//!
//! Services:
//! - area_service: Area management within units
//! - auth_service: Authentication and authorization
//! - category_service: Menu category operations
//! - invite_service: User invitation handling
//! - jwt_service: JWT token generation and validation
//! - menu_item_service: Menu item CRUD and availability
//! - order_service: Order lifecycle management
//! - persona_service: Role/persona management
//! - print_service: Receipt and document printing
//! - qr_code_service: QR code generation and binding
//! - tab_service: Tab (comanda) operations
//! - table_service: Table management
//! - table_session_service: Session lifecycle
//! - tag_service: Tag management for menu items
//! - tenant_service: Multi-tenant operations
//! - unit_service: Unit (establishment) management
//! - user_service: User CRUD operations
//! - validation: Common validation utilities
//!
//! Many service functions are prepared for future features and may not be in use yet.

#![allow(dead_code)]

pub mod area_service;
pub mod auth_service;
pub mod category_service;
pub mod invite_service;
pub mod jwt_service;
pub mod menu_item_service;
pub mod notification_service;
pub mod order_service;
pub mod persona_service;
pub mod print_service;
pub mod qr_code_service;
pub mod tab_service;
pub mod table_service;
pub mod table_session_service;
pub mod tag_service;
pub mod tenant_service;
pub mod unit_service;
pub mod user_service;
pub mod validation;

// Re-export common validation functions
pub use validation::validate_unit_belongs_to_tenant;
