//! Cart Store
//!
//! Shopping cart state management for customer orders.

use dioxus::prelude::*;
use rust_decimal::Decimal;
use std::collections::HashMap;

// ============================================================================
// Types
// ============================================================================

/// Cart item representing a menu item added to cart
#[derive(Debug, Clone, PartialEq)]
pub struct CartItem {
    pub menu_item_id: String,
    pub name: String,
    pub price: Decimal,
    pub quantity: i32,
    pub notes: Option<String>,
    pub image_url: Option<String>,
}

impl CartItem {
    /// Calculate total price for this item
    pub fn total(&self) -> Decimal {
        self.price * Decimal::from(self.quantity)
    }
}

/// Cart state
#[derive(Debug, Clone, Default)]
pub struct CartState {
    /// Items in cart indexed by menu_item_id
    pub items: HashMap<String, CartItem>,
    /// Current tab ID (if ordering for a specific tab)
    pub tab_id: Option<String>,
    /// Current table ID
    pub table_id: Option<String>,
    /// Customer name
    pub customer_name: Option<String>,
    /// Order notes
    pub notes: Option<String>,
}

impl CartState {
    /// Get total number of items in cart
    pub fn item_count(&self) -> i32 {
        self.items.values().map(|i| i.quantity).sum()
    }

    /// Get cart subtotal
    pub fn subtotal(&self) -> Decimal {
        self.items.values().map(|i| i.total()).sum()
    }

    /// Check if cart is empty
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Get items as a sorted vector (by name)
    pub fn items_sorted(&self) -> Vec<&CartItem> {
        let mut items: Vec<_> = self.items.values().collect();
        items.sort_by(|a, b| a.name.cmp(&b.name));
        items
    }
}

// ============================================================================
// Hook
// ============================================================================

/// Cart hook for managing shopping cart state
pub fn use_cart() -> UseCart {
    let state = use_context::<Signal<CartState>>();
    UseCart { state }
}

/// Cart hook return type
#[derive(Clone, Copy)]
pub struct UseCart {
    state: Signal<CartState>,
}

impl UseCart {
    /// Get current cart state
    pub fn state(&self) -> CartState {
        (self.state)()
    }

    /// Get item count
    pub fn item_count(&self) -> i32 {
        self.state().item_count()
    }

    /// Get subtotal
    pub fn subtotal(&self) -> Decimal {
        self.state().subtotal()
    }

    /// Check if cart is empty
    pub fn is_empty(&self) -> bool {
        self.state().is_empty()
    }

    /// Get all items sorted
    pub fn items(&self) -> Vec<CartItem> {
        self.state().items_sorted().into_iter().cloned().collect()
    }

    /// Get item by ID
    pub fn get_item(&self, menu_item_id: &str) -> Option<CartItem> {
        self.state().items.get(menu_item_id).cloned()
    }

    /// Get quantity for a specific item
    pub fn get_quantity(&self, menu_item_id: &str) -> i32 {
        self.state()
            .items
            .get(menu_item_id)
            .map(|i| i.quantity)
            .unwrap_or(0)
    }

    /// Add item to cart (or increment quantity if exists)
    pub fn add_item(
        &mut self,
        menu_item_id: String,
        name: String,
        price: Decimal,
        image_url: Option<String>,
    ) {
        let mut state = self.state.write();
        if let Some(item) = state.items.get_mut(&menu_item_id) {
            item.quantity += 1;
        } else {
            state.items.insert(
                menu_item_id.clone(),
                CartItem {
                    menu_item_id,
                    name,
                    price,
                    quantity: 1,
                    notes: None,
                    image_url,
                },
            );
        }
    }

    /// Remove one unit of item from cart
    pub fn remove_item(&mut self, menu_item_id: &str) {
        let mut state = self.state.write();
        if let Some(item) = state.items.get_mut(menu_item_id) {
            item.quantity -= 1;
            if item.quantity <= 0 {
                state.items.remove(menu_item_id);
            }
        }
    }

    /// Set specific quantity for item
    pub fn set_quantity(&mut self, menu_item_id: &str, quantity: i32) {
        let mut state = self.state.write();
        if quantity <= 0 {
            state.items.remove(menu_item_id);
        } else if let Some(item) = state.items.get_mut(menu_item_id) {
            item.quantity = quantity;
        }
    }

    /// Update notes for a specific item
    pub fn set_item_notes(&mut self, menu_item_id: &str, notes: Option<String>) {
        if let Some(item) = self.state.write().items.get_mut(menu_item_id) {
            item.notes = notes;
        }
    }

