//! KDS View Repository
//!
//! Optimized database queries for Kitchen Display System views.
//! These queries are designed for display purposes and include JOINs
//! for efficient data retrieval.

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::AppResult;
use crate::server::models::{KdsOrderItemRow, KdsOrderRow, KdsTimeConfigRow};

pub struct KdsViewRepository;

impl KdsViewRepository {
    /// Find active orders for a KDS station (confirmed or preparing)
    ///
    /// Returns orders with table info for display, ordered by FIFO (oldest first)
    pub async fn find_orders_for_station(
        pool: &PgPool,
        unit_id: Uuid,
        tenant_id: Uuid,
        status_filter: Option<&str>,
        destination_filter: Option<&str>,
        category_filter: Option<&[Uuid]>,
        limit: i64,
    ) -> AppResult<Vec<KdsOrderRow>> {
        // Build dynamic query based on filters
        let base_query = r#"
            SELECT DISTINCT ON (o.id)
                o.id,
                o.order_number,
                o.status,
                o.notes,
                o.table_id,
                t.table_number,
                t.name as table_name,
                o.customer_name,
                o.created_at,
                o.confirmed_at,
                o.ready_at
            FROM orders o
            LEFT JOIN tables t ON o.table_id = t.id
        "#;

        let mut conditions = vec![
            "o.unit_id = $1".to_string(),
            "o.tenant_id = $2".to_string(),
        ];

        // Status filter (default: confirmed or preparing)
        if let Some(status) = status_filter {
            conditions.push(format!("o.status = '{}'", status));
        } else {
            conditions.push("o.status IN ('confirmed', 'preparing')".to_string());
        }

        // If we have destination or category filters, we need to join order_items
        let needs_items_join = destination_filter.is_some() || category_filter.is_some();

        let mut query = if needs_items_join {
            let mut q = format!(
                "{} JOIN order_items oi ON oi.order_id = o.id",
                base_query
            );

            if category_filter.is_some() {
                q.push_str(" JOIN menu_items mi ON oi.menu_item_id = mi.id");
            }

            q
        } else {
            base_query.to_string()
        };

        // Destination filter
        if let Some(dest) = destination_filter {
            conditions.push(format!("oi.destination IN ('{}', 'both')", dest));
        }

        // Category filter (for station-specific views)
        if let Some(categories) = category_filter {
            if !categories.is_empty() {
                let cats: Vec<String> = categories.iter().map(|c| format!("'{}'", c)).collect();
                conditions.push(format!("mi.category_id IN ({})", cats.join(", ")));
            }
        }

        query.push_str(&format!(" WHERE {}", conditions.join(" AND ")));
        query.push_str(" ORDER BY o.id, o.confirmed_at ASC NULLS LAST, o.created_at ASC");
        query.push_str(&format!(" LIMIT {}", limit));

        let orders = sqlx::query_as::<_, KdsOrderRow>(&query)
            .bind(unit_id)
            .bind(tenant_id)
            .fetch_all(pool)
            .await?;

        Ok(orders)
    }

    /// Find order items for given orders, grouped for KDS display
    pub async fn find_order_items_for_orders(
        pool: &PgPool,
        order_ids: &[Uuid],
        destination_filter: Option<&str>,
    ) -> AppResult<Vec<KdsOrderItemRow>> {
        if order_ids.is_empty() {
            return Ok(vec![]);
        }

        let mut query = String::from(
            r#"
            SELECT
                oi.id,
                oi.order_id,
                oi.menu_item_id,
                mi.name as menu_item_name,
                mi.category_id,
                oi.quantity,
                oi.notes,
                oi.status,
                oi.destination
            FROM order_items oi
            JOIN menu_items mi ON oi.menu_item_id = mi.id
            WHERE oi.order_id = ANY($1)
            "#,
        );

        if let Some(dest) = destination_filter {
            query.push_str(&format!(" AND oi.destination IN ('{}', 'both')", dest));
        }

        query.push_str(" ORDER BY oi.order_id, mi.name, oi.created_at");

        let items = sqlx::query_as::<_, KdsOrderItemRow>(&query)
            .bind(order_ids)
            .fetch_all(pool)
            .await?;

        Ok(items)
    }

