//! Orders Server Functions
//!
//! Server functions for order management (waiter panel).
//! Uses real database via repositories.
//! All functions require authentication via access_token.

use dioxus::prelude::*;

#[cfg(feature = "server")]
use crate::server::functions::auth::validate_auth;
#[cfg(feature = "server")]
use rust_decimal::Decimal;
#[cfg(feature = "server")]
use std::str::FromStr;

use crate::shared::models::order::{
    CreateOrderRequest, OrderDestination, OrderItemResponse, OrderResponse, OrderStatus,
    TabOrdersSummary, UpdateOrderStatusRequest,
};

// ============================================================================
// Helper Functions
// ============================================================================

/// Table info for order responses
struct TableInfo {
    table_number: Option<i32>,
    table_name: Option<String>,
}

/// Get table info from tab's current_table_id
#[cfg(feature = "server")]
async fn get_table_info_from_tab(
    pool: &sqlx::PgPool,
    tab: &crate::server::models::tab::Tab,
) -> TableInfo {
    use crate::server::repositories::table_repository;

    if let Some(table_id) = tab.current_table_id
        && let Ok(Some(table)) = table_repository::find_by_id(pool, table_id).await
    {
        let display_name = table
            .display_name
            .clone()
            .unwrap_or_else(|| table.get_display_name());
        return TableInfo {
            table_number: table.number.parse().ok(),
            table_name: Some(display_name),
        };
    }
    TableInfo {
        table_number: None,
        table_name: None,
    }
}

/// Calculate the order destination based on items' destinations
/// - Kitchen: if all items go to kitchen
/// - Bar: if all items go to bar
/// - Both: if items go to different destinations
fn calculate_order_destination(items: &[OrderItemResponse]) -> OrderDestination {
    if items.is_empty() {
        return OrderDestination::Kitchen;
    }

    let has_kitchen = items.iter().any(|i| {
        i.destination == OrderDestination::Kitchen || i.destination == OrderDestination::Both
    });
    let has_bar = items
        .iter()
        .any(|i| i.destination == OrderDestination::Bar || i.destination == OrderDestination::Both);

    match (has_kitchen, has_bar) {
        (true, true) => OrderDestination::Both,
        (true, false) => OrderDestination::Kitchen,
        (false, true) => OrderDestination::Bar,
        (false, false) => OrderDestination::Kitchen, // Default fallback
    }
}

/// Get orders for a tab
#[server]
pub async fn get_tab_orders(
    access_token: String,
    tab_id: String,
) -> Result<Vec<OrderResponse>, ServerFnError> {
    use crate::server::{
        db::get_pool,
        models::OrderFilter,
        repositories::{
            order_item_repository::OrderItemRepository, order_repository::OrderRepository,
            tab_repository::TabRepository,
        },
    };
    use uuid::Uuid;

    // Validate authentication
    let auth = validate_auth(&access_token).await?;

    let tab_uuid =
        Uuid::parse_str(&tab_id).map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get tab to validate and get tenant_id - must belong to user's tenant
    let tab = TabRepository::find_by_id(pool, tab_uuid)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Comanda não encontrada"))?;

    // Validate tenant isolation
    if tab.tenant_id != auth.require_tenant()? {
        return Err(ServerFnError::new("Comanda não encontrada"));
    }

    // Get table info for this tab
    let table_info = get_table_info_from_tab(pool, &tab).await;

    // Get orders for this tab
    let filter = OrderFilter::default();
    let orders = OrderRepository::list_by_tab(pool, tab_uuid, tab.tenant_id, &filter)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar pedidos: {}", e)))?;

    let mut responses = Vec::new();

    for order in orders {
        // Get order items with menu item details
        let items = OrderItemRepository::find_by_order_with_menu_item(pool, order.id)
            .await
            .map_err(|e| ServerFnError::new(format!("Erro ao buscar itens: {}", e)))?;

        let item_responses: Vec<OrderItemResponse> = items
            .into_iter()
            .map(|item| OrderItemResponse {
                id: item.id.to_string(),
                menu_item_id: item.menu_item_id.to_string(),
                menu_item_name: if item.menu_item_name.is_empty() {
                    "Item".to_string()
                } else {
                    item.menu_item_name.clone()
                },
                quantity: item.quantity,
                unit_price: item.unit_price,
                total_price: item.total_price,
                notes: item.notes,
                status: OrderStatus::from_str(&item.status).unwrap_or(OrderStatus::Pending),
                destination: OrderDestination::from_str(&item.destination).unwrap_or_default(),
            })
            .collect();

        // Calculate destination from items (Kitchen if any kitchen items, Bar if any bar items, Both if mixed)
        let destination = calculate_order_destination(&item_responses);

        responses.push(OrderResponse {
            id: order.id.to_string(),
            tab_id: tab_id.clone(),
            order_number: order.order_number,
            status: OrderStatus::from_str(&order.status).unwrap_or(OrderStatus::Pending),
            destination,
            items: item_responses,
            notes: order.notes.clone(),
            subtotal: order.subtotal,
            created_at: order
                .created_at
                .map(|dt| dt.to_rfc3339())
                .unwrap_or_default(),
            updated_at: order
                .updated_at
                .map(|dt| dt.to_rfc3339())
                .unwrap_or_else(|| {
                    order
                        .created_at
                        .map(|dt| dt.to_rfc3339())
                        .unwrap_or_default()
                }),
            table_number: table_info.table_number,
            table_name: table_info.table_name.clone(),
            customer_name: order.customer_name,
        });
    }

    Ok(responses)
}

