//! Tab Repository
//!
//! Database operations for tabs (comandas) and related history tables.

use chrono::Utc;
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::{
    Tab, TabFilter, TabItemTransfer, TabLocationHistory, TabMergeHistory, TabStatus, TabType,
};

/// Parameters for creating a new tab
#[derive(Debug, Clone)]
pub struct CreateTabParams {
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    pub session_id: Option<Uuid>,
    pub tab_number: String,
    pub tab_type: TabType,
    pub customer_name: String,
    pub customer_phone: Option<String>,
    pub customer_document: Option<String>,
    pub current_table_id: Option<Uuid>,
    pub current_area_id: Option<Uuid>,
    pub minimum_consumption: Decimal,
}

pub struct TabRepository;

impl TabRepository {
    // ========================================================================
    // CRUD Operations
    // ========================================================================

    /// Create a new tab
    pub async fn create(pool: &PgPool, params: CreateTabParams) -> Result<Tab, sqlx::Error> {
        sqlx::query_as::<_, Tab>(
            r#"
            INSERT INTO tabs (
                tenant_id, unit_id, session_id, tab_number, type,
                customer_name, customer_phone, customer_document,
                current_table_id, current_area_id, minimum_consumption,
                status, subtotal, discount, service_fee, service_fee_pct,
                reservation_fee, include_service_fee, include_reservation_fee, total,
                opened_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, 'open', 0, 0, 0, 10.00, 0, true, false, 0, NOW())
            RETURNING *
            "#,
        )
        .bind(params.tenant_id)
        .bind(params.unit_id)
        .bind(params.session_id)
        .bind(params.tab_number)
        .bind(params.tab_type.to_string())
        .bind(params.customer_name)
        .bind(params.customer_phone)
        .bind(params.customer_document)
        .bind(params.current_table_id)
        .bind(params.current_area_id)
        .bind(params.minimum_consumption)
        .fetch_one(pool)
        .await
    }

    /// Find tab by ID and tenant
    pub async fn find_by_id_and_tenant(
        pool: &PgPool,
        id: Uuid,
        tenant_id: Uuid,
    ) -> Result<Option<Tab>, sqlx::Error> {
        sqlx::query_as::<_, Tab>(
            r#"
            SELECT * FROM tabs
            WHERE id = $1 AND tenant_id = $2
            "#,
        )
        .bind(id)
        .bind(tenant_id)
        .fetch_optional(pool)
        .await
    }

