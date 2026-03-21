//! Reports & Analytics Server Functions
//!
//! Aggregated data for the tenant admin dashboard.
//! All functions require `tenant_admin` or `manager` role.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[cfg(feature = "server")]
use crate::middleware::auth::extract_auth;

// ============================================================================
// DTOs
// ============================================================================

/// One data point in the sales report (revenue per day)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SalesDayPoint {
    /// ISO date string e.g. "2026-03-20"
    pub date: String,
    pub tabs_count: i64,
    pub revenue: String,
}

/// Sales report response
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SalesReport {
    pub period_days: i32,
    pub total_revenue: String,
    pub total_tabs: i64,
    pub daily: Vec<SalesDayPoint>,
}

/// One item in the top-items report
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TopItemEntry {
    pub menu_item_name: String,
    pub total_quantity: i64,
    pub total_revenue: String,
}

/// KDS performance metrics
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KdsMetrics {
    pub avg_prep_minutes: f64,
    pub total_orders_last_7d: i64,
    pub orders_on_time: i64,
    pub sla_minutes: i32,
}

/// Per-table occupancy entry
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableOccupancyEntry {
    pub table_number: String,
    pub table_name: Option<String>,
    pub session_count: i64,
    pub avg_duration_minutes: f64,
}

/// Per-waiter stats entry
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WaiterReportEntry {
    pub waiter_name: String,
    pub orders_count: i64,
    pub total_revenue: String,
}

// ============================================================================
// Internal row types (server-side only)
// ============================================================================

#[cfg(feature = "server")]
mod row_types {
    use rust_decimal::Decimal;

    #[derive(sqlx::FromRow)]
    pub struct SalesDayRow {
        pub date: chrono::NaiveDate,
        pub tabs_count: i64,
        pub revenue: Decimal,
    }

    #[derive(sqlx::FromRow)]
    pub struct TopItemRow {
        pub menu_item_name: String,
        pub total_quantity: i64,
        pub total_revenue: Decimal,
    }

    #[derive(sqlx::FromRow)]
    pub struct KdsRow {
        pub total_orders: i64,
        pub avg_prep_minutes: f64,
        pub orders_on_time: i64,
    }

    #[derive(sqlx::FromRow)]
    pub struct TableOccupancyRow {
        pub table_number: String,
        pub table_name: Option<String>,
        pub session_count: i64,
        pub avg_duration_minutes: f64,
    }

    #[derive(sqlx::FromRow)]
    pub struct WaiterRow {
        pub waiter_name: String,
        pub orders_count: i64,
        pub total_revenue: Decimal,
    }
}

// ============================================================================
// Server Functions
// ============================================================================

