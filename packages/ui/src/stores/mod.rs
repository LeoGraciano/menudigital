//! State Stores - Global State Management
//!
//! State management using Dioxus Signals for reactive updates.
//! These stores provide centralized state that can be shared across components.
//!
//! Stores:
//! - auth: Authentication state (user, tokens, permissions)
//! - cart: Shopping cart for customer orders
//! - orders: Order management for staff views (KDS, cashier)
//! - unit_context: Unit selection for tenant admins
//!
//! Some store methods are prepared for future features and may not be in use yet.

#![allow(dead_code)]

pub mod auth;
pub mod cart;
pub mod orders;
pub mod unit_context;

pub use auth::use_auth;
pub use cart::CartProvider;
pub use orders::{OrdersProvider, use_orders};
pub use unit_context::{UnitContextProvider, use_unit_context};
