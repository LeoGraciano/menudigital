//! Orders Store
//!
//! Global state management for KDS and order tracking.

use dioxus::prelude::*;
use std::collections::HashMap;

use crate::shared::models::order::{OrderResponse, OrderStatus};

// ============================================================================
// Types
// ============================================================================

/// Orders state for KDS and waiter panels
#[derive(Debug, Clone, Default)]
pub struct OrdersState {
    /// All active orders indexed by ID
    pub orders: HashMap<String, OrderResponse>,
    /// Loading state
    pub loading: bool,
    /// Error message if any
    pub error: Option<String>,
    /// Last refresh timestamp
    pub last_refresh: Option<String>,
}

impl OrdersState {
    /// Get orders by status
    pub fn by_status(&self, status: OrderStatus) -> Vec<&OrderResponse> {
        self.orders
            .values()
            .filter(|o| o.status == status)
            .collect()
    }

    /// Get pending orders
    pub fn pending(&self) -> Vec<&OrderResponse> {
        self.by_status(OrderStatus::Pending)
    }

    /// Get confirmed orders (ready for kitchen)
    pub fn confirmed(&self) -> Vec<&OrderResponse> {
        self.by_status(OrderStatus::Confirmed)
    }

    /// Get preparing orders
    pub fn preparing(&self) -> Vec<&OrderResponse> {
        self.by_status(OrderStatus::Preparing)
    }

    /// Get ready orders (for expedition)
    pub fn ready(&self) -> Vec<&OrderResponse> {
        self.by_status(OrderStatus::Ready)
    }

    /// Get orders for kitchen (confirmed + preparing)
    pub fn kitchen_orders(&self) -> Vec<&OrderResponse> {
        let mut orders: Vec<_> = self
            .orders
            .values()
            .filter(|o| o.status == OrderStatus::Confirmed || o.status == OrderStatus::Preparing)
            .collect();
        orders.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        orders
    }

    /// Get orders for expedition (ready)
    pub fn expedition_orders(&self) -> Vec<&OrderResponse> {
        let mut orders = self.ready();
        orders.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        orders
    }

    /// Count orders by status
    pub fn count_by_status(&self, status: OrderStatus) -> usize {
        self.orders.values().filter(|o| o.status == status).count()
    }

    /// Total active orders count
    pub fn active_count(&self) -> usize {
        self.orders
            .values()
            .filter(|o| {
                matches!(
                    o.status,
                    OrderStatus::Pending
                        | OrderStatus::Confirmed
                        | OrderStatus::Preparing
                        | OrderStatus::Ready
                )
            })
            .count()
    }
}

// ============================================================================
// Hook
// ============================================================================

/// Orders hook for accessing and managing orders state
pub fn use_orders() -> UseOrders {
    let state = use_context::<Signal<OrdersState>>();
    UseOrders { state }
}

/// Orders hook return type
#[derive(Clone, Copy)]
pub struct UseOrders {
    state: Signal<OrdersState>,
}

impl UseOrders {
    /// Get current state
    pub fn state(&self) -> OrdersState {
        (self.state)()
    }

    /// Check if loading
    pub fn is_loading(&self) -> bool {
        self.state().loading
    }

    /// Get error message
    pub fn error(&self) -> Option<String> {
        self.state().error.clone()
    }

    /// Get all orders
    pub fn orders(&self) -> HashMap<String, OrderResponse> {
        self.state().orders.clone()
    }

    /// Get order by ID
    pub fn get(&self, id: &str) -> Option<OrderResponse> {
        self.state().orders.get(id).cloned()
    }

    /// Get kitchen orders (confirmed + preparing)
    pub fn kitchen_orders(&self) -> Vec<OrderResponse> {
        self.state().kitchen_orders().into_iter().cloned().collect()
    }

    /// Get expedition orders (ready)
    pub fn expedition_orders(&self) -> Vec<OrderResponse> {
        self.state()
            .expedition_orders()
            .into_iter()
            .cloned()
            .collect()
    }

    /// Count pending orders
    pub fn pending_count(&self) -> usize {
        self.state().count_by_status(OrderStatus::Pending)
    }

    /// Count preparing orders
    pub fn preparing_count(&self) -> usize {
        self.state().count_by_status(OrderStatus::Preparing)
    }

    /// Count ready orders
    pub fn ready_count(&self) -> usize {
        self.state().count_by_status(OrderStatus::Ready)
    }

    /// Total active orders
    pub fn active_count(&self) -> usize {
        self.state().active_count()
    }

    /// Set loading state
    pub fn set_loading(&mut self, loading: bool) {
        self.state.write().loading = loading;
    }

    /// Set error
    pub fn set_error(&mut self, error: Option<String>) {
        let mut state = self.state.write();
        state.error = error;
        state.loading = false;
    }

    /// Set orders from API response
    pub fn set_orders(&mut self, orders: Vec<OrderResponse>) {
        let mut state = self.state.write();
        state.orders = orders.into_iter().map(|o| (o.id.clone(), o)).collect();
        state.loading = false;
        state.error = None;
        state.last_refresh = Some(chrono::Utc::now().to_rfc3339());
    }

    /// Add or update a single order
    pub fn upsert(&mut self, order: OrderResponse) {
        self.state.write().orders.insert(order.id.clone(), order);
    }

    /// Update order status
    pub fn update_status(&mut self, order_id: &str, new_status: OrderStatus) {
        if let Some(order) = self.state.write().orders.get_mut(order_id) {
            order.status = new_status;
        }
    }

    /// Remove order (when delivered or cancelled)
    pub fn remove(&mut self, order_id: &str) {
        self.state.write().orders.remove(order_id);
    }

    /// Clear all orders
    pub fn clear(&mut self) {
        let mut state = self.state.write();
        state.orders.clear();
        state.error = None;
    }
}

// ============================================================================
// Provider Component
// ============================================================================

/// Orders provider component
#[component]
pub fn OrdersProvider(children: Element) -> Element {
    let orders_state = use_signal(OrdersState::default);
    use_context_provider(|| orders_state);

    rsx! {
        {children}
    }
}
