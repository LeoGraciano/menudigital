//! KDS Service
//!
//! Business logic for KDS stations, print jobs, and KDS view operations.

use chrono::Utc;
use sqlx::PgPool;
use std::collections::HashMap;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::kds_station::{
    CreateKdsStationRequest, KdsStation, KdsStationQuery, UpdateKdsStationRequest,
};
use crate::server::models::kds_view::{
    calculate_color_index, format_customer_reference, ExpeditionGroupResponse,
    ExpeditionOrderResponse, ExpeditionResponse, KdsConfigResponse, KdsOrderItemDetail,
    KdsOrderItemGroup, KdsOrderResponse, KdsOrdersResponse, KdsOrdersSummary,
    KdsStationOrdersQuery, KdsUpdateItemStatusRequest, KdsUpdateOrderStatusRequest, TimeStatus,
};
use crate::server::models::print_job::{CreatePrintJobRequest, PrintJob, PrintJobQuery, PrintJobStatus};
use crate::server::models::OrderStatus;
use crate::server::repositories::kds_view_repository::KdsViewRepository;
use crate::server::repositories::{kds_station_repository, print_job_repository};
use crate::server::services::validate_unit_belongs_to_tenant;
use crate::server::websocket::kds_hub::KdsHub;

// ============================================================================
// KDS Station Operations
// ============================================================================

/// Create a new KDS station
pub async fn create_station(
    pool: &PgPool,
    tenant_id: Uuid,
    payload: CreateKdsStationRequest,
) -> AppResult<KdsStation> {
    // Validate unit belongs to tenant
    validate_unit_belongs_to_tenant(pool, payload.unit_id, tenant_id).await?;

    // Validate name is not empty
    if payload.name.trim().is_empty() {
        return Err(AppError::Validation("Station name is required".to_string()));
    }

    // Validate timing configuration
    if payload.warning_minutes <= 0 {
        return Err(AppError::Validation(
            "Warning minutes must be positive".to_string(),
        ));
    }

    if payload.critical_minutes <= payload.warning_minutes {
        return Err(AppError::Validation(
            "Critical minutes must be greater than warning minutes".to_string(),
        ));
    }

    kds_station_repository::create(pool, tenant_id, &payload).await
}

/// Get KDS station by ID
pub async fn get_station(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<KdsStation> {
    kds_station_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("KDS station not found".to_string()))
}

/// List KDS stations for a tenant
pub async fn list_stations(
    pool: &PgPool,
    tenant_id: Uuid,
    query: KdsStationQuery,
) -> AppResult<Vec<KdsStation>> {
    // Validate unit if provided
    if let Some(unit_id) = query.unit_id {
        validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;
    }

    kds_station_repository::find_by_tenant(pool, tenant_id, &query).await
}

/// List active KDS stations for a unit
pub async fn list_active_stations_by_unit(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
) -> AppResult<Vec<KdsStation>> {
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;
    kds_station_repository::find_active_by_unit(pool, tenant_id, unit_id).await
}

/// Update a KDS station
pub async fn update_station(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    payload: UpdateKdsStationRequest,
) -> AppResult<KdsStation> {
    // Verify station exists
    let existing = get_station(pool, id, tenant_id).await?;

    // Validate name if being updated
    if let Some(ref name) = payload.name {
        if name.trim().is_empty() {
            return Err(AppError::Validation(
                "Station name cannot be empty".to_string(),
            ));
        }
    }

    // Validate timing configuration if being updated
    let warning = payload
        .warning_minutes
        .unwrap_or(existing.warning_minutes.unwrap_or(15));
    let critical = payload
        .critical_minutes
        .unwrap_or(existing.critical_minutes.unwrap_or(25));

    if warning <= 0 {
        return Err(AppError::Validation(
            "Warning minutes must be positive".to_string(),
        ));
    }

    if critical <= warning {
        return Err(AppError::Validation(
            "Critical minutes must be greater than warning minutes".to_string(),
        ));
    }

    kds_station_repository::update(
        pool,
        id,
        tenant_id,
        payload.name.as_deref(),
        payload.station_type.as_ref(),
        payload.category_filter.as_ref(),
        payload.warning_minutes,
        payload.critical_minutes,
        payload.is_active,
    )
    .await
}

