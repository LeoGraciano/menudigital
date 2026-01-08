//! Cashier Server Functions
//!
//! Server functions for cashier operations.
//! Supports both Confirmation Mode (external payment) and Full Mode (internal payment processing).

use dioxus::prelude::*;

use crate::shared::models::cashier::{
    CashierMode, CashierOrderItem, CashierTabDetails, CashierTabResponse, CashierTabsResponse,
    ConfirmExternalPaymentRequest, ConfirmPaymentResponse, PaymentMethodHint,
    ReopenTabResponse,
};

/// Get all tabs for cashier display
/// Returns tabs filtered by status along with the unit's cashier mode
#[server]
pub async fn get_cashier_tabs(
    unit_id: String,
    status_filter: Option<String>,
) -> Result<CashierTabsResponse, ServerFnError> {
    use chrono::Utc;
    use std::str::FromStr;
    use uuid::Uuid;

    use crate::server::{
        db::get_pool,
        repositories::{order_repository::OrderRepository, tab_repository::TabRepository},
    };
    use crate::shared::models::tab::{TabStatus, TabType};

    let unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID de unidade inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get unit to find tenant_id and cashier_mode
    let unit = crate::server::repositories::unit_repository::find_by_id_any_tenant(pool, unit_uuid)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    // Get cashier mode from unit settings (default to confirmation)
    let cashier_mode = unit
        .settings
        .as_ref()
        .and_then(|s| s.get("cashier_mode"))
        .and_then(|v| v.as_str())
        .and_then(|s| CashierMode::from_str(s).ok())
        .unwrap_or(CashierMode::Confirmation);

    // Build filter based on status_filter
    let filter = crate::server::models::TabFilter {
        status: status_filter.clone(),
        ..Default::default()
    };

    // Get tabs
    let tabs = TabRepository::list_by_unit(pool, unit_uuid, unit.tenant_id, &filter)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar comandas: {}", e)))?;

    let now = Utc::now();
    let mut responses = Vec::new();

    for tab in tabs {
        // Get table info if session-based
        let (table_id, table_number, table_name) = if let Some(tid) = tab.current_table_id {
            match crate::server::repositories::table_repository::find_by_id(
                pool,
                tid,
            )
            .await
            {
                Ok(Some(table)) => (
                    Some(table.id.to_string()),
                    Some(table.number.to_string()),
                    table.display_name,
                ),
                _ => (Some(tid.to_string()), None, None),
            }
        } else {
            (None, None, None)
        };

        // Count orders
        let order_filter = crate::server::models::order::OrderFilter::default();
        let orders_count =
            OrderRepository::count_by_tab(pool, tab.id, unit.tenant_id, &order_filter)
                .await
                .unwrap_or(0) as i32;

        let pending_filter = crate::server::models::order::OrderFilter {
            status: Some("pending".to_string()),
            ..Default::default()
        };
        let pending_orders_count =
            OrderRepository::count_by_tab(pool, tab.id, unit.tenant_id, &pending_filter)
                .await
                .unwrap_or(0) as i32;

        // Calculate duration
        let duration = now.signed_duration_since(tab.opened_at);
        let duration_minutes = duration.num_minutes();

        // Check if can reopen (within 30 min of payment)
        let can_reopen = tab.paid_at.map_or(false, |paid| {
            let since_paid = now.signed_duration_since(paid);
            since_paid.num_minutes() < 30
        });

        // Parse payment method hint
        let payment_method_hint = tab
            .payment_method_hint
            .as_ref()
            .and_then(|s| PaymentMethodHint::from_str(s).ok());

        responses.push(CashierTabResponse {
            id: tab.id.to_string(),
            unit_id: tab.unit_id.to_string(),
            tab_number: tab.tab_number.clone(),
            tab_type: TabType::from_str(&tab.tab_type).unwrap_or(TabType::Standalone),
            status: TabStatus::from_str(&tab.status).unwrap_or(TabStatus::Open),
            customer_name: tab.customer_name.clone(),
            customer_count: 1, // TODO: get from session if available
            table_id,
            table_number,
            table_name,
            subtotal: tab.subtotal,
            discount: tab.discount,
            service_fee: tab.service_fee,
            service_fee_pct: tab.service_fee_pct,
            total: tab.total,
            opened_at: tab.opened_at.to_rfc3339(),
            paid_at: tab.paid_at.map(|p| p.to_rfc3339()),
            duration_minutes,
            orders_count,
            pending_orders_count,
            payment_confirmed_externally: tab.payment_confirmed_externally,
            payment_method_hint,
            can_reopen,
        });
    }

    // Count by status for summary
    let awaiting_filter = crate::server::models::TabFilter {
        status: Some("awaiting_payment".to_string()),
        ..Default::default()
    };
    let awaiting_payment_count =
        TabRepository::count_by_unit(pool, unit_uuid, unit.tenant_id, &awaiting_filter)
            .await
            .unwrap_or(0) as i32;

    let open_filter = crate::server::models::TabFilter {
        status: Some("open".to_string()),
        ..Default::default()
    };
    let open_count = TabRepository::count_by_unit(pool, unit_uuid, unit.tenant_id, &open_filter)
        .await
        .unwrap_or(0) as i32;

    // Count paid today
    let paid_today_count = sqlx::query_scalar::<_, i64>(
        r#"
        SELECT COUNT(*) FROM tabs
        WHERE unit_id = $1 AND tenant_id = $2
        AND status = 'paid'
        AND DATE(paid_at) = CURRENT_DATE
        "#,
    )
    .bind(unit_uuid)
    .bind(unit.tenant_id)
    .fetch_one(pool)
    .await
    .unwrap_or(0) as i32;

    Ok(CashierTabsResponse {
        tabs: responses,
        cashier_mode,
        awaiting_payment_count,
        open_count,
        paid_today_count,
    })
}