/// Get all active orders for a unit (for waiter overview)
#[server]
pub async fn get_active_orders(
    access_token: String,
    unit_id: String,
) -> Result<Vec<OrderResponse>, ServerFnError> {
    use crate::server::{
        db::get_pool,
        models::OrderFilter,
        repositories::{
            order_item_repository::OrderItemRepository, order_repository::OrderRepository,
            tab_repository::TabRepository, unit_repository,
        },
    };
    use uuid::Uuid;

    // Validate authentication
    let auth = validate_auth(&access_token).await?;

    let unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID de unidade inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get unit and validate tenant isolation
    let unit = unit_repository::find_by_id(pool, auth.require_tenant()?, unit_uuid)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    // Get active orders (pending, confirmed, preparing, ready)
    let mut all_responses = Vec::new();

    for status in ["pending", "confirmed", "preparing", "ready"] {
        let filter = OrderFilter {
            status: Some(status.to_string()),
            ..Default::default()
        };

        let orders = OrderRepository::list_by_unit(pool, unit_uuid, unit.tenant_id, &filter)
            .await
            .map_err(|e| ServerFnError::new(format!("Erro ao buscar pedidos: {}", e)))?;

        for order in orders {
            let items = OrderItemRepository::find_by_order_with_menu_item(pool, order.id)
                .await
                .map_err(|e| ServerFnError::new(format!("Erro ao buscar itens: {}", e)))?;

            let item_responses: Vec<OrderItemResponse> = items
                .into_iter()
                .map(|item| OrderItemResponse {
                    id: item.id.to_string(),
                    menu_item_id: item.menu_item_id.to_string(),
                    menu_item_name: if item.menu_item_name.is_empty() {
                        "Item".to_string()
                    } else {
                        item.menu_item_name.clone()
                    },
                    quantity: item.quantity,
                    unit_price: item.unit_price,
                    total_price: item.total_price,
                    notes: item.notes,
                    status: OrderStatus::from_str(&item.status).unwrap_or(OrderStatus::Pending),
                    destination: OrderDestination::from_str(&item.destination).unwrap_or_default(),
                })
                .collect();

            let destination = calculate_order_destination(&item_responses);

            // Get table info from tab if available
            let (table_number, table_name) = if let Some(tab_id) = order.tab_id {
                if let Ok(Some(tab)) = TabRepository::find_by_id(pool, tab_id).await {
                    let info = get_table_info_from_tab(pool, &tab).await;
                    (info.table_number, info.table_name)
                } else {
                    (None, None)
                }
            } else {
                (None, None)
            };

            all_responses.push(OrderResponse {
                id: order.id.to_string(),
                tab_id: order.tab_id.map(|id| id.to_string()).unwrap_or_default(),
                order_number: order.order_number,
                status: OrderStatus::from_str(&order.status).unwrap_or(OrderStatus::Pending),
                destination,
                items: item_responses,
                notes: order.notes.clone(),
                subtotal: order.subtotal,
                created_at: order
                    .created_at
                    .map(|dt| dt.to_rfc3339())
                    .unwrap_or_default(),
                updated_at: order
                    .updated_at
                    .map(|dt| dt.to_rfc3339())
                    .unwrap_or_else(|| {
                        order
                            .created_at
                            .map(|dt| dt.to_rfc3339())
                            .unwrap_or_default()
                    }),
                table_number,
                table_name,
                customer_name: order.customer_name,
            });
        }
    }

    Ok(all_responses)
}

