//! Orders Server Functions
//!
//! Server functions for order management (waiter panel).

use dioxus::prelude::*;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use menudigital_shared::models::order::{
    CreateOrderRequest, OrderDestination, OrderItemResponse, OrderResponse, OrderStatus,
    TabOrdersSummary, UpdateOrderStatusRequest,
};

/// Get orders for a tab
#[server(GetTabOrders)]
pub async fn get_tab_orders(tab_id: String) -> Result<Vec<OrderResponse>, ServerFnError> {
    // TODO: Replace with actual database query
    // For now, return mock data

    if tab_id == "tab-1" {
        Ok(vec![
            OrderResponse {
                id: "order-1".to_string(),
                tab_id: tab_id.clone(),
                order_number: 1,
                status: OrderStatus::Delivered,
                destination: OrderDestination::Kitchen,
                items: vec![
                    OrderItemResponse {
                        id: "item-1".to_string(),
                        menu_item_id: "menu-1".to_string(),
                        menu_item_name: "Picanha Grelhada".to_string(),
                        quantity: 2,
                        unit_price: dec!(45.00),
                        total_price: dec!(90.00),
                        notes: Some("Mal passada".to_string()),
                        status: OrderStatus::Delivered,
                        destination: OrderDestination::Kitchen,
                    },
                    OrderItemResponse {
                        id: "item-2".to_string(),
                        menu_item_id: "menu-2".to_string(),
                        menu_item_name: "Arroz".to_string(),
                        quantity: 1,
                        unit_price: dec!(12.00),
                        total_price: dec!(12.00),
                        notes: None,
                        status: OrderStatus::Delivered,
                        destination: OrderDestination::Kitchen,
                    },
                ],
                notes: None,
                subtotal: dec!(102.00),
                created_at: "2024-12-31T18:35:00Z".to_string(),
                updated_at: "2024-12-31T18:50:00Z".to_string(),
                table_number: Some(1),
                table_name: Some("Janela".to_string()),
                customer_name: Some("João Silva".to_string()),
            },
            OrderResponse {
                id: "order-2".to_string(),
                tab_id: tab_id.clone(),
                order_number: 2,
                status: OrderStatus::Preparing,
                destination: OrderDestination::Bar,
                items: vec![OrderItemResponse {
                    id: "item-3".to_string(),
                    menu_item_id: "menu-10".to_string(),
                    menu_item_name: "Caipirinha".to_string(),
                    quantity: 3,
                    unit_price: dec!(18.00),
                    total_price: dec!(54.00),
                    notes: Some("Uma sem açúcar".to_string()),
                    status: OrderStatus::Preparing,
                    destination: OrderDestination::Bar,
                }],
                notes: None,
                subtotal: dec!(54.00),
                created_at: "2024-12-31T19:00:00Z".to_string(),
                updated_at: "2024-12-31T19:00:00Z".to_string(),
                table_number: Some(1),
                table_name: Some("Janela".to_string()),
                customer_name: Some("João Silva".to_string()),
            },
        ])
    } else if tab_id == "tab-2" {
        Ok(vec![OrderResponse {
            id: "order-3".to_string(),
            tab_id: tab_id.clone(),
            order_number: 1,
            status: OrderStatus::Delivered,
            destination: OrderDestination::Both,
            items: vec![
                OrderItemResponse {
                    id: "item-4".to_string(),
                    menu_item_id: "menu-5".to_string(),
                    menu_item_name: "Pizza Margherita".to_string(),
                    quantity: 2,
                    unit_price: dec!(55.00),
                    total_price: dec!(110.00),
                    notes: None,
                    status: OrderStatus::Delivered,
                    destination: OrderDestination::Kitchen,
                },
                OrderItemResponse {
                    id: "item-5".to_string(),
                    menu_item_id: "menu-11".to_string(),
                    menu_item_name: "Refrigerante 2L".to_string(),
                    quantity: 2,
                    unit_price: dec!(12.00),
                    total_price: dec!(24.00),
                    notes: None,
                    status: OrderStatus::Delivered,
                    destination: OrderDestination::Bar,
                },
            ],
            notes: None,
            subtotal: dec!(134.00),
            created_at: "2024-12-31T19:05:00Z".to_string(),
            updated_at: "2024-12-31T19:25:00Z".to_string(),
            table_number: Some(3),
            table_name: Some("Varanda".to_string()),
            customer_name: None,
        }])
    } else {
        Ok(vec![])
    }
}

