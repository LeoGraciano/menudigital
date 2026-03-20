//! Dashboard Server Functions
//!
//! Aggregated stats for the main dashboard view.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[cfg(feature = "server")]
use crate::middleware::auth::extract_auth;

// ============================================================================
// DTOs
// ============================================================================

/// Aggregated stats shown on the Dashboard
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DashboardStats {
    /// Total tables configured for the unit
    pub total_tables: i64,
    /// Tables currently occupied (have an active session)
    pub occupied_tables: i64,
    /// Number of currently open tabs
    pub open_tabs: i64,
    /// Number of pending/preparing orders
    pub active_orders: i64,
    /// Revenue from paid tabs today (sum of subtotal)
    pub revenue_today: String,
    /// Number of tabs closed/paid today
    pub tabs_closed_today: i64,
}

// ============================================================================
// Server Functions
// ============================================================================

/// Fetch aggregated dashboard stats for the authenticated user's unit
#[server]
pub async fn get_dashboard_stats() -> Result<DashboardStats, ServerFnError> {
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        repositories::{table_repository, tab_repository::TabRepository, order_repository::OrderRepository},
        models::tab::TabFilter,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let unit_id_opt = auth.unit_id;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // platform_admin or tenant users without a unit get zeroed stats
    let unit_id = match unit_id_opt {
        Some(id) => id,
        None => {
            return Ok(DashboardStats {
                total_tables: 0,
                occupied_tables: 0,
                open_tabs: 0,
                active_orders: 0,
                revenue_today: "R$ 0,00".to_string(),
                tabs_closed_today: 0,
            });
        }
    };

    // Total tables
    let total_tables = table_repository::count_by_unit(&pool, unit_id)
        .await
        .unwrap_or(0);

    // Occupied tables: count active table sessions
    let occupied_tables = TabRepository::count_occupied_tables(&pool, unit_id, tenant_id)
        .await
        .unwrap_or(0);

    // Open tabs count
    let open_tabs = TabRepository::count_by_unit(
        &pool,
        unit_id,
        tenant_id,
        &TabFilter { status: Some("open".to_string()), ..Default::default() },
    )
    .await
    .unwrap_or(0);

    // Active orders (pending or preparing)
    let active_orders = OrderRepository::count_active_by_unit(&pool, unit_id, tenant_id)
        .await
        .unwrap_or(0);

    // Revenue today: sum of subtotal from paid tabs
    let revenue_today_decimal = TabRepository::sum_revenue_today(&pool, unit_id, tenant_id)
        .await
        .unwrap_or_default();

    // Tabs closed today
    let tabs_closed_today = TabRepository::count_closed_today(&pool, unit_id, tenant_id)
        .await
        .unwrap_or(0);

    // Format revenue as BRL
    let revenue_today = format!(
        "R$ {:.*}",
        2,
        revenue_today_decimal
    )
    .replace('.', ",");

    Ok(DashboardStats {
        total_tables,
        occupied_tables,
        open_tabs,
        active_orders,
        revenue_today,
        tabs_closed_today,
    })
}
