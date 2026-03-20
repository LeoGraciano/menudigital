//! Order Repository
//!
//! Database operations for orders.

use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;
use crate::models::{Order, OrderFilter, OrderListItem};

/// Parameters for creating a new order
#[derive(Debug, Clone)]
pub struct CreateOrderParams<'a> {
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    pub tab_id: Option<Uuid>,
    pub table_id: Option<Uuid>,
    pub area_id: Option<Uuid>,
    pub customer_name: Option<&'a str>,
    pub customer_phone: Option<&'a str>,
    pub notes: Option<&'a str>,
    pub subtotal: Decimal,
    pub total: Decimal,
    pub attendant_id: Option<Uuid>,
}

pub struct OrderRepository;

impl OrderRepository {
    /// Create a new order
    pub async fn create(pool: &PgPool, params: CreateOrderParams<'_>) -> AppResult<Order> {
        let order = sqlx::query_as::<_, Order>(
            r#"
            INSERT INTO orders (
                tenant_id, unit_id, tab_id, table_id, area_id,
                customer_name, customer_phone, notes,
                subtotal, discount, service_fee, total,
                status, attendant_id
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, 0, 0, $10, 'pending', $11)
            RETURNING *
            "#,
        )
        .bind(params.tenant_id)
        .bind(params.unit_id)
        .bind(params.tab_id)
        .bind(params.table_id)
        .bind(params.area_id)
        .bind(params.customer_name)
        .bind(params.customer_phone)
        .bind(params.notes)
        .bind(params.subtotal)
        .bind(params.total)
        .bind(params.attendant_id)
        .fetch_one(pool)
        .await?;

        Ok(order)
    }

    /// Find order by ID
    pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<Order>> {
        let order = sqlx::query_as::<_, Order>(
            r#"
            SELECT * FROM orders WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(pool)
        .await?;

        Ok(order)
    }

    /// Find order by ID and tenant
    pub async fn find_by_id_and_tenant(
        pool: &PgPool,
        id: Uuid,
        tenant_id: Uuid,
    ) -> AppResult<Option<Order>> {
        let order = sqlx::query_as::<_, Order>(
            r#"
            SELECT * FROM orders WHERE id = $1 AND tenant_id = $2
            "#,
        )
        .bind(id)
        .bind(tenant_id)
        .fetch_optional(pool)
        .await?;

        Ok(order)
    }

    /// List orders by tab
    pub async fn list_by_tab(
        pool: &PgPool,
        tab_id: Uuid,
        tenant_id: Uuid,
        filter: &OrderFilter,
    ) -> AppResult<Vec<OrderListItem>> {
        let limit = filter.limit.unwrap_or(50);
        let offset = filter.offset.unwrap_or(0);

        // Use parameterized queries to prevent SQL injection
        let orders = if let Some(ref status) = filter.status {
            sqlx::query_as::<_, OrderListItem>(
                r#"
                SELECT
                    o.id,
                    o.order_number,
                    o.status,
                    o.subtotal,
                    o.total,
                    o.customer_name,
                    o.notes,
                    o.tab_id,
                    o.created_at,
                    o.updated_at,
                    o.delivered_at,
                    COALESCE((SELECT COUNT(*) FROM order_items WHERE order_id = o.id), 0) as items_count
                FROM orders o
                WHERE o.tab_id = $1 AND o.tenant_id = $2 AND o.status = $3
                ORDER BY o.created_at DESC
                LIMIT $4 OFFSET $5
                "#,
            )
            .bind(tab_id)
            .bind(tenant_id)
            .bind(status)
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await?
        } else {
            sqlx::query_as::<_, OrderListItem>(
                r#"
                SELECT
                    o.id,
                    o.order_number,
                    o.status,
                    o.subtotal,
                    o.total,
                    o.customer_name,
                    o.notes,
                    o.tab_id,
                    o.created_at,
                    o.updated_at,
                    o.delivered_at,
                    COALESCE((SELECT COUNT(*) FROM order_items WHERE order_id = o.id), 0) as items_count
                FROM orders o
                WHERE o.tab_id = $1 AND o.tenant_id = $2
                ORDER BY o.created_at DESC
                LIMIT $3 OFFSET $4
                "#,
            )
            .bind(tab_id)
            .bind(tenant_id)
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await?
        };

        Ok(orders)
    }

    /// Count orders by tab
    pub async fn count_by_tab(
        pool: &PgPool,
        tab_id: Uuid,
        tenant_id: Uuid,
        filter: &OrderFilter,
    ) -> AppResult<i64> {
        // Use parameterized queries to prevent SQL injection
        let result: (i64,) = if let Some(ref status) = filter.status {
            sqlx::query_as(
                r#"
                SELECT COUNT(*) as count
                FROM orders
                WHERE tab_id = $1 AND tenant_id = $2 AND status = $3
                "#,
            )
            .bind(tab_id)
            .bind(tenant_id)
            .bind(status)
            .fetch_one(pool)
            .await?
        } else {
            sqlx::query_as(
                r#"
                SELECT COUNT(*) as count
                FROM orders
                WHERE tab_id = $1 AND tenant_id = $2
                "#,
            )
            .bind(tab_id)
            .bind(tenant_id)
            .fetch_one(pool)
            .await?
        };

        Ok(result.0)
    }

    /// List orders by unit
    pub async fn list_by_unit(
        pool: &PgPool,
        unit_id: Uuid,
        tenant_id: Uuid,
        filter: &OrderFilter,
    ) -> AppResult<Vec<OrderListItem>> {
        let limit = filter.limit.unwrap_or(50);
        let offset = filter.offset.unwrap_or(0);

        // Use parameterized queries to prevent SQL injection
        let orders = if let Some(ref status) = filter.status {
            sqlx::query_as::<_, OrderListItem>(
                r#"
                SELECT
                    o.id,
                    o.order_number,
                    o.status,
                    o.subtotal,
                    o.total,
                    o.customer_name,
                    o.notes,
                    o.tab_id,
                    o.created_at,
                    o.updated_at,
                    o.delivered_at,
                    COALESCE((SELECT COUNT(*) FROM order_items WHERE order_id = o.id), 0) as items_count
                FROM orders o
                WHERE o.unit_id = $1 AND o.tenant_id = $2 AND o.status = $3
                ORDER BY o.created_at DESC
                LIMIT $4 OFFSET $5
                "#,
            )
            .bind(unit_id)
            .bind(tenant_id)
            .bind(status)
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await?
        } else {
            sqlx::query_as::<_, OrderListItem>(
                r#"
                SELECT
                    o.id,
                    o.order_number,
                    o.status,
                    o.subtotal,
                    o.total,
                    o.customer_name,
                    o.notes,
                    o.tab_id,
                    o.created_at,
                    o.updated_at,
                    o.delivered_at,
                    COALESCE((SELECT COUNT(*) FROM order_items WHERE order_id = o.id), 0) as items_count
                FROM orders o
                WHERE o.unit_id = $1 AND o.tenant_id = $2
                ORDER BY o.created_at DESC
                LIMIT $3 OFFSET $4
                "#,
            )
            .bind(unit_id)
            .bind(tenant_id)
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await?
        };

        Ok(orders)
    }

    /// Count pending orders by tab (status: pending, confirmed, preparing, ready)
    pub async fn count_pending_by_tab(
        pool: &PgPool,
        tab_id: Uuid,
        tenant_id: Uuid,
    ) -> AppResult<i64> {
        let result: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) as count
            FROM orders
            WHERE tab_id = $1 AND tenant_id = $2
              AND status IN ('pending', 'confirmed', 'preparing', 'ready')
            "#,
        )
        .bind(tab_id)
        .bind(tenant_id)
        .fetch_one(pool)
        .await?;