    /// Find tab by ID only (for internal use)
    pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Tab>, sqlx::Error> {
        sqlx::query_as::<_, Tab>(
            r#"
            SELECT * FROM tabs
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(pool)
        .await
    }

    /// Find open tabs by session
    pub async fn find_open_by_session(
        pool: &PgPool,
        session_id: Uuid,
    ) -> Result<Vec<Tab>, sqlx::Error> {
        sqlx::query_as::<_, Tab>(
            r#"
            SELECT * FROM tabs
            WHERE session_id = $1 AND status = 'open'
            ORDER BY opened_at ASC
            "#,
        )
        .bind(session_id)
        .fetch_all(pool)
        .await
    }

    /// List tabs by unit with filters
    /// Uses parameterized queries to prevent SQL injection
    pub async fn list_by_unit(
        pool: &PgPool,
        unit_id: Uuid,
        tenant_id: Uuid,
        filter: &TabFilter,
    ) -> Result<Vec<Tab>, sqlx::Error> {
        let limit = filter.limit.unwrap_or(50);
        let offset = filter.offset.unwrap_or(0);

        // Build query dynamically with proper parameter counting
        let mut conditions = vec!["unit_id = $1".to_string(), "tenant_id = $2".to_string()];
        let mut param_count = 2;

        if filter.status.is_some() {
            param_count += 1;
            conditions.push(format!("status = ${}", param_count));
        }

        if filter.tab_type.is_some() {
            param_count += 1;
            conditions.push(format!("type = ${}", param_count));
        }

        if filter.table_id.is_some() {
            param_count += 1;
            conditions.push(format!("current_table_id = ${}", param_count));
        }

        if filter.session_id.is_some() {
            param_count += 1;
            conditions.push(format!("session_id = ${}", param_count));
        }

        let limit_param = param_count + 1;
        let offset_param = param_count + 2;

        let query = format!(
            "SELECT * FROM tabs WHERE {} ORDER BY opened_at DESC LIMIT ${} OFFSET ${}",
            conditions.join(" AND "),
            limit_param,
            offset_param
        );

        let mut sql_query = sqlx::query_as::<_, Tab>(&query)
            .bind(unit_id)
            .bind(tenant_id);

        if let Some(ref status) = filter.status {
            sql_query = sql_query.bind(status);
        }

        if let Some(ref tab_type) = filter.tab_type {
            sql_query = sql_query.bind(tab_type);
        }

        if let Some(table_id) = filter.table_id {
            sql_query = sql_query.bind(table_id);
        }

        if let Some(session_id) = filter.session_id {
            sql_query = sql_query.bind(session_id);
        }

        sql_query = sql_query.bind(limit).bind(offset);

        sql_query.fetch_all(pool).await
    }

    /// Count tabs by unit with filters
    /// Uses parameterized queries to prevent SQL injection
    pub async fn count_by_unit(
        pool: &PgPool,
        unit_id: Uuid,
        tenant_id: Uuid,
        filter: &TabFilter,
    ) -> Result<i64, sqlx::Error> {
        // Build query dynamically with proper parameter counting
        let mut conditions = vec!["unit_id = $1".to_string(), "tenant_id = $2".to_string()];
        let mut param_count = 2;

        if filter.status.is_some() {
            param_count += 1;
            conditions.push(format!("status = ${}", param_count));
        }

        if filter.tab_type.is_some() {
            param_count += 1;
            conditions.push(format!("type = ${}", param_count));
        }

        if filter.table_id.is_some() {
            param_count += 1;
            conditions.push(format!("current_table_id = ${}", param_count));
        }

        if filter.session_id.is_some() {
            param_count += 1;
            conditions.push(format!("session_id = ${}", param_count));
        }

        let query = format!(
            "SELECT COUNT(*) as count FROM tabs WHERE {}",
            conditions.join(" AND ")
        );

        let mut sql_query = sqlx::query_as::<_, (i64,)>(&query)
            .bind(unit_id)
            .bind(tenant_id);

        if let Some(ref status) = filter.status {
            sql_query = sql_query.bind(status);
        }

        if let Some(ref tab_type) = filter.tab_type {
            sql_query = sql_query.bind(tab_type);
        }

        if let Some(table_id) = filter.table_id {
            sql_query = sql_query.bind(table_id);
        }

        if let Some(session_id) = filter.session_id {
            sql_query = sql_query.bind(session_id);
        }

        let result: (i64,) = sql_query.fetch_one(pool).await?;

        Ok(result.0)
    }

    /// List open tabs by unit
    pub async fn list_open_by_unit(
        pool: &PgPool,
        unit_id: Uuid,
        tenant_id: Uuid,
        filter: &TabFilter,
    ) -> Result<Vec<Tab>, sqlx::Error> {
        let mut filter = filter.clone();
        filter.status = Some("open".to_string());
        Self::list_by_unit(pool, unit_id, tenant_id, &filter).await
    }

    // ========================================================================
    // Status Operations
    // ========================================================================

    /// Update tab status
    pub async fn update_status(
        pool: &PgPool,
        id: Uuid,
        status: TabStatus,
    ) -> Result<Tab, sqlx::Error> {
        let closed_at = if matches!(
            status,
            TabStatus::Paid | TabStatus::Cancelled | TabStatus::ClosedUnpaid
        ) {
            Some(Utc::now())
        } else {
            None
        };

        sqlx::query_as::<_, Tab>(
            r#"
            UPDATE tabs
            SET status = $2, closed_at = COALESCE($3, closed_at), updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(status.to_string())
        .bind(closed_at)
        .fetch_one(pool)
        .await
    }

    /// Close tab without payment (manager action)
    pub async fn close_unpaid(
        pool: &PgPool,
        id: Uuid,
        user_id: Uuid,
        reason: &str,
    ) -> Result<Tab, sqlx::Error> {
        sqlx::query_as::<_, Tab>(
            r#"
            UPDATE tabs
            SET status = 'closed_unpaid',
                closed_unpaid_by = $2,
                closed_unpaid_reason = $3,
                closed_at = NOW(),
                updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(user_id)
        .bind(reason)
        .fetch_one(pool)
        .await
    }

    // ========================================================================
    // Location Operations
    // ========================================================================

    /// Update tab location
    pub async fn update_location(
        pool: &PgPool,
        id: Uuid,
        table_id: Option<Uuid>,
        area_id: Option<Uuid>,
    ) -> Result<Tab, sqlx::Error> {
        sqlx::query_as::<_, Tab>(
            r#"
            UPDATE tabs
            SET current_table_id = $2, current_area_id = $3, updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(table_id)
        .bind(area_id)
        .fetch_one(pool)
        .await
    }

    /// Create location history entry
    pub async fn create_location_history(
        pool: &PgPool,
        tab_id: Uuid,
        table_id: Option<Uuid>,
        area_id: Option<Uuid>,
        moved_by: Uuid,
    ) -> Result<TabLocationHistory, sqlx::Error> {
        sqlx::query_as::<_, TabLocationHistory>(
            r#"
            INSERT INTO tab_location_history (tab_id, table_id, area_id, moved_by, moved_at)
            VALUES ($1, $2, $3, $4, NOW())
            RETURNING *
            "#,
        )
        .bind(tab_id)
        .bind(table_id)
        .bind(area_id)
        .bind(moved_by)
        .fetch_one(pool)
        .await
    }

    /// Get location history for tab
    pub async fn get_location_history(
        pool: &PgPool,
        tab_id: Uuid,
    ) -> Result<Vec<TabLocationHistory>, sqlx::Error> {
        sqlx::query_as::<_, TabLocationHistory>(
            r#"
            SELECT * FROM tab_location_history
            WHERE tab_id = $1
            ORDER BY moved_at DESC
            "#,
        )
        .bind(tab_id)
        .fetch_all(pool)
        .await
    }

    // ========================================================================
    // Fees Operations
    // ========================================================================

    /// Update tab fees and recalculate total
    pub async fn update_fees(
        pool: &PgPool,
        id: Uuid,
        include_service_fee: Option<bool>,
        service_fee_pct: Option<rust_decimal::Decimal>,
        include_reservation_fee: Option<bool>,
        reservation_fee: Option<rust_decimal::Decimal>,
        discount: Option<rust_decimal::Decimal>,
    ) -> Result<Tab, sqlx::Error> {
        // First get current tab to calculate new values
        let tab = sqlx::query_as::<_, Tab>("SELECT * FROM tabs WHERE id = $1")
            .bind(id)
            .fetch_one(pool)
            .await?;

        let new_include_service = include_service_fee.unwrap_or(tab.include_service_fee);
        let new_service_pct = service_fee_pct.unwrap_or(tab.service_fee_pct);
        let new_include_reservation =
            include_reservation_fee.unwrap_or(tab.include_reservation_fee);
        let new_reservation_fee = reservation_fee.unwrap_or(tab.reservation_fee);
        let new_discount = discount.unwrap_or(tab.discount);

        // Calculate new service fee
        let new_service_fee = if new_include_service {
            tab.subtotal * new_service_pct / rust_decimal::Decimal::from(100)
        } else {
            rust_decimal::Decimal::ZERO
        };

        // Calculate new reservation fee
        let actual_reservation_fee = if new_include_reservation {
            new_reservation_fee
        } else {
            rust_decimal::Decimal::ZERO
        };

        // Calculate new total
        let new_total = tab.subtotal + new_service_fee + actual_reservation_fee - new_discount;

        sqlx::query_as::<_, Tab>(
            r#"
            UPDATE tabs
            SET include_service_fee = $2,
                service_fee_pct = $3,
                service_fee = $4,
                include_reservation_fee = $5,
                reservation_fee = $6,
                discount = $7,
                total = $8,
                updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(new_include_service)
        .bind(new_service_pct)
        .bind(new_service_fee)
        .bind(new_include_reservation)
        .bind(actual_reservation_fee)
        .bind(new_discount)
        .bind(new_total)
        .fetch_one(pool)
        .await
    }

    /// Update tab subtotal (called when orders change)
    pub async fn update_subtotal(
        pool: &PgPool,
        id: Uuid,
        subtotal: rust_decimal::Decimal,
    ) -> Result<Tab, sqlx::Error> {
        // First get current tab to recalculate fees
        let tab = sqlx::query_as::<_, Tab>("SELECT * FROM tabs WHERE id = $1")
            .bind(id)
            .fetch_one(pool)
            .await?;

        // Calculate service fee based on new subtotal
        let service_fee = if tab.include_service_fee {
            subtotal * tab.service_fee_pct / rust_decimal::Decimal::from(100)
        } else {
            rust_decimal::Decimal::ZERO
        };

        // Calculate reservation fee
        let reservation_fee = if tab.include_reservation_fee {
            tab.reservation_fee
        } else {
            rust_decimal::Decimal::ZERO
        };

        // Calculate new total
        let total = subtotal + service_fee + reservation_fee - tab.discount;

        sqlx::query_as::<_, Tab>(
            r#"
            UPDATE tabs
            SET subtotal = $2, service_fee = $3, total = $4, updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(subtotal)
        .bind(service_fee)
        .bind(total)
        .fetch_one(pool)
        .await
    }

    // ========================================================================
    // Merge Operations
    // ========================================================================

    /// Mark tab as merged
    pub async fn mark_as_merged(
        pool: &PgPool,
        source_id: Uuid,
        target_id: Uuid,
    ) -> Result<Tab, sqlx::Error> {
        sqlx::query_as::<_, Tab>(
            r#"
            UPDATE tabs
            SET status = 'merged', merged_into_tab_id = $2, updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(source_id)
        .bind(target_id)
        .fetch_one(pool)
        .await
    }

    /// Create merge history entry
    pub async fn create_merge_history(
        pool: &PgPool,
        source_tab_id: Uuid,
        target_tab_id: Uuid,
        merged_by: Uuid,
        reason: Option<String>,
    ) -> Result<TabMergeHistory, sqlx::Error> {
        sqlx::query_as::<_, TabMergeHistory>(
            r#"
            INSERT INTO tab_merge_history (source_tab_id, target_tab_id, merged_by, reason, merged_at)
            VALUES ($1, $2, $3, $4, NOW())
            RETURNING *
            "#,
        )
        .bind(source_tab_id)
        .bind(target_tab_id)
        .bind(merged_by)
        .bind(reason)
        .fetch_one(pool)
        .await
    }

    /// Get merge history for tab (as target)
    pub async fn get_merge_history(
        pool: &PgPool,
        target_tab_id: Uuid,
    ) -> Result<Vec<TabMergeHistory>, sqlx::Error> {
        sqlx::query_as::<_, TabMergeHistory>(
            r#"
            SELECT * FROM tab_merge_history
            WHERE target_tab_id = $1
            ORDER BY merged_at DESC
            "#,
        )
        .bind(target_tab_id)
        .fetch_all(pool)
        .await
    }

    // ========================================================================
    // Transfer Operations
    // ========================================================================

    /// Create item transfer record
    pub async fn create_item_transfer(
        pool: &PgPool,
        order_item_id: Uuid,
        from_tab_id: Uuid,
        to_tab_id: Uuid,
        quantity: i32,
        transferred_by: Uuid,
        reason: Option<String>,
    ) -> Result<TabItemTransfer, sqlx::Error> {
        sqlx::query_as::<_, TabItemTransfer>(
            r#"
            INSERT INTO tab_item_transfers (
                order_item_id, from_tab_id, to_tab_id, quantity, transferred_by, reason, transferred_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, NOW())
            RETURNING *
            "#,
        )
        .bind(order_item_id)
        .bind(from_tab_id)
        .bind(to_tab_id)
        .bind(quantity)
        .bind(transferred_by)
        .bind(reason)
        .fetch_one(pool)
        .await
    }

    /// Get transfer history for tab
    pub async fn get_transfer_history(
        pool: &PgPool,
        tab_id: Uuid,
    ) -> Result<Vec<TabItemTransfer>, sqlx::Error> {
        sqlx::query_as::<_, TabItemTransfer>(
            r#"
            SELECT * FROM tab_item_transfers
            WHERE from_tab_id = $1 OR to_tab_id = $1
            ORDER BY transferred_at DESC
            "#,
        )
        .bind(tab_id)
        .fetch_all(pool)
        .await
    }

    // ========================================================================
    // Tab Number Generation
    // ========================================================================

    /// Generate next tab number for session (e.g., "05-A", "05-B")
    pub async fn generate_session_tab_number(
        pool: &PgPool,
        session_id: Uuid,
        table_number: &str,
    ) -> Result<String, sqlx::Error> {
        let count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) FROM tabs
            WHERE session_id = $1 AND status != 'merged'
            "#,
        )
        .bind(session_id)
        .fetch_one(pool)
        .await?;

        let letter = (b'A' + count.0 as u8) as char;
        Ok(format!("{}-{}", table_number, letter))
    }

    /// Generate next standalone tab number for today
    /// Uses MAX to find the highest number used, avoiding conflicts with gaps
    pub async fn generate_standalone_tab_number(
        pool: &PgPool,
        unit_id: Uuid,
    ) -> Result<String, sqlx::Error> {
        let result: (Option<i32>,) = sqlx::query_as(
            r#"
            SELECT MAX(
                CASE
                    WHEN tab_number ~ '^\d+$' THEN tab_number::INTEGER
                    ELSE 0
                END
            )
            FROM tabs
            WHERE unit_id = $1
              AND type = 'standalone'
              AND timezone('UTC', opened_at)::DATE = CURRENT_DATE
            "#,
        )
        .bind(unit_id)
        .fetch_one(pool)
        .await?;

        let next_number = result.0.unwrap_or(0) + 1;
        Ok(format!("{:04}", next_number))
    }

    pub async fn count_occupied_tables(
        pool: &PgPool,
        unit_id: Uuid,
        tenant_id: Uuid,
    ) -> Result<i64, sqlx::Error> {
        let (count,): (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(DISTINCT current_table_id)
            FROM tabs
            WHERE unit_id = $1
              AND tenant_id = $2
              AND status = 'open'
              AND current_table_id IS NOT NULL
            "#,
        )
        .bind(unit_id)
        .bind(tenant_id)
        .fetch_one(pool)
        .await?;

        Ok(count)
    }

    pub async fn sum_revenue_today(
        pool: &PgPool,
        unit_id: Uuid,
        tenant_id: Uuid,
    ) -> Result<Decimal, sqlx::Error> {
        let (sum,): (Option<Decimal>,) = sqlx::query_as(
            r#"
            SELECT COALESCE(SUM(subtotal + service_fee + reservation_fee - discount), 0)
            FROM tabs
            WHERE unit_id = $1
              AND tenant_id = $2
              AND status = 'paid'
              AND paid_at >= CURRENT_DATE
            "#,
        )
        .bind(unit_id)
        .bind(tenant_id)
        .fetch_one(pool)
        .await?;

        Ok(sum.unwrap_or(Decimal::ZERO))
    }

    pub async fn count_closed_today(
        pool: &PgPool,
        unit_id: Uuid,
        tenant_id: Uuid,
    ) -> Result<i64, sqlx::Error> {
        let (count,): (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM tabs
            WHERE unit_id = $1
              AND tenant_id = $2
              AND status IN ('paid', 'closed')
              AND closed_at >= CURRENT_DATE
            "#,
        )
        .bind(unit_id)
        .bind(tenant_id)
        .fetch_one(pool)
        .await?;

        Ok(count)
    }
}