/// Get all active orders for a unit (for waiter overview)
#[server(GetActiveOrders)]
pub async fn get_active_orders(unit_id: String) -> Result<Vec<OrderResponse>, ServerFnError> {
    // TODO: Replace with actual database query
    // Returns orders that are not in terminal states (Pending, Confirmed, Preparing, Ready)

    Ok(vec![
        OrderResponse {
            id: "order-2".to_string(),
            tab_id: "tab-1".to_string(),
            order_number: 2,
            status: OrderStatus::Preparing,
            destination: OrderDestination::Bar,
            items: vec![OrderItemResponse {
                id: "item-3".to_string(),
                menu_item_id: "menu-10".to_string(),
                menu_item_name: "Caipirinha".to_string(),
                quantity: 3,
                unit_price: dec!(18.00),
                total_price: dec!(54.00),
                notes: Some("Uma sem açúcar".to_string()),
                status: OrderStatus::Preparing,
                destination: OrderDestination::Bar,
            }],
            notes: None,
            subtotal: dec!(54.00),
            created_at: "2024-12-31T19:00:00Z".to_string(),
            updated_at: "2024-12-31T19:00:00Z".to_string(),
            table_number: Some(1),
            table_name: Some("Janela".to_string()),
            customer_name: Some("João Silva".to_string()),
        },
        OrderResponse {
            id: "order-4".to_string(),
            tab_id: "tab-2".to_string(),
            order_number: 2,
            status: OrderStatus::Ready,
            destination: OrderDestination::Kitchen,
            items: vec![OrderItemResponse {
                id: "item-6".to_string(),
                menu_item_id: "menu-3".to_string(),
                menu_item_name: "Filé à Parmegiana".to_string(),
                quantity: 1,
                unit_price: dec!(52.00),
                total_price: dec!(52.00),
                notes: None,
                status: OrderStatus::Ready,
                destination: OrderDestination::Kitchen,
            }],
            notes: None,
            subtotal: dec!(52.00),
            created_at: "2024-12-31T19:15:00Z".to_string(),
            updated_at: "2024-12-31T19:30:00Z".to_string(),
            table_number: Some(3),
            table_name: Some("Varanda".to_string()),
            customer_name: None,
        },
        OrderResponse {
            id: "order-5".to_string(),
            tab_id: "tab-4".to_string(),
            order_number: 1,
            status: OrderStatus::Pending,
            destination: OrderDestination::Kitchen,
            items: vec![
                OrderItemResponse {
                    id: "item-7".to_string(),
                    menu_item_id: "menu-1".to_string(),
                    menu_item_name: "Picanha Grelhada".to_string(),
                    quantity: 1,
                    unit_price: dec!(45.00),
                    total_price: dec!(45.00),
                    notes: Some("Bem passada".to_string()),
                    status: OrderStatus::Pending,
                    destination: OrderDestination::Kitchen,
                },
                OrderItemResponse {
                    id: "item-8".to_string(),
                    menu_item_id: "menu-4".to_string(),
                    menu_item_name: "Batata Frita".to_string(),
                    quantity: 1,
                    unit_price: dec!(22.00),
                    total_price: dec!(22.00),
                    notes: None,
                    status: OrderStatus::Pending,
                    destination: OrderDestination::Kitchen,
                },
            ],
            notes: Some("Cliente com pressa".to_string()),
            subtotal: dec!(67.00),
            created_at: "2024-12-31T19:35:00Z".to_string(),
            updated_at: "2024-12-31T19:35:00Z".to_string(),
            table_number: Some(5),
            table_name: None,
            customer_name: Some("Pedro Oliveira".to_string()),
        },
    ])
}

/// Get a single order by ID
#[server(GetOrder)]
pub async fn get_order(order_id: String) -> Result<OrderResponse, ServerFnError> {
    // TODO: Replace with actual database query
    let orders = get_active_orders("unit-1".to_string()).await?;

    orders
        .into_iter()
        .find(|o| o.id == order_id)
        .ok_or_else(|| ServerFnError::new("Order not found"))
}