/// Activate a KDS station
pub async fn activate_station(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<KdsStation> {
    let _existing = get_station(pool, id, tenant_id).await?;
    kds_station_repository::update_status(pool, id, tenant_id, true).await
}

/// Deactivate a KDS station
pub async fn deactivate_station(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<KdsStation> {
    let _existing = get_station(pool, id, tenant_id).await?;
    kds_station_repository::update_status(pool, id, tenant_id, false).await
}

/// Delete a KDS station
pub async fn delete_station(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<()> {
    let _existing = get_station(pool, id, tenant_id).await?;
    kds_station_repository::delete(pool, id, tenant_id).await
}

// ============================================================================
// Print Job Operations
// ============================================================================

/// Create a new print job
pub async fn create_print_job(
    pool: &PgPool,
    tenant_id: Uuid,
    payload: CreatePrintJobRequest,
) -> AppResult<PrintJob> {
    // Validate unit belongs to tenant
    validate_unit_belongs_to_tenant(pool, payload.unit_id, tenant_id).await?;

    // Validate printer name is not empty
    if payload.printer_name.trim().is_empty() {
        return Err(AppError::Validation("Printer name is required".to_string()));
    }

    // Validate content is not empty
    if payload.content.trim().is_empty() {
        return Err(AppError::Validation(
            "Print content is required".to_string(),
        ));
    }

    print_job_repository::create(pool, tenant_id, &payload).await
}

/// Get print job by ID
pub async fn get_print_job(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<PrintJob> {
    print_job_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Print job not found".to_string()))
}

/// List print jobs for a tenant
pub async fn list_print_jobs(
    pool: &PgPool,
    tenant_id: Uuid,
    query: PrintJobQuery,
) -> AppResult<Vec<PrintJob>> {
    // Validate unit if provided
    if let Some(unit_id) = query.unit_id {
        validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;
    }

    print_job_repository::find_by_tenant(pool, tenant_id, &query).await
}

/// Get pending print jobs for a unit (for printer polling)
pub async fn get_pending_print_jobs(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
) -> AppResult<Vec<PrintJob>> {
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;
    print_job_repository::find_pending_by_unit(pool, tenant_id, unit_id).await
}

/// Get print jobs for an order
pub async fn get_print_jobs_by_order(
    pool: &PgPool,
    tenant_id: Uuid,
    order_id: Uuid,
) -> AppResult<Vec<PrintJob>> {
    print_job_repository::find_by_order(pool, tenant_id, order_id).await
}

/// Mark print job as printing
pub async fn mark_job_printing(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<PrintJob> {
    let existing = get_print_job(pool, id, tenant_id).await?;

    // Can only mark as printing if pending
    if existing.status.as_deref() != Some("pending") {
        return Err(AppError::Conflict(
            "Only pending jobs can be marked as printing".to_string(),
        ));
    }

    print_job_repository::mark_as_printing(pool, id, tenant_id).await
}

/// Mark print job as printed
pub async fn mark_job_printed(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<PrintJob> {
    let existing = get_print_job(pool, id, tenant_id).await?;

    // Can only mark as printed if printing or pending
    let status = existing.status.as_deref();
    if status != Some("printing") && status != Some("pending") {
        return Err(AppError::Conflict(
            "Only printing or pending jobs can be marked as printed".to_string(),
        ));
    }

    print_job_repository::mark_as_printed(pool, id, tenant_id).await
}

/// Mark print job as failed
pub async fn mark_job_failed(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    error_message: &str,
) -> AppResult<PrintJob> {
    let _existing = get_print_job(pool, id, tenant_id).await?;
    print_job_repository::mark_as_failed(pool, id, tenant_id, error_message).await
}

/// Retry a failed print job
pub async fn retry_print_job(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<PrintJob> {
    let existing = get_print_job(pool, id, tenant_id).await?;

    // Can only retry failed jobs
    if existing.status.as_deref() != Some("failed") {
        return Err(AppError::Conflict(
            "Only failed jobs can be retried".to_string(),
        ));
    }

    print_job_repository::retry(pool, id, tenant_id).await
}

/// Delete a print job
pub async fn delete_print_job(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<()> {
    let _existing = get_print_job(pool, id, tenant_id).await?;
    print_job_repository::delete(pool, id, tenant_id).await
}

/// Get print job statistics for a unit
pub async fn get_print_job_stats(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
) -> AppResult<PrintJobStats> {
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    let pending =
        print_job_repository::count_by_status(pool, tenant_id, unit_id, "pending").await?;
    let printing =
        print_job_repository::count_by_status(pool, tenant_id, unit_id, "printing").await?;
    let printed =
        print_job_repository::count_by_status(pool, tenant_id, unit_id, "printed").await?;
    let failed = print_job_repository::count_by_status(pool, tenant_id, unit_id, "failed").await?;

    Ok(PrintJobStats {
        pending,
        printing,
        printed,
        failed,
    })
}

/// Print job statistics
#[derive(Debug, serde::Serialize)]
pub struct PrintJobStats {
    pub pending: i64,
    pub printing: i64,
    pub printed: i64,
    pub failed: i64,
}

/// Cleanup old printed jobs
pub async fn cleanup_old_jobs(pool: &PgPool, days: i32) -> AppResult<u64> {
    print_job_repository::delete_old_printed(pool, days).await
}

// ============================================================================
// KDS View Operations (Kitchen Panel, Expedition)
// ============================================================================

/// Color palette size for item coloring
const COLOR_PALETTE_SIZE: u32 = 8;

/// Get orders for a KDS station (kitchen panel)
pub async fn get_orders_for_station(
    pool: &PgPool,
    station_id: Uuid,
    tenant_id: Uuid,
    query: &KdsStationOrdersQuery,
) -> AppResult<KdsOrdersResponse> {
    // Get station to retrieve unit_id and filters
    let station = get_station(pool, station_id, tenant_id).await?;
    let unit_id = station.unit_id;

    // Get time configuration
    let config = get_kds_config(pool, unit_id).await?;

    // Build destination filter from station type
    let destination_filter = match station.station_type.as_str() {
        "kitchen" => Some("kitchen"),
        "bar" => Some("bar"),
        _ => None, // "expedition" and "general" see all
    };

    // Get category filter from station
    let category_filter = station.category_filter.as_deref();

    // Fetch orders
    let limit = query.limit.unwrap_or(50);
    let order_rows = KdsViewRepository::find_orders_for_station(
        pool,
        unit_id,
        tenant_id,
        query.status.as_deref(),
        destination_filter,
        category_filter,
        limit,
    )
    .await?;

    if order_rows.is_empty() {
        return Ok(KdsOrdersResponse {
            orders: vec![],
            summary: KdsOrdersSummary {
                total_confirmed: 0,
                total_preparing: 0,
                oldest_minutes: 0,
            },
        });
    }

    // Get order IDs for item fetching
    let order_ids: Vec<Uuid> = order_rows.iter().map(|o| o.id).collect();

    // Fetch items for all orders
    let item_rows =
        KdsViewRepository::find_order_items_for_orders(pool, &order_ids, destination_filter)
            .await?;

    // Group items by order
    let mut items_by_order: HashMap<Uuid, Vec<_>> = HashMap::new();
    for item in item_rows {
        items_by_order
            .entry(item.order_id)
            .or_default()
            .push(item);
    }

    // Build response
    let now = Utc::now();
    let mut orders = Vec::with_capacity(order_rows.len());

    for order_row in order_rows {
        // Calculate elapsed time from confirmed_at or created_at
        let reference_time = order_row.confirmed_at.unwrap_or(order_row.created_at);
        let elapsed_minutes = (now - reference_time).num_minutes();

        // Calculate time status
        let time_status = TimeStatus::from_elapsed(
            elapsed_minutes,
            config.warning_minutes,
            config.critical_minutes,
        );

        // Format customer reference
        let customer_reference = format_customer_reference(
            order_row.table_number,
            order_row.table_name.as_deref(),
            order_row.customer_name.as_deref(),
        );

        // Group items by menu_item for batch preparation view
        let order_items = items_by_order.remove(&order_row.id).unwrap_or_default();
        let item_groups = group_items_for_kds(order_items);

        orders.push(KdsOrderResponse {
            id: order_row.id,
            order_number: order_row.order_number,
            status: order_row.status,
            customer_reference,
            elapsed_minutes,
            time_status,
            notes: order_row.notes,
            items: item_groups,
            created_at: order_row.created_at,
            confirmed_at: order_row.confirmed_at,
        });
    }

    // Get summary
    let (confirmed_count, preparing_count) =
        KdsViewRepository::count_orders_by_status(pool, unit_id, tenant_id).await?;

    let oldest_timestamp =
        KdsViewRepository::get_oldest_order_timestamp(pool, unit_id, tenant_id).await?;

    let oldest_minutes = oldest_timestamp
        .map(|t| (now - t).num_minutes())
        .unwrap_or(0);

    Ok(KdsOrdersResponse {
        orders,
        summary: KdsOrdersSummary {
            total_confirmed: confirmed_count,
            total_preparing: preparing_count,
            oldest_minutes,
        },
    })
}

/// Get orders for expedition view (cumim/waiter panel)
pub async fn get_expedition_orders(
    pool: &PgPool,
    unit_id: Uuid,
    tenant_id: Uuid,
    table_filter: Option<Uuid>,
    limit: Option<i64>,
) -> AppResult<ExpeditionResponse> {
    // Validate unit belongs to tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    let limit = limit.unwrap_or(50);
    let order_rows =
        KdsViewRepository::find_expedition_orders(pool, unit_id, tenant_id, table_filter, limit)
            .await?;

    if order_rows.is_empty() {
        return Ok(ExpeditionResponse {
            groups: vec![],
            total_ready_orders: 0,
        });
    }

    let now = Utc::now();

    // Group orders by table
    let mut groups_map: HashMap<Option<Uuid>, Vec<_>> = HashMap::new();
    for order in &order_rows {
        groups_map
            .entry(order.table_id)
            .or_default()
            .push(order);
    }

    let mut groups = Vec::new();

    for (_table_id, table_orders) in groups_map {
        // Get table info from first order (clone values before iterating)
        let first = &table_orders[0];
        let table_number = first.table_number;
        let table_name = first.table_name.clone();
        let customer_reference = format_customer_reference(
            first.table_number,
            first.table_name.as_deref(),
            first.customer_name.as_deref(),
        );

        let mut expedition_orders = Vec::new();
        let mut oldest_ready_minutes: i64 = 0;
        let mut total_items: i32 = 0;

        for order in table_orders.into_iter() {
            // Calculate ready since
            let ready_since = order
                .ready_at
                .map(|t| (now - t).num_minutes())
                .unwrap_or(0);

            if ready_since > oldest_ready_minutes {
                oldest_ready_minutes = ready_since;
            }

            // Get items summary
            let items_summary = KdsViewRepository::get_items_summary(pool, order.id).await?;

            // Count items (rough estimate from summary)
            total_items += items_summary.matches(',').count() as i32 + 1;

            expedition_orders.push(ExpeditionOrderResponse {
                id: order.id,
                order_number: order.order_number,
                ready_since_minutes: ready_since,
                items_summary,
                ready_at: order.ready_at,
            });
        }

        groups.push(ExpeditionGroupResponse {
            table_number,
            table_name,
            customer_reference,
            orders: expedition_orders,
            oldest_ready_minutes,
            total_items,
        });
    }

    // Sort groups by oldest_ready_minutes descending (most urgent first)
    groups.sort_by(|a, b| b.oldest_ready_minutes.cmp(&a.oldest_ready_minutes));

    Ok(ExpeditionResponse {
        groups,
        total_ready_orders: order_rows.len() as i64,
    })
}

/// Get KDS configuration for a unit (with cascade from tenant)
pub async fn get_kds_config(pool: &PgPool, unit_id: Uuid) -> AppResult<KdsConfigResponse> {
    let config_row = KdsViewRepository::get_time_config(pool, unit_id).await?;
    Ok(config_row.to_response())
}

/// Update order status via KDS (with reversion support)
pub async fn update_order_status_kds(
    pool: &PgPool,
    order_id: Uuid,
    tenant_id: Uuid,
    request: &KdsUpdateOrderStatusRequest,
    kds_hub: Option<&KdsHub>,
) -> AppResult<String> {
    // Parse new status
    let new_status: OrderStatus = request
        .status
        .parse()
        .map_err(|_| AppError::Validation(format!("Invalid status: {}", request.status)))?;

    // Get current order to validate transition
    let current = crate::server::repositories::order_repository::OrderRepository::find_by_id_and_tenant(
        pool, order_id, tenant_id,
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Order not found".to_string()))?;

    let current_status: OrderStatus = current
        .status
        .parse()
        .map_err(|_| AppError::Internal("Invalid current status".to_string()))?;

    // Validate transition
    if !current_status.can_transition_to(new_status) {
        return Err(AppError::Conflict(format!(
            "Cannot transition from {} to {}",
            current_status, new_status
        )));
    }

    let old_status = current.status.clone();

    // Update status
    let updated =
        KdsViewRepository::update_order_status(pool, order_id, tenant_id, &request.status)
            .await?
            .ok_or_else(|| AppError::NotFound("Order not found".to_string()))?;

    // Broadcast WebSocket event
    if let Some(hub) = kds_hub {
        hub.broadcast_order_status_changed(
            current.unit_id,
            order_id,
            old_status,
            updated.status.clone(),
        )
        .await;
    }

    Ok(updated.status)
}

/// Update order item status via KDS
pub async fn update_item_status_kds(
    pool: &PgPool,
    item_id: Uuid,
    tenant_id: Uuid,
    request: &KdsUpdateItemStatusRequest,
    kds_hub: Option<&KdsHub>,
) -> AppResult<Uuid> {
    // Validate status
    let valid_statuses = ["pending", "preparing", "ready", "delivered", "cancelled"];
    if !valid_statuses.contains(&request.status.as_str()) {
        return Err(AppError::Validation(format!(
            "Invalid item status: {}",
            request.status
        )));
    }

    // Get order info before update (for unit_id)
    let order_item = crate::server::repositories::order_item_repository::OrderItemRepository::find_by_id(pool, item_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Order item not found".to_string()))?;

    let order = crate::server::repositories::order_repository::OrderRepository::find_by_id(pool, order_item.order_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Order not found".to_string()))?;

    // Update item and get order_id
    let order_id =
        KdsViewRepository::update_item_status(pool, item_id, tenant_id, &request.status)
            .await?
            .ok_or_else(|| AppError::NotFound("Order item not found".to_string()))?;

    // Broadcast WebSocket event
    if let Some(hub) = kds_hub {
        hub.broadcast_item_status_changed(
            order.unit_id,
            order_id,
            item_id,
            request.status.clone(),
        )
        .await;
    }

    Ok(order_id)
}

/// Helper: Group order items by menu_item for batch preparation view
fn group_items_for_kds(
    items: Vec<crate::server::models::KdsOrderItemRow>,
) -> Vec<KdsOrderItemGroup> {
    let mut groups: HashMap<Uuid, KdsOrderItemGroup> = HashMap::new();

    for item in items {
        let group = groups.entry(item.menu_item_id).or_insert_with(|| {
            let color_index = calculate_color_index(item.menu_item_id, COLOR_PALETTE_SIZE);
            KdsOrderItemGroup {
                menu_item_id: item.menu_item_id,
                menu_item_name: item.menu_item_name.clone(),
                total_quantity: 0,
                color_index,
                destination: item.destination.clone(),
                items: vec![],
            }
        });

        group.total_quantity += item.quantity;
        group.items.push(KdsOrderItemDetail {
            id: item.id,
            quantity: item.quantity,
            notes: item.notes,
            status: item.status,
        });
    }

    let mut result: Vec<_> = groups.into_values().collect();
    result.sort_by(|a, b| a.menu_item_name.cmp(&b.menu_item_name));
    result
}