    /// Remove item completely from cart
    pub fn delete_item(&mut self, menu_item_id: &str) {
        self.state.write().items.remove(menu_item_id);
    }

    /// Set tab ID
    pub fn set_tab_id(&mut self, tab_id: Option<String>) {
        self.state.write().tab_id = tab_id;
    }

    /// Set table ID
    pub fn set_table_id(&mut self, table_id: Option<String>) {
        self.state.write().table_id = table_id;
    }

    /// Set customer name
    pub fn set_customer_name(&mut self, name: Option<String>) {
        self.state.write().customer_name = name;
    }

    /// Set order notes
    pub fn set_notes(&mut self, notes: Option<String>) {
        self.state.write().notes = notes;
    }

    /// Clear all items from cart
    pub fn clear(&mut self) {
        let mut state = self.state.write();
        state.items.clear();
        state.notes = None;
    }

    /// Clear everything including context
    pub fn reset(&mut self) {
        *self.state.write() = CartState::default();
    }

    /// Convert cart to order request
    #[allow(clippy::wrong_self_convention)] // Cart is not Copy, &self is correct
    pub fn to_order_request(&self) -> Option<CartOrderRequest> {
        let state = self.state();

        if state.items.is_empty() {
            return None;
        }

        let tab_id = state.tab_id.clone()?;

        Some(CartOrderRequest {
            tab_id,
            items: state
                .items
                .values()
                .map(|item| CartOrderItem {
                    menu_item_id: item.menu_item_id.clone(),
                    quantity: item.quantity,
                    notes: item.notes.clone(),
                })
                .collect(),
            notes: state.notes.clone(),
        })
    }
}

/// Order request from cart
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CartOrderRequest {
    pub tab_id: String,
    pub items: Vec<CartOrderItem>,
    pub notes: Option<String>,
}

/// Order item from cart
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CartOrderItem {
    pub menu_item_id: String,
    pub quantity: i32,
    pub notes: Option<String>,
}

// ============================================================================
// Provider Component
// ============================================================================

/// Cart provider component
#[component]
pub fn CartProvider(children: Element) -> Element {
    let cart_state = use_signal(CartState::default);
    use_context_provider(|| cart_state);

    rsx! {
        {children}
    }
}

// ============================================================================
// Cart UI Components
// ============================================================================

/// Floating cart button showing item count
#[component]
pub fn CartButton(onclick: EventHandler<()>) -> Element {
    let cart = use_cart();
    let count = cart.item_count();
    let subtotal = cart.subtotal();

    if count == 0 {
        return rsx! {};
    }

    rsx! {
        button {
            class: "fixed bottom-6 left-6 z-40 flex items-center gap-3 px-5 py-3 bg-primary-600 text-white rounded-full shadow-xl shadow-primary-600/30 hover:bg-primary-700 transition-all",
            onclick: move |_| onclick.call(()),

            // Cart icon
            svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M3 3h2l.4 2M7 13h10l4-8H5.4M7 13L5.4 5M7 13l-2.293 2.293c-.63.63-.184 1.707.707 1.707H17m0 0a2 2 0 100 4 2 2 0 000-4zm-8 2a2 2 0 11-4 0 2 2 0 014 0z" }
            }

            // Count badge
            span { class: "font-semibold", "{count} itens" }

            // Divider
            div { class: "w-px h-5 bg-white/30" }

            // Subtotal
            span { class: "font-semibold", "R$ {subtotal:.2}" }
        }
    }
}

/// Mini cart summary (for header)
#[component]
pub fn CartMini(onclick: EventHandler<()>) -> Element {
    let cart = use_cart();
    let count = cart.item_count();

    rsx! {
        button {
            class: "relative p-2 text-secondary-600 hover:text-primary-600 transition-colors",
            onclick: move |_| onclick.call(()),

            svg { class: "w-6 h-6", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M3 3h2l.4 2M7 13h10l4-8H5.4M7 13L5.4 5M7 13l-2.293 2.293c-.63.63-.184 1.707.707 1.707H17m0 0a2 2 0 100 4 2 2 0 000-4zm-8 2a2 2 0 11-4 0 2 2 0 014 0z" }
            }

            if count > 0 {
                span { class: "absolute -top-1 -right-1 w-5 h-5 bg-primary-600 text-white text-xs font-bold rounded-full flex items-center justify-center",
                    "{count}"
                }
            }
        }
    }
}
