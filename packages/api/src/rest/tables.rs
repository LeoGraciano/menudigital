//! REST Tables Endpoints — `/api/tables/*`

use axum::{
    Json, Router,
    extract::{Path, Query},
    http::HeaderMap,
    routing::get,
};
use rust_decimal::Decimal;
use serde::Deserialize;
use std::str::FromStr;
use uuid::Uuid;

use crate::{
    db::get_pool,
    middleware::auth::extract_auth_from_bearer,
    models::table::TableFilters,
    repositories::{
        order_repository::OrderRepository,
        tab_repository,
        table_repository,
        table_session_repository,
        unit_repository,
    },
    shared::models::{
        tab::TabStatus,
        table::{TableResponse, TableSessionSummary, TableStatus},
    },
};

use super::ApiError;

// ============================================================================
// Query params
// ============================================================================

#[derive(Deserialize)]
pub struct ListTablesParams {
    pub unit_id: String,
}

// ============================================================================
// Router
// ============================================================================

pub fn router() -> Router {
    Router::new()
        .route("/", get(list_tables))
        .route("/{id}", get(get_table))
}

// ============================================================================
// Handlers
// ============================================================================

async fn list_tables(
    headers: HeaderMap,
    Query(params): Query<ListTablesParams>,
) -> Result<Json<Vec<TableResponse>>, ApiError> {
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let unit_uuid = Uuid::parse_str(&params.unit_id)
        .map_err(|_| ApiError::bad_request("unit_id inválido"))?;

    let tenant_id = auth.require_tenant().map_err(ApiError::from)?;

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    let unit = unit_repository::find_by_id(pool, unit_uuid, tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Unidade não encontrada"))?;

    let tables =
        table_repository::find_by_unit(pool, unit.tenant_id, unit_uuid, &TableFilters::default())
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

    let mut responses = Vec::new();

    for table in tables {
        let active_session =
            match table_session_repository::find_active_by_table(pool, table.id).await {
                Ok(Some(session)) => {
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

                    let pending_orders = if let Some(ref tab) = tab_info {
                        OrderRepository::count_pending_by_tab(pool, tab.id, tenant_id)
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

        responses.push(TableResponse {
            id: table.id.to_string(),
            unit_id: table.unit_id.to_string(),
            number: table.number.parse().unwrap_or(0),
            name: Some(display_name),
            capacity: table.capacity.unwrap_or(4),
            status,
            position_x: None,
            position_y: None,
            active_session,
        });
    }

    Ok(Json(responses))
}

async fn get_table(
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<TableResponse>, ApiError> {
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let tenant_id = auth.require_tenant().map_err(ApiError::from)?;

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    let table = table_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Mesa não encontrada"))?;

    let active_session =
        match table_session_repository::find_active_by_table(pool, table.id).await {
            Ok(Some(session)) => {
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

                let pending_orders = if let Some(ref tab) = tab_info {
                    OrderRepository::count_pending_by_tab(pool, tab.id, tenant_id)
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

    Ok(Json(TableResponse {
        id: table.id.to_string(),
        unit_id: table.unit_id.to_string(),
        number: table.number.parse().unwrap_or(0),
        name: Some(display_name),
        capacity: table.capacity.unwrap_or(4),
        status,
        position_x: None,
        position_y: None,
        active_session,
    }))
}
