//! Order Service
//!
//! Business logic for order operations.

use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::{
    CancelOrderRequest, CreateOrderRequest, OrderFilter, OrderItemResponse, OrderListResponse,
    OrderPagination, OrderResponse, OrderStatus, OrderWithItemsResponse, UpdateOrderItemRequest,
    UpdateOrderStatusRequest,
};
use crate::server::repositories::menu_item_repository;
use crate::server::repositories::order_item_repository::OrderItemRepository;
use crate::server::repositories::order_repository::OrderRepository;
use crate::server::repositories::tab_repository::TabRepository;
use crate::server::repositories::unit_repository;

pub struct OrderService;

impl OrderService {
    /// Create a new order in a tab
    pub async fn create_order(
        pool: &PgPool,
        tab_id: Uuid,
        tenant_id: Uuid,
        user_id: Uuid,
        req: CreateOrderRequest,
    ) -> AppResult<OrderWithItemsResponse> {
        // Validate request has items
        if req.items.is_empty() {
            return Err(AppError::BadRequest(
                "Order must have at least one item".to_string(),
            ));
        }

        // Validate tab exists and belongs to tenant
        let tab = TabRepository::find_by_id_and_tenant(pool, tab_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Tab not found".to_string()))?;

        // Validate tab is open
        if tab.status != "open" {
            return Err(AppError::BadRequest(
                "Cannot create order in a tab that is not open".to_string(),
            ));
        }

        // Validate unit is active
        let unit = unit_repository::find_by_id_any_tenant(pool, tab.unit_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Unit not found".to_string()))?;

        if !unit.is_active {
            return Err(AppError::BadRequest(
                "Cannot create order in an inactive unit".to_string(),
            ));
        }

        // Calculate totals and validate menu items
        let mut subtotal = Decimal::ZERO;
        let mut has_kitchen = false;
        let mut has_bar = false;

        // First pass: validate all items and calculate totals
        let mut validated_items = Vec::new();
        for item_input in &req.items {
            if item_input.quantity <= 0 {
                return Err(AppError::BadRequest(
                    "Item quantity must be greater than zero".to_string(),
                ));
            }

            let menu_item = menu_item_repository::find_by_id_and_tenant(
                pool,
                item_input.menu_item_id,
                tenant_id,
            )
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("Menu item {} not found", item_input.menu_item_id))
            })?;

            if !menu_item.is_available {
                return Err(AppError::BadRequest(format!(
                    "Menu item '{}' is not available",
                    menu_item.name_pt
                )));
            }

            // Use promotional price if available
            let unit_price = menu_item.promotional_price.unwrap_or(menu_item.price);
            let total_price = unit_price * Decimal::from(item_input.quantity);
            subtotal += total_price;

            // Track destinations
            let destination = menu_item.destination.as_str();
            match destination {
                "kitchen" => has_kitchen = true,
                "bar" => has_bar = true,
                "both" => {
                    has_kitchen = true;
                    has_bar = true;
                }
                _ => has_kitchen = true, // default
            }

            validated_items.push((menu_item, item_input, unit_price, total_price));
        }

        // Determine order destination
        let _order_destination = if has_kitchen && has_bar {
            "both"
        } else if has_bar {
            "bar"
        } else {
            "kitchen"
        };

        // Create order
        // Note: order_context constraint requires table_id XOR tab_id
        // When creating for a tab, we pass tab_id and NULL for table_id
        let order = OrderRepository::create(
            pool,
            crate::server::repositories::order_repository::CreateOrderParams {
                tenant_id,
                unit_id: tab.unit_id,
                tab_id: Some(tab_id),
                table_id: None, // table_id must be NULL when tab_id is set (constraint order_context)
                area_id: tab.current_area_id,
                customer_name: req.customer_name.as_deref(),
                customer_phone: None,
                notes: req.notes.as_deref(),
                subtotal,
                total: subtotal, // total = subtotal for now (no fees on orders)
                attendant_id: Some(user_id),
            },
        )
        .await?;

        // Create order items
        let mut item_responses = Vec::new();
        for (menu_item, item_input, unit_price, total_price) in validated_items {
            let destination = menu_item.destination.as_str();
            let item_destination = if destination == "both" {
                "kitchen"
            } else {
                destination
            };

            let order_item = OrderItemRepository::create(
                pool,
                order.id,
                menu_item.id,
                item_input.quantity,
                unit_price,
                total_price,
                item_input.notes.as_deref(),
                item_destination,
            )
            .await?;

            item_responses.push(OrderItemResponse::from(order_item));
        }

        // Update tab subtotal
        Self::update_tab_subtotal(pool, tab_id).await?;

