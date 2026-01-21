//! UI Components - Design System
//!
//! Reusable UI components following consistent design patterns.
//! This is the design system foundation - all variants should be available
//! even if not currently used, to ensure consistency when new features are added.
//!
//! Components:
//! - Badge: Status indicators with semantic colors
//! - Button: Interactive buttons with variants (Primary, Secondary, Danger, Ghost)
//! - Card: Container components
//! - Input: Form input fields
//! - Modal: Dialog/overlay components
//! - PrintPreview: Receipt print preview modal
//! - Skeleton: Loading placeholder components

#![allow(dead_code)]

mod badge;
mod button;
mod card;
mod input;
mod modal;
mod print_preview;
mod skeleton;
mod toast;

pub use button::{Button, ButtonVariant};
pub use input::Input;
// pub use print_preview::PrintPreview; // TODO: Usar quando implementar preview
pub use skeleton::Skeleton;
pub use toast::{ToastContainer, ToastStore, use_toast};
