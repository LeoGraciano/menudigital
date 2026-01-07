//! Application Pages
//!
//! All page components for the application.

pub mod public;
pub mod auth;
pub mod dashboard;
pub mod tables;
pub mod orders;
pub mod kds;
pub mod cashier;
pub mod admin;
pub mod not_found;

// Re-export page components for router
pub use public::menu::{PublicMenu, PublicMenuItem};
pub use auth::login::Login;
pub use dashboard::Dashboard;
pub use tables::Tables;
pub use orders::{Orders, NewOrder};
pub use kds::{KdsPanel, KdsExpedition};
pub use cashier::Cashier;
pub use admin::{AdminMenu, AdminCategories, AdminUsers, AdminSettings};
pub use not_found::NotFound;