        Ok(OrderWithItemsResponse {
            order: OrderResponse::from(order),
            items: item_responses,
        })
    }

    /// Get order by ID
    pub async fn get_order(
        pool: &PgPool,
        id: Uuid,
        tenant_id: Uuid,
    ) -> AppResult<OrderWithItemsResponse> {
        let order = OrderRepository::find_by_id_and_tenant(pool, id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Order not found".to_string()))?;

        let items = OrderItemRepository::find_by_order_with_menu_item(pool, id).await?;

        let mut item_responses = Vec::new();
        for item in items {
            let customizations = OrderItemRepository::find_customizations(pool, item.id).await?;
            let cust_responses = if customizations.is_empty() {
                None
            } else {
                Some(customizations.into_iter().map(|c| c.into()).collect())
            };
            item_responses.push(item.into_response(cust_responses));
        }

        Ok(OrderWithItemsResponse {
            order: OrderResponse::from(order),
            items: item_responses,
        })
    }

    /// List orders by tab
    pub async fn list_by_tab(
        pool: &PgPool,
        tab_id: Uuid,
        tenant_id: Uuid,
        filter: OrderFilter,
    ) -> AppResult<OrderListResponse> {
        // Validate tab exists
        let _tab = TabRepository::find_by_id_and_tenant(pool, tab_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Tab not found".to_string()))?;

        let orders = OrderRepository::list_by_tab(pool, tab_id, tenant_id, &filter).await?;
        let total = OrderRepository::count_by_tab(pool, tab_id, tenant_id, &filter).await?;

        Ok(OrderListResponse {
            orders,
            pagination: OrderPagination {
                total,
                limit: filter.limit.unwrap_or(50),
                offset: filter.offset.unwrap_or(0),
            },
        })
    }

    /// Update order status
    pub async fn update_status(
        pool: &PgPool,
        id: Uuid,
        tenant_id: Uuid,
        user_role: &str,
        req: UpdateOrderStatusRequest,
    ) -> AppResult<OrderResponse> {
        let order = OrderRepository::find_by_id_and_tenant(pool, id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Order not found".to_string()))?;

        let current_status: OrderStatus = order
            .status
            .parse()
            .map_err(|_| AppError::Internal("Invalid order status in database".to_string()))?;

        let new_status: OrderStatus = req
            .status
            .parse()
            .map_err(|_| AppError::BadRequest(format!("Invalid status: {}", req.status)))?;

        // Validate transition is allowed
        if !current_status.can_transition_to(new_status) {
            return Err(AppError::BadRequest(format!(
                "Cannot transition from {} to {}",
                current_status, new_status
            )));
        }

        // Validate role permissions for specific transitions
        match new_status {
            OrderStatus::Confirmed => {
                // Waiter, manager, admin can confirm
                if !matches!(
                    user_role,
                    "super_admin" | "staff_admin" | "tenant_admin" | "manager" | "waiter"
                ) {
                    return Err(AppError::Forbidden(
                        "Only waiters or managers can confirm orders".to_string(),
                    ));
                }
            }
            OrderStatus::Preparing | OrderStatus::Ready => {
                // Kitchen staff can update to preparing/ready
                if !matches!(
                    user_role,
                    "super_admin" | "staff_admin" | "tenant_admin" | "manager" | "kitchen"
                ) {
                    return Err(AppError::Forbidden(
                        "Only kitchen staff can update preparation status".to_string(),
                    ));
                }
            }
            OrderStatus::Delivered => {
                // Waiter, manager can mark as delivered
                if !matches!(
                    user_role,
                    "super_admin" | "staff_admin" | "tenant_admin" | "manager" | "waiter"
                ) {
                    return Err(AppError::Forbidden(
                        "Only waiters or managers can mark orders as delivered".to_string(),
                    ));
                }
            }
            OrderStatus::Cancelled | OrderStatus::Rejected => {
                // Only manager+ can cancel/reject
                if !matches!(
                    user_role,
                    "super_admin" | "staff_admin" | "tenant_admin" | "manager"
                ) {
                    return Err(AppError::Forbidden(
                        "Only managers can cancel or reject orders".to_string(),
                    ));
                }
            }
            _ => {}
        }

        let updated_order =
            OrderRepository::update_status(pool, id, &new_status.to_string()).await?;

        Ok(OrderResponse::from(updated_order))
    }

    /// Cancel order
    pub async fn cancel_order(
        pool: &PgPool,
        id: Uuid,
        tenant_id: Uuid,
        user_role: &str,
        req: CancelOrderRequest,
    ) -> AppResult<OrderResponse> {
        // Only manager+ can cancel
        if !matches!(
            user_role,
            "super_admin" | "staff_admin" | "tenant_admin" | "manager"
        ) {
            return Err(AppError::Forbidden(
                "Only managers can cancel orders".to_string(),
            ));
        }

        let order = OrderRepository::find_by_id_and_tenant(pool, id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Order not found".to_string()))?;

        let current_status: OrderStatus = order
            .status
            .parse()
            .map_err(|_| AppError::Internal("Invalid order status in database".to_string()))?;

        // Cannot cancel delivered orders
        if current_status == OrderStatus::Delivered {
            return Err(AppError::BadRequest(
                "Cannot cancel a delivered order".to_string(),
            ));
        }

        // Cannot cancel already cancelled orders
        if current_status == OrderStatus::Cancelled {
            return Err(AppError::BadRequest(
                "Order is already cancelled".to_string(),
            ));
        }

        let cancelled_order = OrderRepository::cancel(pool, id, req.reason.as_deref()).await?;

        // Update tab subtotal
        if let Some(tab_id) = order.tab_id {
            Self::update_tab_subtotal(pool, tab_id).await?;
        }

        Ok(OrderResponse::from(cancelled_order))
    }

    /// Update order item
    pub async fn update_item(
        pool: &PgPool,
        order_id: Uuid,
        item_id: Uuid,
        tenant_id: Uuid,
        req: UpdateOrderItemRequest,
    ) -> AppResult<OrderItemResponse> {
        // Validate order exists and belongs to tenant
        let order = OrderRepository::find_by_id_and_tenant(pool, order_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Order not found".to_string()))?;

        // Validate item exists and belongs to order
        let item = OrderItemRepository::find_by_id(pool, item_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Order item not found".to_string()))?;

        if item.order_id != order_id {
            return Err(AppError::NotFound("Order item not found".to_string()));
        }

        // Cannot update items that are in preparing or later stages
        if item.status != "pending" {
            return Err(AppError::BadRequest(
                "Cannot update item that is already being prepared".to_string(),
            ));
        }

        let new_quantity = req.quantity.unwrap_or(item.quantity);
        if new_quantity <= 0 {
            return Err(AppError::BadRequest(
                "Quantity must be greater than zero".to_string(),
            ));
        }

        let new_total_price = item.unit_price * Decimal::from(new_quantity);
        let new_notes = req.notes.as_deref().or(item.notes.as_deref());

        let updated_item = OrderItemRepository::update(
            pool,
            item_id,
            new_quantity,
            item.unit_price,
            new_total_price,
            new_notes,
        )
        .await?;

        // Recalculate order totals
        let order_total = OrderItemRepository::calculate_order_total(pool, order_id).await?;
        OrderRepository::update_totals(pool, order_id, order_total, order_total).await?;

        // Update tab subtotal
        if let Some(tab_id) = order.tab_id {
            Self::update_tab_subtotal(pool, tab_id).await?;
        }

        Ok(OrderItemResponse::from(updated_item))
    }

    /// Cancel order item
    pub async fn cancel_item(
        pool: &PgPool,
        order_id: Uuid,
        item_id: Uuid,
        tenant_id: Uuid,
        user_role: &str,
    ) -> AppResult<OrderItemResponse> {
        // Only manager+ can cancel items
        if !matches!(
            user_role,
            "super_admin" | "staff_admin" | "tenant_admin" | "manager"
        ) {
            return Err(AppError::Forbidden(
                "Only managers can cancel order items".to_string(),
            ));
        }

        // Validate order exists
        let order = OrderRepository::find_by_id_and_tenant(pool, order_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Order not found".to_string()))?;

        // Validate item exists
        let item = OrderItemRepository::find_by_id(pool, item_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Order item not found".to_string()))?;

        if item.order_id != order_id {
            return Err(AppError::NotFound("Order item not found".to_string()));
        }

        // Cannot cancel delivered items
        if item.status == "delivered" {
            return Err(AppError::BadRequest(
                "Cannot cancel a delivered item".to_string(),
            ));
        }

        let cancelled_item = OrderItemRepository::cancel(pool, item_id).await?;

        // Recalculate order totals
        let order_total = OrderItemRepository::calculate_order_total(pool, order_id).await?;
        OrderRepository::update_totals(pool, order_id, order_total, order_total).await?;

        // Update tab subtotal
        if let Some(tab_id) = order.tab_id {
            Self::update_tab_subtotal(pool, tab_id).await?;
        }

        Ok(OrderItemResponse::from(cancelled_item))
    }

    /// Helper: Update tab subtotal based on all non-cancelled orders
    async fn update_tab_subtotal(pool: &PgPool, tab_id: Uuid) -> AppResult<()> {
        // Calculate total from all non-cancelled orders in this tab
        let result: (Decimal,) = sqlx::query_as(
            r#"
            SELECT COALESCE(SUM(total), 0)
            FROM orders
            WHERE tab_id = $1 AND status != 'cancelled'
            "#,
        )
        .bind(tab_id)
        .fetch_one(pool)
        .await?;

        let new_subtotal = result.0;

        // Get tab to recalculate total with fees
        let tab = TabRepository::find_by_id(pool, tab_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Tab not found".to_string()))?;

        // Calculate service fee
        let service_fee = if tab.include_service_fee {
            new_subtotal * tab.service_fee_pct / Decimal::from(100)
        } else {
            Decimal::ZERO
        };

        // Calculate total
        let reservation_fee = if tab.include_reservation_fee {
            tab.reservation_fee
        } else {
            Decimal::ZERO
        };
        let new_total = new_subtotal + service_fee + reservation_fee - tab.discount;

        // Update tab
        sqlx::query(
            r#"
            UPDATE tabs
            SET subtotal = $1, service_fee = $2, total = $3, updated_at = NOW()
            WHERE id = $4
            "#,
        )
        .bind(new_subtotal)
        .bind(service_fee)
        .bind(new_total)
        .bind(tab_id)
        .execute(pool)
        .await?;

        Ok(())
    }
}
