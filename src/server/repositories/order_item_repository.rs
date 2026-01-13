//! Order Item Repository
//!
//! Database operations for order items.

use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::AppResult;
use crate::server::models::{OrderItem, OrderItemCustomization, OrderItemWithMenuItem};

pub struct OrderItemRepository;

impl OrderItemRepository {
    /// Create a new order item
    pub async fn create(
        pool: &PgPool,
        order_id: Uuid,
        menu_item_id: Uuid,
        quantity: i32,
        unit_price: Decimal,
        total_price: Decimal,
        notes: Option<&str>,
        destination: &str,
    ) -> AppResult<OrderItem> {
        let item = sqlx::query_as::<_, OrderItem>(
            r#"
            INSERT INTO order_items (
                order_id, menu_item_id, quantity, unit_price, total_price,
                notes, status, destination
            )
            VALUES ($1, $2, $3, $4, $5, $6, 'pending', $7)
            RETURNING *
            "#,
        )
        .bind(order_id)
        .bind(menu_item_id)
        .bind(quantity)
        .bind(unit_price)
        .bind(total_price)
        .bind(notes)
        .bind(destination)
        .fetch_one(pool)
        .await?;

        Ok(item)
    }

    /// Find order item by ID
    pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<OrderItem>> {
        let item = sqlx::query_as::<_, OrderItem>(
            r#"
            SELECT * FROM order_items WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(pool)
        .await?;

        Ok(item)
    }

    /// Find all items for an order
    pub async fn find_by_order(pool: &PgPool, order_id: Uuid) -> AppResult<Vec<OrderItem>> {
        let items = sqlx::query_as::<_, OrderItem>(
            r#"
            SELECT * FROM order_items
            WHERE order_id = $1
            ORDER BY created_at ASC
            "#,
        )
        .bind(order_id)
        .fetch_all(pool)
        .await?;

        Ok(items)
    }

    /// Find all items for an order with menu item details
    pub async fn find_by_order_with_menu_item(
        pool: &PgPool,
        order_id: Uuid,
    ) -> AppResult<Vec<OrderItemWithMenuItem>> {
        let items = sqlx::query_as::<_, OrderItemWithMenuItem>(
            r#"
            SELECT
                oi.id,
                oi.order_id,
                oi.menu_item_id,
                oi.quantity,
                oi.unit_price,
                oi.total_price,
                oi.notes,
                oi.status,
                oi.destination,
                oi.created_at,
                oi.updated_at,
                mi.name_pt as menu_item_name,
                mi.price as menu_item_price,
                c.name_pt as menu_item_category
            FROM order_items oi
            INNER JOIN menu_items mi ON mi.id = oi.menu_item_id
            LEFT JOIN categories c ON c.id = mi.category_id
            WHERE oi.order_id = $1
            ORDER BY oi.created_at ASC
            "#,
        )
        .bind(order_id)
        .fetch_all(pool)
        .await?;

        Ok(items)
    }

    /// Find customizations for an order item
    pub async fn find_customizations(
        pool: &PgPool,
        order_item_id: Uuid,
    ) -> AppResult<Vec<OrderItemCustomization>> {
        let customizations = sqlx::query_as::<_, OrderItemCustomization>(
            r#"
            SELECT * FROM order_item_customizations
            WHERE order_item_id = $1
            ORDER BY created_at ASC
            "#,
        )
        .bind(order_item_id)
        .fetch_all(pool)
        .await?;

        Ok(customizations)
    }

    /// Create customization for order item
    pub async fn create_customization(
        pool: &PgPool,
        order_item_id: Uuid,
        customization_option_id: Uuid,
        option_name: &str,
        additional_price: Decimal,
    ) -> AppResult<OrderItemCustomization> {
        let customization = sqlx::query_as::<_, OrderItemCustomization>(
            r#"
            INSERT INTO order_item_customizations (
                order_item_id, customization_option_id, option_name, additional_price
            )
            VALUES ($1, $2, $3, $4)
            RETURNING *
            "#,
        )
        .bind(order_item_id)
        .bind(customization_option_id)
        .bind(option_name)
        .bind(additional_price)
        .fetch_one(pool)
        .await?;

        Ok(customization)
    }

    /// Update order item
    pub async fn update(
        pool: &PgPool,
        id: Uuid,
        quantity: i32,
        unit_price: Decimal,
        total_price: Decimal,
        notes: Option<&str>,
    ) -> AppResult<OrderItem> {
        let item = sqlx::query_as::<_, OrderItem>(
            r#"
            UPDATE order_items
            SET quantity = $1, unit_price = $2, total_price = $3, notes = $4, updated_at = NOW()
            WHERE id = $5
            RETURNING *
            "#,
        )
        .bind(quantity)
        .bind(unit_price)
        .bind(total_price)
        .bind(notes)
        .bind(id)
        .fetch_one(pool)
        .await?;

        Ok(item)
    }

    /// Update order item status
    pub async fn update_status(pool: &PgPool, id: Uuid, status: &str) -> AppResult<OrderItem> {
        let item = sqlx::query_as::<_, OrderItem>(
            r#"
            UPDATE order_items
            SET status = $1, updated_at = NOW()
            WHERE id = $2
            RETURNING *
            "#,
        )
        .bind(status)
        .bind(id)
        .fetch_one(pool)
        .await?;

        Ok(item)
    }

    /// Cancel order item
    pub async fn cancel(pool: &PgPool, id: Uuid) -> AppResult<OrderItem> {
        let item = sqlx::query_as::<_, OrderItem>(
            r#"
            UPDATE order_items
            SET status = 'cancelled', updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .fetch_one(pool)
        .await?;

        Ok(item)
    }

    /// Calculate total for all non-cancelled items in an order
    pub async fn calculate_order_total(pool: &PgPool, order_id: Uuid) -> AppResult<Decimal> {
        let result: (Decimal,) = sqlx::query_as(
            r#"
            SELECT COALESCE(SUM(total_price), 0) as total
            FROM order_items
            WHERE order_id = $1 AND status != 'cancelled'
            "#,
        )
        .bind(order_id)
        .fetch_one(pool)
        .await?;

        Ok(result.0)
    }

    /// Delete all items for an order (used when cancelling entire order)
    pub async fn delete_by_order(pool: &PgPool, order_id: Uuid) -> AppResult<u64> {
        let result = sqlx::query(
            r#"
            DELETE FROM order_items WHERE order_id = $1
            "#,
        )
        .bind(order_id)
        .execute(pool)
        .await?;

        Ok(result.rows_affected())
    }
}