    /// Find ready orders for expedition view, grouped by table
    pub async fn find_expedition_orders(
        pool: &PgPool,
        unit_id: Uuid,
        tenant_id: Uuid,
        table_filter: Option<Uuid>,
        limit: i64,
    ) -> AppResult<Vec<KdsOrderRow>> {
        let mut query = String::from(
            r#"
            SELECT
                o.id,
                o.order_number,
                o.status,
                o.notes,
                o.table_id,
                t.table_number,
                t.name as table_name,
                o.customer_name,
                o.created_at,
                o.confirmed_at,
                o.ready_at
            FROM orders o
            LEFT JOIN tables t ON o.table_id = t.id
            WHERE o.unit_id = $1
              AND o.tenant_id = $2
              AND o.status = 'ready'
            "#,
        );

        if let Some(table_id) = table_filter {
            query.push_str(&format!(" AND o.table_id = '{}'", table_id));
        }

        // Order by ready_at ASC (oldest first = needs attention)
        query.push_str(" ORDER BY o.ready_at ASC NULLS LAST, o.created_at ASC");
        query.push_str(&format!(" LIMIT {}", limit));

        let orders = sqlx::query_as::<_, KdsOrderRow>(&query)
            .bind(unit_id)
            .bind(tenant_id)
            .fetch_all(pool)
            .await?;

        Ok(orders)
    }

    /// Get time configuration with cascade (unit > tenant)
    pub async fn get_time_config(
        pool: &PgPool,
        unit_id: Uuid,
    ) -> AppResult<KdsTimeConfigRow> {
        let config = sqlx::query_as::<_, KdsTimeConfigRow>(
            r#"
            SELECT
                u.kds_warning_minutes as unit_warning,
                u.kds_critical_minutes as unit_critical,
                COALESCE(t.kds_warning_minutes, 15) as tenant_warning,
                COALESCE(t.kds_critical_minutes, 25) as tenant_critical
            FROM units u
            JOIN tenants t ON u.tenant_id = t.id
            WHERE u.id = $1
            "#,
        )
        .bind(unit_id)
        .fetch_one(pool)
        .await?;

        Ok(config)
    }

    /// Count orders by status for summary
    pub async fn count_orders_by_status(
        pool: &PgPool,
        unit_id: Uuid,
        tenant_id: Uuid,
    ) -> AppResult<(i64, i64)> {
        let result = sqlx::query_as::<_, (i64, i64)>(
            r#"
            SELECT
                COUNT(*) FILTER (WHERE status = 'confirmed') as confirmed_count,
                COUNT(*) FILTER (WHERE status = 'preparing') as preparing_count
            FROM orders
            WHERE unit_id = $1 AND tenant_id = $2
            "#,
        )
        .bind(unit_id)
        .bind(tenant_id)
        .fetch_one(pool)
        .await?;

        Ok(result)
    }

    /// Get oldest order timestamp for a station
    pub async fn get_oldest_order_timestamp(
        pool: &PgPool,
        unit_id: Uuid,
        tenant_id: Uuid,
    ) -> AppResult<Option<chrono::DateTime<chrono::Utc>>> {
        let result = sqlx::query_as::<_, (Option<chrono::DateTime<chrono::Utc>>,)>(
            r#"
            SELECT MIN(confirmed_at)
            FROM orders
            WHERE unit_id = $1
              AND tenant_id = $2
              AND status IN ('confirmed', 'preparing')
            "#,
        )
        .bind(unit_id)
        .bind(tenant_id)
        .fetch_one(pool)
        .await?;

        Ok(result.0)
    }