/// Create a new order
#[server(CreateOrder)]
pub async fn create_order(request: CreateOrderRequest) -> Result<OrderResponse, ServerFnError> {
    // TODO: Replace with actual database operation
    // This would:
    // 1. Validate tab exists and is open
    // 2. Validate menu items exist and are available
    // 3. Calculate prices
    // 4. Create order and items
    // 5. Notify KDS via WebSocket

    // For now, return mock created order
    Ok(OrderResponse {
        id: "order-new".to_string(),
        tab_id: request.tab_id,
        order_number: 1,
        status: OrderStatus::Pending,
        destination: OrderDestination::Kitchen,
        items: request
            .items
            .into_iter()
            .enumerate()
            .map(|(i, item)| OrderItemResponse {
                id: format!("item-new-{}", i),
                menu_item_id: item.menu_item_id,
                menu_item_name: "Item do Pedido".to_string(),
                quantity: item.quantity,
                unit_price: dec!(25.00),
                total_price: Decimal::from(item.quantity) * dec!(25.00),
                notes: item.notes,
                status: OrderStatus::Pending,
                destination: OrderDestination::Kitchen,
            })
            .collect(),
        notes: request.notes,
        subtotal: dec!(25.00),
        created_at: "2024-12-31T20:00:00Z".to_string(),
        updated_at: "2024-12-31T20:00:00Z".to_string(),
        table_number: Some(1),
        table_name: None,
        customer_name: None,
    })
}

/// Update order status (for waiter - mainly to mark as delivered)
#[server(UpdateOrderStatus)]
pub async fn update_order_status(
    order_id: String,
    request: UpdateOrderStatusRequest,
) -> Result<OrderResponse, ServerFnError> {
    // TODO: Replace with actual database operation
    // This would:
    // 1. Validate status transition
    // 2. Update order status
    // 3. Notify via WebSocket

    let mut order = get_order(order_id).await?;
    order.status = request.status;
    order.updated_at = "2024-12-31T20:00:00Z".to_string();

    Ok(order)
}

/// Get orders summary for a tab
#[server(GetTabOrdersSummary)]
pub async fn get_tab_orders_summary(tab_id: String) -> Result<TabOrdersSummary, ServerFnError> {
    let orders = get_tab_orders(tab_id.clone()).await?;

    let total_orders = orders.len() as i32;
    let pending_orders = orders
        .iter()
        .filter(|o| o.status == OrderStatus::Pending)
        .count() as i32;
    let preparing_orders = orders
        .iter()
        .filter(|o| o.status == OrderStatus::Preparing || o.status == OrderStatus::Confirmed)
        .count() as i32;
    let ready_orders = orders
        .iter()
        .filter(|o| o.status == OrderStatus::Ready)
        .count() as i32;
    let delivered_orders = orders
        .iter()
        .filter(|o| o.status == OrderStatus::Delivered)
        .count() as i32;

    let total_amount: Decimal = orders.iter().map(|o| o.subtotal).sum();

    Ok(TabOrdersSummary {
        tab_id,
        total_orders,
        pending_orders,
        preparing_orders,
        ready_orders,
        delivered_orders,
        total_amount,
    })
}

/// Get orders summary for all active orders in unit
#[server(GetOrdersSummary)]
pub async fn get_orders_summary(unit_id: String) -> Result<OrdersSummary, ServerFnError> {
    let orders = get_active_orders(unit_id).await?;

    let pending = orders
        .iter()
        .filter(|o| o.status == OrderStatus::Pending)
        .count() as i32;
    let preparing = orders
        .iter()
        .filter(|o| o.status == OrderStatus::Preparing || o.status == OrderStatus::Confirmed)
        .count() as i32;
    let ready = orders
        .iter()
        .filter(|o| o.status == OrderStatus::Ready)
        .count() as i32;

    Ok(OrdersSummary {
        pending,
        preparing,
        ready,
        total_active: pending + preparing + ready,
    })
}

/// Summary of active orders
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct OrdersSummary {
    pub pending: i32,
    pub preparing: i32,
    pub ready: i32,
    pub total_active: i32,
}