/// Get tab details with items for cashier modal
#[server]
pub async fn get_cashier_tab_details(tab_id: String) -> Result<CashierTabDetails, ServerFnError> {
    use chrono::Utc;
    use std::str::FromStr;
    use uuid::Uuid;

    use crate::server::{db::get_pool, repositories::tab_repository::TabRepository};
    use crate::shared::models::tab::{TabStatus, TabType};

    let tab_uuid =
        Uuid::parse_str(&tab_id).map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get tab
    let tab = TabRepository::find_by_id(pool, tab_uuid)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Comanda não encontrada"))?;

    // Get order items for this tab
    let items = sqlx::query_as::<_, (String, String, i32, rust_decimal::Decimal, rust_decimal::Decimal, Option<String>)>(
        r#"
        SELECT
            oi.id::text,
            COALESCE(mi.name, 'Item removido') as menu_item_name,
            oi.quantity,
            oi.unit_price,
            oi.total_price,
            oi.notes
        FROM order_items oi
        JOIN orders o ON oi.order_id = o.id
        LEFT JOIN menu_items mi ON oi.menu_item_id = mi.id
        WHERE o.tab_id = $1
        ORDER BY oi.created_at ASC
        "#,
    )
    .bind(tab_uuid)
    .fetch_all(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar itens: {}", e)))?;

    let cashier_items: Vec<CashierOrderItem> = items
        .into_iter()
        .map(|(id, name, qty, unit_price, total_price, notes)| CashierOrderItem {
            id,
            menu_item_name: name,
            quantity: qty,
            unit_price,
            total_price,
            notes,
        })
        .collect();

    // Get table info
    let (table_id, table_number, table_name) = if let Some(tid) = tab.current_table_id {
        match crate::server::repositories::table_repository::find_by_id(pool, tid)
            .await
        {
            Ok(Some(table)) => (
                Some(table.id.to_string()),
                Some(table.number.to_string()),
                table.display_name,
            ),
            _ => (Some(tid.to_string()), None, None),
        }
    } else {
        (None, None, None)
    };

    let now = Utc::now();
    let duration = now.signed_duration_since(tab.opened_at);
    let duration_minutes = duration.num_minutes();

    let can_reopen = tab.paid_at.map_or(false, |paid| {
        let since_paid = now.signed_duration_since(paid);
        since_paid.num_minutes() < 30
    });

    let payment_method_hint = tab
        .payment_method_hint
        .as_ref()
        .and_then(|s| PaymentMethodHint::from_str(s).ok());

    let tab_response = CashierTabResponse {
        id: tab.id.to_string(),
        unit_id: tab.unit_id.to_string(),
        tab_number: tab.tab_number.clone(),
        tab_type: TabType::from_str(&tab.tab_type).unwrap_or(TabType::Standalone),
        status: TabStatus::from_str(&tab.status).unwrap_or(TabStatus::Open),
        customer_name: tab.customer_name.clone(),
        customer_count: 1,
        table_id,
        table_number,
        table_name,
        subtotal: tab.subtotal,
        discount: tab.discount,
        service_fee: tab.service_fee,
        service_fee_pct: tab.service_fee_pct,
        total: tab.total,
        opened_at: tab.opened_at.to_rfc3339(),
        paid_at: tab.paid_at.map(|p| p.to_rfc3339()),
        duration_minutes,
        orders_count: cashier_items.len() as i32,
        pending_orders_count: 0, // Items are already ordered
        payment_confirmed_externally: tab.payment_confirmed_externally,
        payment_method_hint,
        can_reopen,
    };

    Ok(CashierTabDetails {
        tab: tab_response,
        items: cashier_items,
    })
}

/// Confirm external payment (Confirmation Mode)
/// Marks tab as paid without recording detailed payment info
#[server]
pub async fn confirm_external_payment(
    request: ConfirmExternalPaymentRequest,
) -> Result<ConfirmPaymentResponse, ServerFnError> {
    use chrono::Utc;
    use uuid::Uuid;

    use crate::server::db::get_pool;

    let tab_uuid = Uuid::parse_str(&request.tab_id)
        .map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get tab to validate
    let tab = sqlx::query_as::<_, crate::server::models::Tab>(
        "SELECT * FROM tabs WHERE id = $1",
    )
    .bind(tab_uuid)
    .fetch_optional(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
    .ok_or_else(|| ServerFnError::new("Comanda não encontrada"))?;

    // Validate status - must be awaiting_payment or open
    if tab.status != "awaiting_payment" && tab.status != "open" {
        return Err(ServerFnError::new(format!(
            "Comanda não pode ser fechada. Status atual: {}",
            tab.status
        )));
    }

    let now = Utc::now();
    let payment_hint = request
        .payment_method_hint
        .map(|h| h.to_string());

    // Update tab to paid
    sqlx::query(
        r#"
        UPDATE tabs
        SET status = 'paid',
            paid_at = $2,
            payment_confirmed_externally = true,
            payment_method_hint = $3,
            closed_at = $2,
            updated_at = $2
        WHERE id = $1
        "#,
    )
    .bind(tab_uuid)
    .bind(now)
    .bind(&payment_hint)
    .execute(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao confirmar pagamento: {}", e)))?;

    // Check if session should be closed
    let mut session_closed = false;
    let mut table_freed = false;

    if let Some(session_id) = tab.session_id {
        // Check if all tabs in session are paid
        let unpaid_count = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT COUNT(*) FROM tabs
            WHERE session_id = $1 AND status NOT IN ('paid', 'cancelled', 'merged', 'closed_unpaid')
            "#,
        )
        .bind(session_id)
        .fetch_one(pool)
        .await
        .unwrap_or(1);

        if unpaid_count == 0 {
            // Close session
            sqlx::query(
                "UPDATE table_sessions SET status = 'closed', ended_at = $2 WHERE id = $1",
            )
            .bind(session_id)
            .bind(now)
            .execute(pool)
            .await
            .ok();

            session_closed = true;

            // Free table if session has one
            if let Some(table_id) = tab.current_table_id {
                sqlx::query("UPDATE tables SET status = 'available' WHERE id = $1")
                    .bind(table_id)
                    .execute(pool)
                    .await
                    .ok();

                table_freed = true;
            }
        }
    }

    Ok(ConfirmPaymentResponse {
        success: true,
        tab_id: request.tab_id,
        message: if session_closed {
            "Pagamento confirmado. Sessão fechada e mesa liberada.".to_string()
        } else {
            "Pagamento confirmado.".to_string()
        },
        session_closed,
        table_freed,
    })
}

/// Reopen a recently closed tab (within 30 minutes)
/// Only for Confirmation Mode - allows correction of accidental confirmations
#[server]
pub async fn reopen_tab(tab_id: String) -> Result<ReopenTabResponse, ServerFnError> {
    use chrono::Utc;
    use uuid::Uuid;

    use crate::server::db::get_pool;

    let tab_uuid =
        Uuid::parse_str(&tab_id).map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get tab
    let tab = sqlx::query_as::<_, crate::server::models::Tab>("SELECT * FROM tabs WHERE id = $1")
        .bind(tab_uuid)
        .fetch_optional(pool)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Comanda não encontrada"))?;

    // Validate - must be paid
    if tab.status != "paid" {
        return Err(ServerFnError::new(
            "Apenas comandas pagas podem ser reabertas",
        ));
    }

    // Validate - must be within 30 minutes
    let now = Utc::now();
    if let Some(paid_at) = tab.paid_at {
        let since_paid = now.signed_duration_since(paid_at);
        if since_paid.num_minutes() >= 30 {
            return Err(ServerFnError::new(
                "Comanda só pode ser reaberta até 30 minutos após o pagamento",
            ));
        }
    } else {
        return Err(ServerFnError::new(
            "Comanda não possui data de pagamento registrada",
        ));
    }

    // Must have been externally confirmed (confirmation mode only)
    if !tab.payment_confirmed_externally {
        return Err(ServerFnError::new(
            "Apenas comandas do modo conferência podem ser reabertas",
        ));
    }

    // Reopen tab
    sqlx::query(
        r#"
        UPDATE tabs
        SET status = 'awaiting_payment',
            paid_at = NULL,
            payment_confirmed_externally = false,
            payment_method_hint = NULL,
            closed_at = NULL,
            updated_at = $2
        WHERE id = $1
        "#,
    )
    .bind(tab_uuid)
    .bind(now)
    .execute(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao reabrir comanda: {}", e)))?;

    // Reopen session if it was closed
    if let Some(session_id) = tab.session_id {
        sqlx::query(
            "UPDATE table_sessions SET status = 'awaiting_payment', ended_at = NULL WHERE id = $1 AND status = 'closed'",
        )
        .bind(session_id)
        .execute(pool)
        .await
        .ok();

        // Re-occupy table
        if let Some(table_id) = tab.current_table_id {
            sqlx::query("UPDATE tables SET status = 'occupied' WHERE id = $1")
                .bind(table_id)
                .execute(pool)
                .await
                .ok();
        }
    }

    Ok(ReopenTabResponse {
        success: true,
        tab_id,
        message: "Comanda reaberta com sucesso".to_string(),
    })
}

/// Request payment (change tab status to awaiting_payment)
#[server]
pub async fn request_payment(tab_id: String) -> Result<(), ServerFnError> {
    use uuid::Uuid;

    use crate::server::{db::get_pool, repositories::tab_repository::TabRepository};
    use crate::server::models::TabStatus;

    let tab_uuid =
        Uuid::parse_str(&tab_id).map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get tab to validate
    let tab = TabRepository::find_by_id(pool, tab_uuid)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Comanda não encontrada"))?;

    // Must be open
    if tab.status != "open" {
        return Err(ServerFnError::new(format!(
            "Comanda não pode solicitar pagamento. Status atual: {}",
            tab.status
        )));
    }

    // Update status
    TabRepository::update_status(pool, tab_uuid, TabStatus::AwaitingPayment)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atualizar status: {}", e)))?;

    // Also update session status if exists
    if let Some(session_id) = tab.session_id {
        sqlx::query("UPDATE table_sessions SET status = 'awaiting_payment' WHERE id = $1")
            .bind(session_id)
            .execute(pool)
            .await
            .ok();
    }

    Ok(())
}
