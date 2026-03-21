//! REST Dashboard Endpoints — `/api/dashboard/*`

use axum::{Json, Router, http::HeaderMap, routing::get};

use crate::{
    db::get_pool,
    functions::dashboard::DashboardStats,
    middleware::auth::extract_auth_from_bearer,
    models::tab::TabFilter,
    repositories::{order_repository::OrderRepository, tab_repository::TabRepository, table_repository},
};

use super::ApiError;

// ============================================================================
// Router
// ============================================================================

pub fn router() -> Router {
    Router::new().route("/stats", get(get_stats))
}

// ============================================================================
// Handlers
// ============================================================================

async fn get_stats(headers: HeaderMap) -> Result<Json<DashboardStats>, ApiError> {
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let tenant_id = auth.require_tenant().map_err(ApiError::from)?;

    let unit_id = match auth.unit_id {
        Some(id) => id,
        None => {
            return Ok(Json(DashboardStats {
                total_tables: 0,
                occupied_tables: 0,
                open_tabs: 0,
                active_orders: 0,
                revenue_today: "R$ 0,00".to_string(),
                tabs_closed_today: 0,
            }));
        }
    };

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    let total_tables = table_repository::count_by_unit(pool, unit_id).await.unwrap_or(0);

    let occupied_tables =
        TabRepository::count_occupied_tables(pool, unit_id, tenant_id).await.unwrap_or(0);

    let open_tabs = TabRepository::count_by_unit(
        pool,
        unit_id,
        tenant_id,
        &TabFilter { status: Some("open".to_string()), ..Default::default() },
    )
    .await
    .unwrap_or(0);

    let active_orders =
        OrderRepository::count_active_by_unit(pool, unit_id, tenant_id).await.unwrap_or(0);

    let revenue_today_decimal =
        TabRepository::sum_revenue_today(pool, unit_id, tenant_id).await.unwrap_or_default();

    let tabs_closed_today =
        TabRepository::count_closed_today(pool, unit_id, tenant_id).await.unwrap_or(0);

    let revenue_today = format!("R$ {:.*}", 2, revenue_today_decimal).replace('.', ",");

    Ok(Json(DashboardStats {
        total_tables,
        occupied_tables,
        open_tabs,
        active_orders,
        revenue_today,
        tabs_closed_today,
    }))
}