/// Get a single order by ID
#[server]
pub async fn get_order(
    access_token: String,
    order_id: String,
) -> Result<OrderResponse, ServerFnError> {
    use crate::server::{
        db::get_pool,
        repositories::{
            order_item_repository::OrderItemRepository, order_repository::OrderRepository,
            tab_repository::TabRepository,
        },
    };
    use uuid::Uuid;

    // Validate authentication
    let auth = validate_auth(&access_token).await?;

    let order_uuid =
        Uuid::parse_str(&order_id).map_err(|_| ServerFnError::new("ID de pedido inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let order = OrderRepository::find_by_id(pool, order_uuid)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar pedido: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Pedido não encontrado"))?;

    // Validate tenant isolation
    if order.tenant_id != auth.require_tenant()? {
        return Err(ServerFnError::new("Pedido não encontrado"));
    }

    let items = OrderItemRepository::find_by_order_with_menu_item(pool, order.id)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar itens: {}", e)))?;

    let item_responses: Vec<OrderItemResponse> = items
        .into_iter()
        .map(|item| OrderItemResponse {
            id: item.id.to_string(),
            menu_item_id: item.menu_item_id.to_string(),
            menu_item_name: if item.menu_item_name.is_empty() {
                "Item".to_string()
            } else {
                item.menu_item_name.clone()
            },
            quantity: item.quantity,
            unit_price: item.unit_price,
            total_price: item.total_price,
            notes: item.notes,
            status: OrderStatus::from_str(&item.status).unwrap_or(OrderStatus::Pending),
            destination: OrderDestination::from_str(&item.destination).unwrap_or_default(),
        })
        .collect();

    let destination = calculate_order_destination(&item_responses);

    // Get table info from tab if available
    let (table_number, table_name) = if let Some(tab_id) = order.tab_id {
        if let Ok(Some(tab)) = TabRepository::find_by_id(pool, tab_id).await {
            let info = get_table_info_from_tab(pool, &tab).await;
            (info.table_number, info.table_name)
        } else {
            (None, None)
        }
    } else {
        (None, None)
    };

    Ok(OrderResponse {
        id: order.id.to_string(),
        tab_id: order.tab_id.map(|id| id.to_string()).unwrap_or_default(),
        order_number: order.order_number,
        status: OrderStatus::from_str(&order.status).unwrap_or(OrderStatus::Pending),
        destination,
        items: item_responses,
        notes: order.notes,
        subtotal: order.subtotal,
        created_at: order
            .created_at
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_default(),
        updated_at: order
            .updated_at
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_default(),
        table_number,
        table_name,
        customer_name: order.customer_name,
    })
}