    /// Update order status with support for reversion
    pub async fn update_order_status(
        pool: &PgPool,
        order_id: Uuid,
        tenant_id: Uuid,
        new_status: &str,
    ) -> AppResult<Option<KdsOrderRow>> {
        // Determine which timestamp field to update
        let query = match new_status {
            "confirmed" => {
                r#"
                UPDATE orders
                SET status = $1, confirmed_at = NOW(), updated_at = NOW()
                WHERE id = $2 AND tenant_id = $3
                RETURNING id, order_number, status, notes, table_id,
                    NULL::INT as table_number, NULL::TEXT as table_name,
                    customer_name, created_at, confirmed_at, ready_at
                "#
            }
            "preparing" => {
                // When reverting to preparing, clear ready_at
                r#"
                UPDATE orders
                SET status = $1, prep_started_at = COALESCE(prep_started_at, NOW()),
                    ready_at = NULL, updated_at = NOW()
                WHERE id = $2 AND tenant_id = $3
                RETURNING id, order_number, status, notes, table_id,
                    NULL::INT as table_number, NULL::TEXT as table_name,
                    customer_name, created_at, confirmed_at, ready_at
                "#
            }
            "ready" => {
                r#"
                UPDATE orders
                SET status = $1, ready_at = NOW(), updated_at = NOW()
                WHERE id = $2 AND tenant_id = $3
                RETURNING id, order_number, status, notes, table_id,
                    NULL::INT as table_number, NULL::TEXT as table_name,
                    customer_name, created_at, confirmed_at, ready_at
                "#
            }
            "delivered" => {
                r#"
                UPDATE orders
                SET status = $1, delivered_at = NOW(), updated_at = NOW()
                WHERE id = $2 AND tenant_id = $3
                RETURNING id, order_number, status, notes, table_id,
                    NULL::INT as table_number, NULL::TEXT as table_name,
                    customer_name, created_at, confirmed_at, ready_at
                "#
            }
            _ => {
                r#"
                UPDATE orders
                SET status = $1, updated_at = NOW()
                WHERE id = $2 AND tenant_id = $3
                RETURNING id, order_number, status, notes, table_id,
                    NULL::INT as table_number, NULL::TEXT as table_name,
                    customer_name, created_at, confirmed_at, ready_at
                "#
            }
        };

        let order = sqlx::query_as::<_, KdsOrderRow>(query)
            .bind(new_status)
            .bind(order_id)
            .bind(tenant_id)
            .fetch_optional(pool)
            .await?;

        Ok(order)
    }

    /// Update order item status
    pub async fn update_item_status(
        pool: &PgPool,
        item_id: Uuid,
        tenant_id: Uuid,
        new_status: &str,
    ) -> AppResult<Option<Uuid>> {
        // Need to verify tenant_id through the order
        let result = sqlx::query_as::<_, (Uuid,)>(
            r#"
            UPDATE order_items oi
            SET status = $1, updated_at = NOW()
            FROM orders o
            WHERE oi.id = $2
              AND oi.order_id = o.id
              AND o.tenant_id = $3
            RETURNING o.id
            "#,
        )
        .bind(new_status)
        .bind(item_id)
        .bind(tenant_id)
        .fetch_optional(pool)
        .await?;

        Ok(result.map(|(order_id,)| order_id))
    }

    /// Get items summary text for expedition view
    pub async fn get_items_summary(pool: &PgPool, order_id: Uuid) -> AppResult<String> {
        let items = sqlx::query_as::<_, (i32, String)>(
            r#"
            SELECT oi.quantity, mi.name
            FROM order_items oi
            JOIN menu_items mi ON oi.menu_item_id = mi.id
            WHERE oi.order_id = $1
            ORDER BY mi.name
            LIMIT 5
            "#,
        )
        .bind(order_id)
        .fetch_all(pool)
        .await?;

        let summary: Vec<String> = items
            .into_iter()
            .map(|(qty, name)| format!("{}x {}", qty, name))
            .collect();

        Ok(summary.join(", "))
    }
}
