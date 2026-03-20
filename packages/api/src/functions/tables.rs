//! Tables Server Functions
//!
//! Server functions for table management (waiter panel).
//! Uses real database via repositories.

use dioxus::prelude::*;

#[cfg(feature = "server")]
use crate::middleware::auth::extract_auth;
use rust_decimal::Decimal;

#[cfg(feature = "server")]
use std::str::FromStr;

#[cfg(feature = "server")]
use crate::shared::models::tab::TabStatus;
use crate::shared::models::table::{OpenSessionRequest, TableResponse};
#[cfg(feature = "server")]
use crate::shared::models::table::{TableSessionSummary, TableStatus};

/// Get all tables for a unit
#[server]
pub async fn get_tables(
    unit_id: String,
) -> Result<Vec<TableResponse>, ServerFnError> {
    use crate::{
        db::get_pool,
        models::table::TableFilters,
        repositories::{
            order_repository::OrderRepository, tab_repository, table_repository,
            table_session_repository, unit_repository,
        },
    };
    use uuid::Uuid;

    // Validate authentication
    let auth = extract_auth().await?;

    let unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID de unidade inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let filters = TableFilters::default();

    // Get unit and validate tenant isolation
    let unit = unit_repository::find_by_id(pool, unit_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    let tables = table_repository::find_by_unit(pool, unit.tenant_id, unit_uuid, &filters)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar mesas: {}", e)))?;

    let mut responses = Vec::new();

    for table in tables {
        // Check for active session
        let active_session =
            match table_session_repository::find_active_by_table(pool, table.id).await {
                Ok(Some(session)) => {
                    // Get tab info for session
                    let tab_info =
                        tab_repository::TabRepository::find_open_by_session(pool, session.id)
                            .await
                            .ok()
                            .and_then(|tabs| tabs.into_iter().next());

                    let (tab_id, tab_status, total_amount) = if let Some(ref tab) = tab_info {
                        (
                            tab.id.to_string(),
                            TabStatus::from_str(&tab.status).unwrap_or(TabStatus::Open),
                            tab.total,
                        )
                    } else {
                        (session.id.to_string(), TabStatus::Open, Decimal::ZERO)
                    };

                    // Count pending orders
                    let pending_orders = if let Some(ref tab) = tab_info {
                        OrderRepository::count_pending_by_tab(pool, tab.id, unit.tenant_id)
                            .await
                            .unwrap_or(0) as i32
                    } else {
                        0
                    };

                    Some(TableSessionSummary {
                        session_id: session.id.to_string(),
                        tab_id,
                        tab_status,
                        customer_name: session.notes.clone(), // Using notes as customer name for now
                        customer_count: session.guests_count.unwrap_or(1),
                        started_at: session.started_at.to_rfc3339(),
                        total_amount,
                        pending_orders,
                    })
                }
                _ => None,
            };

        // Map table status
        let status = TableStatus::from_str(&table.status).unwrap_or_default();

        let display_name = table
            .display_name
            .clone()
            .unwrap_or_else(|| table.get_display_name());
        responses.push(TableResponse {
            id: table.id.to_string(),
            unit_id: table.unit_id.to_string(),
            number: table.number.parse().unwrap_or(0),
            name: Some(display_name),
            capacity: table.capacity.unwrap_or(4),
            status,
            position_x: None, // Not in current model
            position_y: None, // Not in current model
            active_session,
        });
    }

    Ok(responses)
}

/// Get a single table by ID
#[server]
pub async fn get_table(
    table_id: String,
) -> Result<TableResponse, ServerFnError> {
    use crate::{
        db::get_pool,
        repositories::{
            order_repository::OrderRepository, tab_repository, table_repository,
            table_session_repository,
        },
    };
    use uuid::Uuid;

    // Validate authentication
    let auth = extract_auth().await?;

    let table_uuid =
        Uuid::parse_str(&table_id).map_err(|_| ServerFnError::new("ID de mesa inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let table = table_repository::find_by_id_and_tenant(pool, table_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar mesa: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Mesa não encontrada"))?;

    // Check for active session
    let active_session = match table_session_repository::find_active_by_table(pool, table.id).await
    {
        Ok(Some(session)) => {
            let tab_info = tab_repository::TabRepository::find_open_by_session(pool, session.id)
                .await
                .ok()
                .and_then(|tabs| tabs.into_iter().next());

            let (tab_id, tab_status, total_amount) = if let Some(ref tab) = tab_info {
                (
                    tab.id.to_string(),
                    TabStatus::from_str(&tab.status).unwrap_or(TabStatus::Open),
                    tab.total,
                )
            } else {
                (session.id.to_string(), TabStatus::Open, Decimal::ZERO)
            };

            // Count pending orders
            let pending_orders = if let Some(ref tab) = tab_info {
                OrderRepository::count_pending_by_tab(pool, tab.id, table.tenant_id)
                    .await
                    .unwrap_or(0) as i32
            } else {
                0
            };

            Some(TableSessionSummary {
                session_id: session.id.to_string(),
                tab_id,
                tab_status,
                customer_name: session.notes.clone(),
                customer_count: session.guests_count.unwrap_or(1),
                started_at: session.started_at.to_rfc3339(),
                total_amount,
                pending_orders,
            })
        }
        _ => None,
    };

    let status = TableStatus::from_str(&table.status).unwrap_or_default();
    let display_name = table
        .display_name
        .clone()
        .unwrap_or_else(|| table.get_display_name());

    Ok(TableResponse {
        id: table.id.to_string(),
        unit_id: table.unit_id.to_string(),
        number: table.number.parse().unwrap_or(0),
        name: Some(display_name),
        capacity: table.capacity.unwrap_or(4),
        status,
        position_x: None,
        position_y: None,
        active_session,
    })
}

/// Open a new session on a table
#[server]
pub async fn open_table_session(
    table_id: String,
    request: OpenSessionRequest,
) -> Result<TableResponse, ServerFnError> {
    use crate::{
        db::get_pool,
        repositories::{table_repository, table_session_repository},
    };
    use sha2::{Digest, Sha256};
    use uuid::Uuid;

    // Validate authentication
    let auth = extract_auth().await?;

    let table_uuid =
        Uuid::parse_str(&table_id).map_err(|_| ServerFnError::new("ID de mesa inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get table with tenant validation
    let table = table_repository::find_by_id_and_tenant(pool, table_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar mesa: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Mesa não encontrada"))?;

    // Check if table is available
    if !table.is_active {
        return Err(ServerFnError::new("Mesa está inativa"));
    }

    // Check if already has active session
    if table_session_repository::table_has_active_session(pool, table_uuid)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro: {}", e)))?
    {
        return Err(ServerFnError::new("Mesa já tem sessão ativa"));
    }

    // Generate session token
    let unique_id = Uuid::new_v4().to_string();
    let timestamp = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let input = format!("session:{}:{}", unique_id, timestamp);
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let session_token = hex::encode(hasher.finalize());

    // Create session
    let session = table_session_repository::create(
        pool,
        table.tenant_id,
        table.unit_id,
        table_uuid,
        &session_token,
        Some(request.customer_count),
        request.customer_name.as_deref(),
    )
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao criar sessão: {}", e)))?;

    // Update table status to occupied
    table_repository::update_status(pool, table_uuid, table.tenant_id, "occupied")
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atualizar mesa: {}", e)))?;

    // Return updated table
    let display_name = table
        .display_name
        .clone()
        .unwrap_or_else(|| table.get_display_name());
    Ok(TableResponse {
        id: table.id.to_string(),
        unit_id: table.unit_id.to_string(),
        number: table.number.parse().unwrap_or(0),
        name: Some(display_name),
        capacity: table.capacity.unwrap_or(4),
        status: TableStatus::Occupied,
        position_x: None,
        position_y: None,
        active_session: Some(TableSessionSummary {
            session_id: session.id.to_string(),
            tab_id: session.id.to_string(), // Using session_id as tab_id until tab is created
            tab_status: TabStatus::Open,
            customer_name: request.customer_name,
            customer_count: request.customer_count,
            started_at: session.started_at.to_rfc3339(),
            total_amount: Decimal::ZERO,
            pending_orders: 0,
        }),
    })
}

/// Close a session on a table (move to payment)
#[server]
pub async fn close_table_session(
    table_id: String,
) -> Result<TableResponse, ServerFnError> {
    use crate::{
        db::get_pool,
        repositories::{
            order_repository::OrderRepository, tab_repository, table_repository,
            table_session_repository,
        },
    };
    use uuid::Uuid;

    // Validate authentication
    let auth = extract_auth().await?;

    let table_uuid =
        Uuid::parse_str(&table_id).map_err(|_| ServerFnError::new("ID de mesa inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get table with tenant validation
    let table = table_repository::find_by_id_and_tenant(pool, table_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar mesa: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Mesa não encontrada"))?;

    // Get active session
    let session = table_session_repository::find_active_by_table(pool, table_uuid)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Mesa não tem sessão ativa"))?;

    // Get tab info for amounts
    let tab_info = tab_repository::TabRepository::find_open_by_session(pool, session.id)
        .await
        .ok()
        .and_then(|tabs| tabs.into_iter().next());

    let (tab_id, total_amount) = if let Some(ref tab) = tab_info {
        (tab.id.to_string(), tab.total)
    } else {
        (session.id.to_string(), Decimal::ZERO)
    };

    // Count pending orders
    let pending_orders = if let Some(ref tab) = tab_info {
        OrderRepository::count_pending_by_tab(pool, tab.id, table.tenant_id)
            .await
            .unwrap_or(0) as i32
    } else {
        0
    };

    // Update session status to awaiting_payment
    table_session_repository::update_status(pool, session.id, table.tenant_id, "awaiting_payment")
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atualizar sessão: {}", e)))?;

    // Return updated table
    let display_name = table
        .display_name
        .clone()
        .unwrap_or_else(|| table.get_display_name());
    Ok(TableResponse {
        id: table.id.to_string(),
        unit_id: table.unit_id.to_string(),
        number: table.number.parse().unwrap_or(0),
        name: Some(display_name),
        capacity: table.capacity.unwrap_or(4),
        status: TableStatus::Occupied,
        position_x: None,
        position_y: None,
        active_session: Some(TableSessionSummary {
            session_id: session.id.to_string(),
            tab_id,
            tab_status: TabStatus::AwaitingPayment,
            customer_name: session.notes,
            customer_count: session.guests_count.unwrap_or(1),
            started_at: session.started_at.to_rfc3339(),
            total_amount,
            pending_orders,
        }),
    })
}

/// Free a table after payment
#[server]
pub async fn free_table(
    table_id: String,
) -> Result<TableResponse, ServerFnError> {
    use crate::{
        db::get_pool,
        repositories::{table_repository, table_session_repository},
    };
    use uuid::Uuid;

    // Validate authentication
    let auth = extract_auth().await?;

    let table_uuid =
        Uuid::parse_str(&table_id).map_err(|_| ServerFnError::new("ID de mesa inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get table with tenant validation
    let table = table_repository::find_by_id_and_tenant(pool, table_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar mesa: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Mesa não encontrada"))?;

    // Get active session
    let session = table_session_repository::find_active_by_table(pool, table_uuid)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Mesa não tem sessão ativa"))?;

    // Close session
    table_session_repository::close(pool, session.id, table.tenant_id)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao fechar sessão: {}", e)))?;

    // Update table status to available
    table_repository::update_status(pool, table_uuid, table.tenant_id, "available")
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atualizar mesa: {}", e)))?;

    // Return updated table
    let display_name = table
        .display_name
        .clone()
        .unwrap_or_else(|| table.get_display_name());
    Ok(TableResponse {
        id: table.id.to_string(),
        unit_id: table.unit_id.to_string(),
        number: table.number.parse().unwrap_or(0),
        name: Some(display_name),
        capacity: table.capacity.unwrap_or(4),
        status: TableStatus::Available,
        position_x: None,
        position_y: None,
        active_session: None,
    })
}

/// Get tab for a table's active session
#[server]
pub async fn get_table_tab(
    table_id: String,
) -> Result<Option<crate::shared::models::tab::TabResponse>, ServerFnError> {
    use crate::{
        db::get_pool,
        repositories::{
            order_repository::OrderRepository, tab_repository, table_repository,
            table_session_repository,
        },
    };
    use crate::shared::models::tab::{TabResponse, TabStatus, TabType};
    use uuid::Uuid;

    // Validate authentication
    let auth = extract_auth().await?;

    let table_uuid =
        Uuid::parse_str(&table_id).map_err(|_| ServerFnError::new("ID de mesa inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get table with tenant validation
    let table = table_repository::find_by_id_and_tenant(pool, table_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar mesa: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Mesa não encontrada"))?;

    // Get active session
    let session = match table_session_repository::find_active_by_table(pool, table_uuid).await {
        Ok(Some(s)) => s,
        _ => return Ok(None),
    };

    // Get tab for session
    let tab = match tab_repository::TabRepository::find_open_by_session(pool, session.id).await {
        Ok(mut tabs) if !tabs.is_empty() => tabs.remove(0),
        _ => {
            // Return a synthetic tab response based on session
            return Ok(Some(TabResponse {
                id: session.id.to_string(),
                unit_id: table.unit_id.to_string(),
                tab_type: TabType::Session,
                status: TabStatus::from_str(&session.status).unwrap_or(TabStatus::Open),
                customer_name: session.notes,
                customer_count: session.guests_count.unwrap_or(1),
                subtotal: Decimal::ZERO,
                discount_amount: Decimal::ZERO,
                service_charge: Decimal::ZERO,
                total: Decimal::ZERO,
                created_at: session.started_at.to_rfc3339(),
                updated_at: session
                    .updated_at
                    .map(|dt| dt.to_rfc3339())
                    .unwrap_or_else(|| session.started_at.to_rfc3339()),
                table_id: Some(table.id.to_string()),
                table_number: Some(table.number.parse().unwrap_or(0)),
                table_name: table.display_name,
                orders_count: 0,
                pending_orders: 0,
            }));
        }
    };

    // Count orders for this tab
    let filter = crate::models::OrderFilter::default();
    let orders_count = OrderRepository::count_by_tab(pool, tab.id, table.tenant_id, &filter)
        .await
        .unwrap_or(0) as i32;

    let pending_orders = OrderRepository::count_pending_by_tab(pool, tab.id, table.tenant_id)
        .await
        .unwrap_or(0) as i32;

    Ok(Some(TabResponse {
        id: tab.id.to_string(),
        unit_id: tab.unit_id.to_string(),
        tab_type: TabType::from_str(&tab.tab_type).unwrap_or(TabType::Session),
        status: TabStatus::from_str(&tab.status).unwrap_or(TabStatus::Open),
        customer_name: tab.customer_name,
        customer_count: session.guests_count.unwrap_or(1), // Use session's guests_count
        subtotal: tab.subtotal,
        discount_amount: tab.discount,   // Model uses 'discount'
        service_charge: tab.service_fee, // Model uses 'service_fee'
        total: tab.total,
        created_at: tab.created_at.map(|dt| dt.to_rfc3339()).unwrap_or_default(),
        updated_at: tab.updated_at.map(|dt| dt.to_rfc3339()).unwrap_or_default(),
        table_id: Some(table.id.to_string()),
        table_number: Some(table.number.parse().unwrap_or(0)),
        table_name: table.display_name,
        orders_count,
        pending_orders,
    }))
}

/// Get tables summary statistics
#[server]
pub async fn get_tables_summary(
    unit_id: String,
) -> Result<TablesSummary, ServerFnError> {
    let tables = get_tables(unit_id).await?;

    let total = tables.len() as i32;
    let available = tables
        .iter()
        .filter(|t| t.status == TableStatus::Available)
        .count() as i32;
    let occupied = tables
        .iter()
        .filter(|t| t.status == TableStatus::Occupied)
        .count() as i32;
    let reserved = tables
        .iter()
        .filter(|t| t.status == TableStatus::Reserved)
        .count() as i32;
    let inactive = tables
        .iter()
        .filter(|t| t.status == TableStatus::Inactive)
        .count() as i32;

    let awaiting_payment = tables
        .iter()
        .filter(|t| {
            t.active_session
                .as_ref()
                .map(|s| s.tab_status == TabStatus::AwaitingPayment)
                .unwrap_or(false)
        })
        .count() as i32;

    let with_pending_orders = tables
        .iter()
        .filter(|t| {
            t.active_session
                .as_ref()
                .map(|s| s.pending_orders > 0)
                .unwrap_or(false)
        })
        .count() as i32;

    let total_revenue: Decimal = tables
        .iter()
        .filter_map(|t| t.active_session.as_ref())
        .map(|s| s.total_amount)
        .sum();

    Ok(TablesSummary {
        total,
        available,
        occupied,
        reserved,
        inactive,
        awaiting_payment,
        with_pending_orders,
        total_revenue,
    })
}

/// Summary statistics for tables
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TablesSummary {
    pub total: i32,
    pub available: i32,
    pub occupied: i32,
    pub reserved: i32,
    pub inactive: i32,
    pub awaiting_payment: i32,
    pub with_pending_orders: i32,
    pub total_revenue: Decimal,
}

// ============================================================================
// Table Session Transfer
// ============================================================================

/// Transfer an active table session (and all its open tabs) to another table
#[server]
pub async fn transfer_table_session(
    session_id: String,
    to_table_id: String,
    reason: Option<String>,
) -> Result<(), ServerFnError> {
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        repositories::{table_repository, table_session_repository},
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let user_id = auth.user_id;

    let session_uuid = Uuid::parse_str(&session_id)
        .map_err(|_| ServerFnError::new("Invalid session ID"))?;
    let to_table_uuid = Uuid::parse_str(&to_table_id)
        .map_err(|_| ServerFnError::new("Invalid target table ID"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify target table exists and belongs to tenant
    table_repository::find_by_id_and_tenant(pool, to_table_uuid, tenant_id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Target table not found"))?;

    // Get the session and its current table
    let session = table_session_repository::find_by_id_and_tenant(pool, session_uuid, tenant_id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Session not found"))?;

    let from_table_id = session.table_id;

    // Transfer session to new table
    table_session_repository::transfer_to_table(pool, session_uuid, tenant_id, to_table_uuid)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    // Record transfer history
    table_session_repository::create_transfer(pool, session_uuid, from_table_id, to_table_uuid, user_id, reason.as_deref())
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(())
}