/// Create a new order
#[server]
pub async fn create_order(
    access_token: String,
    request: CreateOrderRequest,
) -> Result<OrderResponse, ServerFnError> {
    use crate::server::{
        db::get_pool,
        repositories::{
            menu_item_repository, order_item_repository::OrderItemRepository,
            order_repository::OrderRepository, tab_repository::TabRepository,
        },
    };
    use uuid::Uuid;

    // Validate authentication
    let auth = validate_auth(&access_token).await?;

    let tab_uuid = Uuid::parse_str(&request.tab_id)
        .map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get tab and validate tenant isolation
    let tab = TabRepository::find_by_id(pool, tab_uuid)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Comanda não encontrada"))?;

    if tab.tenant_id != auth.require_tenant()? {
        return Err(ServerFnError::new("Comanda não encontrada"));
    }

    // Validate tab is open
    if tab.status != "open" {
        return Err(ServerFnError::new(
            "Comanda não está aberta para novos pedidos",
        ));
    }

    // Calculate subtotal and validate items
    let mut subtotal = Decimal::ZERO;
    let mut validated_items = Vec::new();

    for item_req in &request.items {
        let menu_item_uuid = Uuid::parse_str(&item_req.menu_item_id)
            .map_err(|_| ServerFnError::new("ID de item do menu inválido"))?;

        let menu_item = menu_item_repository::find_by_id(pool, menu_item_uuid)
            .await
            .map_err(|e| ServerFnError::new(format!("Erro ao buscar item: {}", e)))?
            .ok_or_else(|| ServerFnError::new("Item do menu não encontrado"))?;

        if !menu_item.is_available {
            return Err(ServerFnError::new(format!(
                "Item '{}' não está disponível",
                menu_item.name_pt
            )));
        }

        let item_total = menu_item.price * Decimal::from(item_req.quantity);
        subtotal += item_total;

        validated_items.push((
            menu_item_uuid,
            menu_item,
            item_req.quantity,
            item_req.notes.clone(),
            item_total,
        ));
    }

    // Create order
    use crate::server::repositories::order_repository::CreateOrderParams;

    let order = OrderRepository::create(
        pool,
        CreateOrderParams {
            tenant_id: tab.tenant_id,
            unit_id: tab.unit_id,
            tab_id: Some(tab_uuid),
            table_id: tab.current_table_id,
            area_id: tab.current_area_id,
            customer_name: tab.customer_name.as_deref(),
            customer_phone: tab.customer_phone.as_deref(),
            notes: request.notes.as_deref(),
            subtotal,
            total: subtotal, // total = subtotal for now
            attendant_id: None,
        },
    )
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao criar pedido: {}", e)))?;

    // Create order items
    let mut item_responses = Vec::new();

    for (menu_item_id, menu_item, quantity, notes, item_total) in validated_items {
        let destination = if menu_item.destination.is_empty() {
            "kitchen"
        } else {
            &menu_item.destination
        };

        let order_item = OrderItemRepository::create(
            pool,
            order.id,
            menu_item_id,
            quantity,
            menu_item.price,
            item_total,
            notes.as_deref(),
            destination,
        )
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao criar item: {}", e)))?;

        item_responses.push(OrderItemResponse {
            id: order_item.id.to_string(),
            menu_item_id: menu_item_id.to_string(),
            menu_item_name: menu_item.name_pt,
            quantity,
            unit_price: menu_item.price,
            total_price: item_total,
            notes,
            status: OrderStatus::Pending,
            destination: OrderDestination::from_str(destination).unwrap_or_default(),
        });
    }

    // Update tab subtotal
    let new_subtotal = tab.subtotal + subtotal;
    TabRepository::update_subtotal(pool, tab_uuid, new_subtotal)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atualizar comanda: {}", e)))?;

    let destination = calculate_order_destination(&item_responses);

    // Get table info from tab
    let table_info = get_table_info_from_tab(pool, &tab).await;

    // Broadcast KDS event for new order
    // Note: We need to build KdsOrderEvent from the order data
    // For now, we'll broadcast a simple OrderNew event
    // The KDS panel will fetch full order details via get_kds_orders
    #[cfg(feature = "server")]
    {
        use crate::server::functions::kds::{
            KdsEvent, KdsItemEvent, KdsOrderEvent, broadcast_kds_event,
        };

        let kds_items: Vec<KdsItemEvent> = item_responses
            .iter()
            .map(|item| KdsItemEvent {
                id: item.id.clone(),
                name: item.menu_item_name.clone(),
                quantity: item.quantity,
                status: item.status.to_string(),
                notes: item.notes.clone(),
                destination: item.destination.to_string(),
            })
            .collect();

        let kds_order = KdsOrderEvent {
            id: order.id.to_string(),
            order_number: order.order_number,
            status: "pending".to_string(),
            destination: destination.to_string(),
            table_number: table_info.table_number,
            table_name: table_info.table_name.clone(),
            customer_name: tab.customer_name.clone(),
            items: kds_items,
            created_at: order
                .created_at
                .map(|dt| dt.to_rfc3339())
                .unwrap_or_default(),
            elapsed_minutes: 0,
        };

        broadcast_kds_event(tab.unit_id, KdsEvent::OrderNew(kds_order)).await;
    }

    Ok(OrderResponse {
        id: order.id.to_string(),
        tab_id: request.tab_id,
        order_number: order.order_number,
        status: OrderStatus::Pending,
        destination,
        items: item_responses,
        notes: request.notes,
        subtotal,
        created_at: order
            .created_at
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_default(),
        updated_at: order
            .updated_at
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_default(),
        table_number: table_info.table_number,
        table_name: table_info.table_name,
        customer_name: tab.customer_name,
    })
}