        Ok(result.0)
    }

    /// Count orders by unit
    pub async fn count_by_unit(
        pool: &PgPool,
        unit_id: Uuid,
        tenant_id: Uuid,
        filter: &OrderFilter,
    ) -> AppResult<i64> {
        // Use parameterized queries to prevent SQL injection
        let result: (i64,) = if let Some(ref status) = filter.status {
            sqlx::query_as(
                r#"
                SELECT COUNT(*) as count
                FROM orders
                WHERE unit_id = $1 AND tenant_id = $2 AND status = $3
                "#,
            )
            .bind(unit_id)
            .bind(tenant_id)
            .bind(status)
            .fetch_one(pool)
            .await?
        } else {
            sqlx::query_as(
                r#"
                SELECT COUNT(*) as count
                FROM orders
                WHERE unit_id = $1 AND tenant_id = $2
                "#,
            )
            .bind(unit_id)
            .bind(tenant_id)
            .fetch_one(pool)
            .await?
        };

        Ok(result.0)
    }

    /// Update order status
    pub async fn update_status(pool: &PgPool, id: Uuid, status: &str) -> AppResult<Order> {
        // Build dynamic update based on status
        let timestamp_field = match status {
            "confirmed" => Some("confirmed_at"),
            "preparing" => Some("prep_started_at"),
            "ready" => Some("ready_at"),
            "delivered" => Some("delivered_at"),
            _ => None,
        };

        let query = if let Some(field) = timestamp_field {
            format!(
                r#"
                UPDATE orders
                SET status = $1, {} = NOW(), updated_at = NOW()
                WHERE id = $2
                RETURNING *
                "#,
                field
            )
        } else {
            r#"
            UPDATE orders
            SET status = $1, updated_at = NOW()
            WHERE id = $2
            RETURNING *
            "#
            .to_string()
        };

        let order = sqlx::query_as::<_, Order>(&query)
            .bind(status)
            .bind(id)
            .fetch_one(pool)
            .await?;

        Ok(order)
    }

    /// Cancel order
    pub async fn cancel(pool: &PgPool, id: Uuid, reason: Option<&str>) -> AppResult<Order> {
        let order = sqlx::query_as::<_, Order>(
            r#"
            UPDATE orders
            SET status = 'cancelled', cancellation_reason = $1, updated_at = NOW()
            WHERE id = $2
            RETURNING *
            "#,
        )
        .bind(reason)
        .bind(id)
        .fetch_one(pool)
        .await?;

        Ok(order)
    }

    /// Update order subtotal and total
    pub async fn update_totals(
        pool: &PgPool,
        id: Uuid,
        subtotal: rust_decimal::Decimal,
        total: rust_decimal::Decimal,
    ) -> AppResult<Order> {
        let order = sqlx::query_as::<_, Order>(
            r#"
            UPDATE orders
            SET subtotal = $1, total = $2, updated_at = NOW()
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(subtotal)
        .bind(total)
        .bind(id)
        .fetch_one(pool)
        .await?;

        Ok(order)
    }

    pub async fn count_active_by_unit(
        pool: &PgPool,
        unit_id: Uuid,
        tenant_id: Uuid,
    ) -> AppResult<i64> {
        let (count,): (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM orders
            WHERE unit_id = $1
              AND tenant_id = $2
              AND status IN ('pending', 'preparing')
            "#,
        )
        .bind(unit_id)
        .bind(tenant_id)
        .fetch_one(pool)
        .await?;

        Ok(count)
    }
}