/// Sales report — revenue per day for the past `period_days` days
#[server]
pub async fn get_sales_report(
    unit_id: String,
    period_days: i32,
) -> Result<SalesReport, ServerFnError> {
    use crate::db::get_pool;
    use row_types::SalesDayRow;
    use rust_decimal::Decimal;
    use uuid::Uuid;

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let unit_uuid = Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("Invalid unit ID"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let period = period_days.max(1).min(365);

    let rows = sqlx::query_as::<_, SalesDayRow>(
        r#"
        SELECT
            DATE(closed_at AT TIME ZONE 'UTC') AS date,
            COUNT(*)::BIGINT AS tabs_count,
            COALESCE(SUM(total), 0) AS revenue
        FROM tabs
        WHERE tenant_id = $1
          AND unit_id = $2
          AND status = 'paid'
          AND closed_at >= NOW() - ($3::int * INTERVAL '1 day')
        GROUP BY DATE(closed_at AT TIME ZONE 'UTC')
        ORDER BY DATE(closed_at AT TIME ZONE 'UTC') DESC
        "#,
    )
    .bind(tenant_id)
    .bind(unit_uuid)
    .bind(period)
    .fetch_all(pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let total_revenue: Decimal = rows.iter().map(|r| r.revenue).sum();
    let total_tabs: i64 = rows.iter().map(|r| r.tabs_count).sum();

    let daily = rows
        .into_iter()
        .map(|r| SalesDayPoint {
            date: r.date.format("%Y-%m-%d").to_string(),
            tabs_count: r.tabs_count,
            revenue: format!("{:.2}", r.revenue),
        })
        .collect();

    Ok(SalesReport {
        period_days: period,
        total_revenue: format!("{:.2}", total_revenue),
        total_tabs,
        daily,
    })
}

/// Top-selling menu items in the past 30 days
#[server]
pub async fn get_top_items(
    unit_id: String,
    limit: i32,
) -> Result<Vec<TopItemEntry>, ServerFnError> {
    use crate::db::get_pool;
    use row_types::TopItemRow;
    use uuid::Uuid;

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let unit_uuid = Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("Invalid unit ID"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let lim = (limit.max(1).min(50)) as i64;

    let rows = sqlx::query_as::<_, TopItemRow>(
        r#"
        SELECT
            mi.name_pt AS menu_item_name,
            SUM(oi.quantity)::BIGINT AS total_quantity,
            COALESCE(SUM(oi.total_price), 0) AS total_revenue
        FROM order_items oi
        JOIN orders o ON o.id = oi.order_id
        JOIN menu_items mi ON mi.id = oi.menu_item_id
        WHERE o.tenant_id = $1
          AND o.unit_id = $2
          AND o.created_at >= NOW() - INTERVAL '30 days'
          AND oi.status != 'cancelled'
        GROUP BY mi.id, mi.name_pt
        ORDER BY SUM(oi.quantity) DESC
        LIMIT $3
        "#,
    )
    .bind(tenant_id)
    .bind(unit_uuid)
    .bind(lim)
    .fetch_all(pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(rows
        .into_iter()
        .map(|r| TopItemEntry {
            menu_item_name: r.menu_item_name,
            total_quantity: r.total_quantity,
            total_revenue: format!("{:.2}", r.total_revenue),
        })
        .collect())
}

/// KDS performance — average prep time for the past 7 days
#[server]
pub async fn get_kds_metrics(unit_id: String) -> Result<KdsMetrics, ServerFnError> {
    use crate::db::get_pool;
    use row_types::KdsRow;
    use uuid::Uuid;

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let unit_uuid = Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("Invalid unit ID"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // SLA from tenant settings (kds_warning_minutes, default 15 min)
    let sla: i32 = sqlx::query_scalar::<_, Option<i32>>(
        "SELECT kds_warning_minutes FROM tenants WHERE id = $1",
    )
    .bind(tenant_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?
    .flatten()
    .unwrap_or(15);

    let row = sqlx::query_as::<_, KdsRow>(
        r#"
        SELECT
            COUNT(*)::BIGINT AS total_orders,
            COALESCE(AVG(
                EXTRACT(EPOCH FROM (ready_at - confirmed_at)) / 60.0
            ), 0.0)::FLOAT8 AS avg_prep_minutes,
            COUNT(*) FILTER (
                WHERE EXTRACT(EPOCH FROM (ready_at - confirmed_at)) / 60.0 <= $3
            )::BIGINT AS orders_on_time
        FROM orders
        WHERE tenant_id = $1
          AND unit_id = $2
          AND confirmed_at IS NOT NULL
          AND ready_at IS NOT NULL
          AND created_at >= NOW() - INTERVAL '7 days'
        "#,
    )
    .bind(tenant_id)
    .bind(unit_uuid)
    .bind(sla as f64)
    .fetch_one(pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(KdsMetrics {
        avg_prep_minutes: row.avg_prep_minutes,
        total_orders_last_7d: row.total_orders,
        orders_on_time: row.orders_on_time,
        sla_minutes: sla,
    })
}

/// Table occupancy report — per-table session stats for the past 7 days
#[server]
pub async fn get_table_occupancy(
    unit_id: String,
) -> Result<Vec<TableOccupancyEntry>, ServerFnError> {
    use crate::db::get_pool;
    use row_types::TableOccupancyRow;
    use uuid::Uuid;

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let unit_uuid = Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("Invalid unit ID"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let rows = sqlx::query_as::<_, TableOccupancyRow>(
        r#"
        SELECT
            t.number AS table_number,
            t.display_name AS table_name,
            COUNT(ts.id)::BIGINT AS session_count,
            COALESCE(AVG(
                EXTRACT(EPOCH FROM (ts.ended_at - ts.started_at)) / 60.0
            ), 0.0)::FLOAT8 AS avg_duration_minutes
        FROM tables t
        LEFT JOIN table_sessions ts
            ON ts.table_id = t.id
            AND ts.started_at >= NOW() - INTERVAL '7 days'
            AND ts.ended_at IS NOT NULL
        WHERE t.tenant_id = $1
          AND t.unit_id = $2
        GROUP BY t.id, t.number, t.display_name
        ORDER BY COUNT(ts.id) DESC
        "#,
    )
    .bind(tenant_id)
    .bind(unit_uuid)
    .fetch_all(pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(rows
        .into_iter()
        .map(|r| TableOccupancyEntry {
            table_number: r.table_number,
            table_name: r.table_name,
            session_count: r.session_count,
            avg_duration_minutes: r.avg_duration_minutes,
        })
        .collect())
}

/// Waiter report — orders and revenue per attendant in the past 30 days
#[server]
pub async fn get_waiter_report(
    unit_id: String,
) -> Result<Vec<WaiterReportEntry>, ServerFnError> {
    use crate::db::get_pool;
    use row_types::WaiterRow;
    use uuid::Uuid;

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let unit_uuid = Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("Invalid unit ID"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let rows = sqlx::query_as::<_, WaiterRow>(
        r#"
        SELECT
            u.name AS waiter_name,
            COUNT(o.id)::BIGINT AS orders_count,
            COALESCE(SUM(o.total), 0) AS total_revenue
        FROM orders o
        JOIN users u ON u.id = o.attendant_id
        WHERE o.tenant_id = $1
          AND o.unit_id = $2
          AND o.created_at >= NOW() - INTERVAL '30 days'
          AND o.status != 'cancelled'
        GROUP BY u.id, u.name
        ORDER BY SUM(o.total) DESC
        "#,
    )
    .bind(tenant_id)
    .bind(unit_uuid)
    .fetch_all(pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(rows
        .into_iter()
        .map(|r| WaiterReportEntry {
            waiter_name: r.waiter_name,
            orders_count: r.orders_count,
            total_revenue: format!("{:.2}", r.total_revenue),
        })
        .collect())
}