/// Update order status (for waiter - mainly to mark as delivered)
#[server]
pub async fn update_order_status(
    access_token: String,
    order_id: String,
    request: UpdateOrderStatusRequest,
) -> Result<OrderResponse, ServerFnError> {
    use crate::server::{
        db::get_pool,
        repositories::{
            order_item_repository::OrderItemRepository, order_repository::OrderRepository,
            tab_repository::TabRepository,
        },
    };
    use uuid::Uuid;

    // Validate authentication
    let auth = validate_auth(&access_token).await?;

    let order_uuid =
        Uuid::parse_str(&order_id).map_err(|_| ServerFnError::new("ID de pedido inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get current order and validate tenant isolation
    let current = OrderRepository::find_by_id(pool, order_uuid)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar pedido: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Pedido não encontrado"))?;

    if current.tenant_id != auth.require_tenant()? {
        return Err(ServerFnError::new("Pedido não encontrado"));
    }

    let current_status = OrderStatus::from_str(&current.status).unwrap_or(OrderStatus::Pending);

    // Validate transition
    if !current_status.can_transition_to(request.status) {
        return Err(ServerFnError::new(format!(
            "Transição de status inválida: {} -> {}",
            current_status.as_str(),
            request.status.as_str()
        )));
    }

    // Update order status
    let order = OrderRepository::update_status(pool, order_uuid, request.status.as_str())
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atualizar pedido: {}", e)))?;

    // Get items
    let items = OrderItemRepository::find_by_order_with_menu_item(pool, order.id)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar itens: {}", e)))?;

    let item_responses: Vec<OrderItemResponse> = items
        .into_iter()
        .map(|item| OrderItemResponse {
            id: item.id.to_string(),
            menu_item_id: item.menu_item_id.to_string(),
            menu_item_name: if item.menu_item_name.is_empty() {
                "Item".to_string()
            } else {
                item.menu_item_name.clone()
            },
            quantity: item.quantity,
            unit_price: item.unit_price,
            total_price: item.total_price,
            notes: item.notes,
            status: OrderStatus::from_str(&item.status).unwrap_or(OrderStatus::Pending),
            destination: OrderDestination::from_str(&item.destination).unwrap_or_default(),
        })
        .collect();

    let destination = calculate_order_destination(&item_responses);

    // Get table info from tab if available
    let (table_number, table_name) = if let Some(tab_id) = order.tab_id {
        if let Ok(Some(tab)) = TabRepository::find_by_id(pool, tab_id).await {
            let info = get_table_info_from_tab(pool, &tab).await;
            (info.table_number, info.table_name)
        } else {
            (None, None)
        }
    } else {
        (None, None)
    };

    Ok(OrderResponse {
        id: order.id.to_string(),
        tab_id: order.tab_id.map(|id| id.to_string()).unwrap_or_default(),
        order_number: order.order_number,
        status: request.status,
        destination,
        items: item_responses,
        notes: order.notes,
        subtotal: order.subtotal,
        created_at: order
            .created_at
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_default(),
        updated_at: order
            .updated_at
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_default(),
        table_number,
        table_name,
        customer_name: order.customer_name,
    })
}

/// Get orders summary for a tab
#[server]
pub async fn get_tab_orders_summary(
    access_token: String,
    tab_id: String,
) -> Result<TabOrdersSummary, ServerFnError> {
    use crate::server::{
        db::get_pool,
        models::OrderFilter,
        repositories::{order_repository::OrderRepository, tab_repository::TabRepository},
    };
    use uuid::Uuid;

    // Validate authentication
    let auth = validate_auth(&access_token).await?;

    let tab_uuid =
        Uuid::parse_str(&tab_id).map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get tab and validate tenant isolation
    let tab = TabRepository::find_by_id(pool, tab_uuid)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Comanda não encontrada"))?;

    if tab.tenant_id != auth.require_tenant()? {
        return Err(ServerFnError::new("Comanda não encontrada"));
    }

    // Get all orders for tab
    let filter = OrderFilter::default();
    let orders = OrderRepository::list_by_tab(pool, tab_uuid, tab.tenant_id, &filter)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar pedidos: {}", e)))?;

    let total_orders = orders.len() as i32;
    let mut pending_orders = 0;
    let mut preparing_orders = 0;
    let mut ready_orders = 0;
    let mut delivered_orders = 0;
    let mut total_amount = Decimal::ZERO;

    for order in orders {
        total_amount += order.total;
        match order.status.as_str() {
            "pending" => pending_orders += 1,
            "confirmed" | "preparing" => preparing_orders += 1,
            "ready" => ready_orders += 1,
            "delivered" => delivered_orders += 1,
            _ => {}
        }
    }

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
#[server]
pub async fn get_orders_summary(
    access_token: String,
    unit_id: String,
) -> Result<OrdersSummary, ServerFnError> {
    let orders = get_active_orders(access_token, unit_id).await?;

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
