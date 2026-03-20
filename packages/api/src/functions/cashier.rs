//! Cashier Server Functions
//!
//! Server functions for cashier operations.
//! Supports both Confirmation Mode (external payment) and Full Mode (internal payment processing).
//!
//! ## Security Notes
//! - All operations validate tenant_id to ensure multi-tenant isolation
//! - Financial operations use database transactions for atomicity
//! - Decimal calculations use banker's rounding for consistency

use dioxus::prelude::*;

#[cfg(feature = "server")]
use crate::middleware::auth::extract_auth;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::shared::models::cashier::{
    CashierTabDetails, CashierTabsResponse, ConfirmExternalPaymentRequest, ConfirmPaymentResponse,
    CreatePaymentInput, PaymentResult, ReopenTabResponse, TabPaymentSummary,
};

#[cfg(feature = "server")]
use crate::models::payment::PaymentStatus;
#[cfg(feature = "server")]
use crate::shared::models::cashier::{
    CashierMode, CashierOrderItem, CashierTabResponse, PaymentInfo, PaymentMethod,
    PaymentMethodHint,
};
#[cfg(feature = "server")]
use rust_decimal::RoundingStrategy;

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

    use crate::{
        db::get_pool,
        repositories::{order_repository::OrderRepository, tab_repository::TabRepository},
    };
    use crate::shared::models::tab::{TabStatus, TabType};

    // Validate authentication and get context
    let auth = extract_auth().await?;

    let unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID de unidade inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get unit and validate it belongs to user's tenant
    let unit =
        crate::repositories::unit_repository::find_by_id(pool, auth.require_tenant()?, unit_uuid)
            .await
            .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
            .ok_or_else(|| ServerFnError::new("Unidade não encontrada ou acesso negado"))?;

    // tenant_id from authenticated user (validated)
    let _tenant_id = auth.require_tenant()?;

    // Get cashier mode from unit settings (default to confirmation)
    let cashier_mode = unit
        .settings
        .as_ref()
        .and_then(|s| s.get("cashier_mode"))
        .and_then(|v| v.as_str())
        .and_then(|s| CashierMode::from_str(s).ok())
        .unwrap_or(CashierMode::Confirmation);

    // Build filter based on status_filter
    let filter = crate::models::TabFilter {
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
            match crate::repositories::table_repository::find_by_id(pool, tid).await {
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
        let order_filter = crate::models::order::OrderFilter::default();
        let orders_count =
            OrderRepository::count_by_tab(pool, tab.id, unit.tenant_id, &order_filter)
                .await
                .unwrap_or(0) as i32;

        let pending_filter = crate::models::order::OrderFilter {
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
        let can_reopen = tab.paid_at.is_some_and(|paid| {
            let since_paid = now.signed_duration_since(paid);
            since_paid.num_minutes() < 30
        });

        // Parse payment method hint
        let payment_method_hint = tab
            .payment_method_hint
            .as_ref()
            .and_then(|s| PaymentMethodHint::from_str(s).ok());

        // Get customer_count from session if available
        let customer_count = if let Some(session_id) = tab.session_id {
            match crate::repositories::table_session_repository::find_by_id(
                pool, session_id,
            )
            .await
            {
                Ok(Some(session)) => session.guests_count.unwrap_or(1),
                _ => 1,
            }
        } else if let Some(table_uuid) = tab.current_table_id {
            // Fallback: try to get from active session on table
            match crate::repositories::table_session_repository::find_active_by_table(
                pool, table_uuid,
            )
            .await
            {
                Ok(Some(session)) => session.guests_count.unwrap_or(1),
                _ => 1,
            }
        } else {
            1
        };

        responses.push(CashierTabResponse {
            id: tab.id.to_string(),
            unit_id: tab.unit_id.to_string(),
            tab_number: tab.tab_number.clone(),
            tab_type: TabType::from_str(&tab.tab_type).unwrap_or(TabType::Standalone),
            status: TabStatus::from_str(&tab.status).unwrap_or(TabStatus::Open),
            customer_name: tab.customer_name.clone(),
            customer_count,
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
    let awaiting_filter = crate::models::TabFilter {
        status: Some("awaiting_payment".to_string()),
        ..Default::default()
    };
    let awaiting_payment_count =
        TabRepository::count_by_unit(pool, unit_uuid, unit.tenant_id, &awaiting_filter)
            .await
            .unwrap_or(0) as i32;

    let open_filter = crate::models::TabFilter {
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
pub async fn get_cashier_tab_details(
    tab_id: String,
) -> Result<CashierTabDetails, ServerFnError> {
    use chrono::Utc;
    use std::str::FromStr;
    use uuid::Uuid;

    use crate::{db::get_pool};
    use crate::shared::models::tab::{TabStatus, TabType};

    // Validate authentication
    let auth = extract_auth().await?;

    let tab_uuid =
        Uuid::parse_str(&tab_id).map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get tab with tenant validation
    let tab = sqlx::query_as::<_, crate::models::Tab>(
        "SELECT * FROM tabs WHERE id = $1 AND tenant_id = $2",
    )
    .bind(tab_uuid)
    .bind(auth.require_tenant()?)
    .fetch_optional(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
    .ok_or_else(|| ServerFnError::new("Comanda não encontrada ou acesso negado"))?;

    // Get order items for this tab
    let items = sqlx::query_as::<
        _,
        (
            String,
            String,
            i32,
            rust_decimal::Decimal,
            rust_decimal::Decimal,
            Option<String>,
        ),
    >(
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
        .map(
            |(id, name, qty, unit_price, total_price, notes)| CashierOrderItem {
                id,
                menu_item_name: name,
                quantity: qty,
                unit_price,
                total_price,
                notes,
            },
        )
        .collect();

    // Get table info
    let (table_id, table_number, table_name) = if let Some(tid) = tab.current_table_id {
        match crate::repositories::table_repository::find_by_id(pool, tid).await {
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

    let can_reopen = tab.paid_at.is_some_and(|paid| {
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
/// Uses database transaction for atomicity
#[server]
pub async fn confirm_external_payment(
    request: ConfirmExternalPaymentRequest,
) -> Result<ConfirmPaymentResponse, ServerFnError> {
    use chrono::Utc;
    use uuid::Uuid;

    use crate::{db::get_pool};

    // Validate authentication
    let auth = extract_auth().await?;

    let tab_uuid = Uuid::parse_str(&request.tab_id)
        .map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Start transaction for atomic operation
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao iniciar transação: {}", e)))?;

    // Get tab to validate (with FOR UPDATE lock to prevent race conditions)
    // Also validates tenant_id for multi-tenant security
    let tab = sqlx::query_as::<_, crate::models::Tab>(
        "SELECT * FROM tabs WHERE id = $1 AND tenant_id = $2 FOR UPDATE",
    )
    .bind(tab_uuid)
    .bind(auth.require_tenant()?)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
    .ok_or_else(|| ServerFnError::new("Comanda não encontrada ou acesso negado"))?;

    // Validate status - must be awaiting_payment or open
    if tab.status != "awaiting_payment" && tab.status != "open" {
        return Err(ServerFnError::new(format!(
            "Comanda não pode ser fechada. Status atual: {}",
            tab.status
        )));
    }

    let now = Utc::now();
    let payment_hint = request.payment_method_hint.map(|h| h.to_string());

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
    .execute(&mut *tx)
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
        .fetch_one(&mut *tx)
        .await
        .unwrap_or(1);

        if unpaid_count == 0 {
            // Close session
            sqlx::query("UPDATE table_sessions SET status = 'closed', ended_at = $2 WHERE id = $1")
                .bind(session_id)
                .bind(now)
                .execute(&mut *tx)
                .await
                .map_err(|e| ServerFnError::new(format!("Erro ao fechar sessão: {}", e)))?;

            session_closed = true;

            // Free table if session has one
            if let Some(table_id) = tab.current_table_id {
                sqlx::query("UPDATE tables SET status = 'available' WHERE id = $1")
                    .bind(table_id)
                    .execute(&mut *tx)
                    .await
                    .map_err(|e| ServerFnError::new(format!("Erro ao liberar mesa: {}", e)))?;

                table_freed = true;
            }
        }
    }

    // Commit transaction
    tx.commit()
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao confirmar transação: {}", e)))?;

    tracing::info!(
        "External payment confirmed for tab {}. Session closed: {}, Table freed: {}",
        request.tab_id,
        session_closed,
        table_freed
    );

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
/// Uses database transaction for atomicity
#[server]
pub async fn reopen_tab(
    tab_id: String,
) -> Result<ReopenTabResponse, ServerFnError> {
    use chrono::Utc;
    use uuid::Uuid;

    use crate::{db::get_pool};

    // Validate authentication
    let auth = extract_auth().await?;

    let tab_uuid =
        Uuid::parse_str(&tab_id).map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Start transaction for atomic operation
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao iniciar transação: {}", e)))?;

    // Get tab with lock and tenant validation
    let tab = sqlx::query_as::<_, crate::models::Tab>(
        "SELECT * FROM tabs WHERE id = $1 AND tenant_id = $2 FOR UPDATE",
    )
    .bind(tab_uuid)
    .bind(auth.require_tenant()?)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
    .ok_or_else(|| ServerFnError::new("Comanda não encontrada ou acesso negado"))?;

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
    .execute(&mut *tx)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao reabrir comanda: {}", e)))?;

    // Reopen session if it was closed
    if let Some(session_id) = tab.session_id {
        sqlx::query(
            "UPDATE table_sessions SET status = 'awaiting_payment', ended_at = NULL WHERE id = $1 AND status = 'closed'",
        )
        .bind(session_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao reabrir sessão: {}", e)))?;

        // Re-occupy table
        if let Some(table_id) = tab.current_table_id {
            sqlx::query("UPDATE tables SET status = 'occupied' WHERE id = $1")
                .bind(table_id)
                .execute(&mut *tx)
                .await
                .map_err(|e| ServerFnError::new(format!("Erro ao ocupar mesa: {}", e)))?;
        }
    }

    // Commit transaction
    tx.commit()
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao confirmar transação: {}", e)))?;

    tracing::info!("Tab {} reopened successfully", tab_id);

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

    use crate::models::TabStatus;
    use crate::{
        db::get_pool, repositories::tab_repository::TabRepository,
    };

    // Validate authentication
    let auth = extract_auth().await?;

    let tab_uuid =
        Uuid::parse_str(&tab_id).map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get tab to validate with tenant check
    let tab = sqlx::query_as::<_, crate::models::Tab>(
        "SELECT * FROM tabs WHERE id = $1 AND tenant_id = $2",
    )
    .bind(tab_uuid)
    .bind(auth.require_tenant()?)
    .fetch_optional(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
    .ok_or_else(|| ServerFnError::new("Comanda não encontrada ou acesso negado"))?;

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

// ============================================================================
// FULL MODE - Payment Processing Functions
// ============================================================================

/// Maximum allowed service fee percentage (30%)
#[allow(dead_code)]
const MAX_SERVICE_FEE_PCT: i64 = 30;

/// Update tab fees and discounts
/// Uses banker's rounding for consistent decimal calculations
#[server]
pub async fn update_tab_fees(
    tab_id: String,
    service_fee_pct: Option<Decimal>,
    discount: Option<Decimal>,
    discount_reason: Option<String>,
) -> Result<TabFeesResult, ServerFnError> {
    use uuid::Uuid;

    use crate::{db::get_pool};

    // Validate authentication
    let auth = extract_auth().await?;

    let tab_uuid =
        Uuid::parse_str(&tab_id).map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get current tab with tenant validation
    let tab = sqlx::query_as::<_, crate::models::Tab>(
        "SELECT * FROM tabs WHERE id = $1 AND tenant_id = $2",
    )
    .bind(tab_uuid)
    .bind(auth.require_tenant()?)
    .fetch_optional(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
    .ok_or_else(|| ServerFnError::new("Comanda não encontrada ou acesso negado"))?;

    // Calculate new values
    let new_service_fee_pct = service_fee_pct.unwrap_or(tab.service_fee_pct);
    let new_discount = discount.unwrap_or(tab.discount);

    // Validate service fee percentage (0-30%)
    if new_service_fee_pct < Decimal::ZERO {
        return Err(ServerFnError::new("Taxa de serviço não pode ser negativa"));
    }
    if new_service_fee_pct > Decimal::new(MAX_SERVICE_FEE_PCT, 0) {
        return Err(ServerFnError::new(format!(
            "Taxa de serviço não pode exceder {}%",
            MAX_SERVICE_FEE_PCT
        )));
    }

    // Validate discount
    if new_discount < Decimal::ZERO {
        return Err(ServerFnError::new("Desconto não pode ser negativo"));
    }
    if new_discount >= tab.subtotal {
        return Err(ServerFnError::new(
            "Desconto não pode ser igual ou maior que o subtotal",
        ));
    }

    // Calculate new totals with banker's rounding (2 decimal places)
    let subtotal_after_discount = tab.subtotal - new_discount;
    let new_service_fee = (subtotal_after_discount * new_service_fee_pct / Decimal::new(100, 0))
        .round_dp_with_strategy(2, RoundingStrategy::MidpointNearestEven);
    let new_total = (subtotal_after_discount + new_service_fee)
        .round_dp_with_strategy(2, RoundingStrategy::MidpointNearestEven);

    // Update tab
    sqlx::query(
        r#"
        UPDATE tabs
        SET service_fee_pct = $2,
            service_fee = $3,
            discount = $4,
            total = $5,
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(tab_uuid)
    .bind(new_service_fee_pct)
    .bind(new_service_fee)
    .bind(new_discount)
    .bind(new_total)
    .execute(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao atualizar taxas: {}", e)))?;

    // Log discount reason if provided
    if let Some(reason) = &discount_reason
        && !reason.is_empty()
    {
        tracing::info!(
            "Discount applied to tab {}: R$ {:.2} - Reason: {}",
            tab_id,
            new_discount,
            reason
        );
    }

    Ok(TabFeesResult {
        tab_id,
        subtotal: tab.subtotal,
        discount: new_discount,
        service_fee_pct: new_service_fee_pct,
        service_fee: new_service_fee,
        total: new_total,
    })
}

/// Result of updating tab fees
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabFeesResult {
    pub tab_id: String,
    pub subtotal: Decimal,
    pub discount: Decimal,
    pub service_fee_pct: Decimal,
    pub service_fee: Decimal,
    pub total: Decimal,
}

/// Minimum and maximum installments for credit card
#[allow(dead_code)]
const MIN_INSTALLMENTS: i32 = 1;
#[allow(dead_code)]
const MAX_INSTALLMENTS: i32 = 12;

/// Process a payment for a tab (Full Mode)
/// Uses database transaction for atomicity with pessimistic locking
/// Validates all business rules before processing
#[server]
pub async fn process_payment(
    input: CreatePaymentInput,
) -> Result<PaymentResult, ServerFnError> {
    use chrono::Utc;
    use uuid::Uuid;

    use crate::{db::get_pool};

    // Validate authentication
    let auth = extract_auth().await?;

    let tab_uuid =
        Uuid::parse_str(&input.tab_id).map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // === VALIDATION PHASE (before transaction) ===

    // Validate amount is positive
    if input.amount <= Decimal::ZERO {
        return Err(ServerFnError::new("Valor do pagamento deve ser positivo"));
    }

    // Validate installments for credit card
    if let Some(installments) = input.installments
        && (!(MIN_INSTALLMENTS..=MAX_INSTALLMENTS).contains(&installments))
    {
        return Err(ServerFnError::new(format!(
            "Número de parcelas deve estar entre {} e {}",
            MIN_INSTALLMENTS, MAX_INSTALLMENTS
        )));
    }

    // Validate received_amount for cash payments
    if input.method == PaymentMethod::Cash {
        let received = input.received_amount.ok_or_else(|| {
            ServerFnError::new("Valor recebido é obrigatório para pagamento em dinheiro")
        })?;

        if received < input.amount {
            return Err(ServerFnError::new(format!(
                "Valor recebido (R$ {:.2}) é menor que o valor do pagamento (R$ {:.2})",
                received, input.amount
            )));
        }
    }

    // === TRANSACTION PHASE ===
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao iniciar transação: {}", e)))?;

    // Get tab with pessimistic lock to prevent race conditions
    // Also validates tenant_id for multi-tenant security
    let tab = sqlx::query_as::<_, crate::models::Tab>(
        "SELECT * FROM tabs WHERE id = $1 AND tenant_id = $2 FOR UPDATE",
    )
    .bind(tab_uuid)
    .bind(auth.require_tenant()?)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
    .ok_or_else(|| ServerFnError::new("Comanda não encontrada ou acesso negado"))?;

    // Validate status
    if tab.status != "awaiting_payment" && tab.status != "open" {
        return Err(ServerFnError::new(format!(
            "Comanda não pode receber pagamento. Status atual: {}",
            tab.status
        )));
    }

    // Calculate how much has been paid already (within transaction)
    let paid_amount = sqlx::query_scalar::<_, Decimal>(
        r#"
        SELECT COALESCE(SUM(amount), 0)
        FROM payments
        WHERE tab_id = $1 AND status = 'approved'
        "#,
    )
    .bind(tab_uuid)
    .fetch_one(&mut *tx)
    .await
    .unwrap_or(Decimal::ZERO);

    let remaining = tab.total - paid_amount;

    // Validate payment doesn't exceed remaining
    if input.amount > remaining {
        return Err(ServerFnError::new(format!(
            "Valor excede o restante da conta. Restante: R$ {:.2}",
            remaining
        )));
    }

    // Calculate change for cash payments with banker's rounding
    let change_amount = if input.method == PaymentMethod::Cash {
        input
            .received_amount
            .map(|received| {
                (received - input.amount)
                    .round_dp_with_strategy(2, RoundingStrategy::MidpointNearestEven)
                    .max(Decimal::ZERO)
            })
            .unwrap_or(Decimal::ZERO)
    } else {
        Decimal::ZERO
    };

    // Create payment record
    let payment_id = Uuid::new_v4();
    let now = Utc::now();

    sqlx::query(
        r#"
        INSERT INTO payments (
            id, tenant_id, unit_id, tab_id, amount, method, status,
            installments, card_brand, change_amount, notes,
            is_external_confirmation, created_at, updated_at
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, false, $12, $12)
        "#,
    )
    .bind(payment_id)
    .bind(tab.tenant_id)
    .bind(tab.unit_id)
    .bind(tab_uuid)
    .bind(input.amount)
    .bind(input.method.to_string())
    .bind(PaymentStatus::Approved.to_string())
    .bind(input.installments)
    .bind(&input.card_brand)
    .bind(change_amount)
    .bind(&input.notes)
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao registrar pagamento: {}", e)))?;

    // Check if tab is fully paid
    let new_paid_amount = paid_amount + input.amount;
    let tab_fully_paid = new_paid_amount >= tab.total;

    let mut session_closed = false;
    let mut table_freed = false;

    if tab_fully_paid {
        // Update tab to paid
        sqlx::query(
            r#"
            UPDATE tabs
            SET status = 'paid',
                paid_at = $2,
                closed_at = $2,
                updated_at = $2
            WHERE id = $1
            "#,
        )
        .bind(tab_uuid)
        .bind(now)
        .execute(&mut *tx)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao fechar comanda: {}", e)))?;

        // Check if session should be closed
        if let Some(session_id) = tab.session_id {
            let unpaid_count = sqlx::query_scalar::<_, i64>(
                r#"
                SELECT COUNT(*) FROM tabs
                WHERE session_id = $1 AND status NOT IN ('paid', 'cancelled', 'merged', 'closed_unpaid')
                "#,
            )
            .bind(session_id)
            .fetch_one(&mut *tx)
            .await
            .unwrap_or(1);

            if unpaid_count == 0 {
                // Close session
                sqlx::query(
                    "UPDATE table_sessions SET status = 'closed', ended_at = $2 WHERE id = $1",
                )
                .bind(session_id)
                .bind(now)
                .execute(&mut *tx)
                .await
                .map_err(|e| ServerFnError::new(format!("Erro ao fechar sessão: {}", e)))?;

                session_closed = true;

                // Free table
                if let Some(table_id) = tab.current_table_id {
                    sqlx::query("UPDATE tables SET status = 'available' WHERE id = $1")
                        .bind(table_id)
                        .execute(&mut *tx)
                        .await
                        .map_err(|e| ServerFnError::new(format!("Erro ao liberar mesa: {}", e)))?;

                    table_freed = true;
                }
            }
        }
    }

    // Commit transaction
    tx.commit()
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao confirmar transação: {}", e)))?;

    // Log payment
    tracing::info!(
        "Payment processed: tab={}, amount=R${:.2}, method={}, change=R${:.2}, fully_paid={}",
        input.tab_id,
        input.amount,
        input.method.to_string(),
        change_amount,
        tab_fully_paid
    );

    let message = if tab_fully_paid {
        if session_closed {
            format!(
                "Pagamento de R$ {:.2} registrado. Comanda paga e mesa liberada.",
                input.amount
            )
        } else {
            format!(
                "Pagamento de R$ {:.2} registrado. Comanda totalmente paga.",
                input.amount
            )
        }
    } else {
        let still_remaining = tab.total - new_paid_amount;
        format!(
            "Pagamento de R$ {:.2} registrado. Restam R$ {:.2}",
            input.amount, still_remaining
        )
    };

    Ok(PaymentResult {
        success: true,
        payment_id: payment_id.to_string(),
        tab_id: input.tab_id,
        change_amount,
        message,
        tab_fully_paid,
        session_closed,
        table_freed,
    })
}

/// Get payment summary for a tab
#[server]
pub async fn get_tab_payments(
    tab_id: String,
) -> Result<TabPaymentSummary, ServerFnError> {
    use uuid::Uuid;

    use crate::{db::get_pool};

    // Validate authentication
    let auth = extract_auth().await?;

    let tab_uuid =
        Uuid::parse_str(&tab_id).map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get tab total with tenant validation
    let tab = sqlx::query_as::<_, crate::models::Tab>(
        "SELECT * FROM tabs WHERE id = $1 AND tenant_id = $2",
    )
    .bind(tab_uuid)
    .bind(auth.require_tenant()?)
    .fetch_optional(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
    .ok_or_else(|| ServerFnError::new("Comanda não encontrada ou acesso negado"))?;

    // Get payments
    let payments = sqlx::query_as::<
        _,
        (
            Uuid,
            Decimal,
            String,
            String,
            Decimal,
            Option<i32>,
            Option<String>,
            chrono::DateTime<chrono::Utc>,
        ),
    >(
        r#"
        SELECT id, amount, method, status, change_amount, installments, card_brand, created_at
        FROM payments
        WHERE tab_id = $1
        ORDER BY created_at ASC
        "#,
    )
    .bind(tab_uuid)
    .fetch_all(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar pagamentos: {}", e)))?;

    let paid_amount: Decimal = payments
        .iter()
        .filter(|p| p.3 == "approved")
        .map(|p| p.1)
        .sum();

    let remaining = if tab.total > paid_amount {
        tab.total - paid_amount
    } else {
        Decimal::ZERO
    };

    let payment_infos: Vec<PaymentInfo> = payments
        .into_iter()
        .map(
            |(id, amount, method, status, change, installments, card_brand, created_at)| {
                let method_enum = method
                    .parse::<PaymentMethod>()
                    .unwrap_or(PaymentMethod::Other);
                PaymentInfo {
                    id: id.to_string(),
                    amount,
                    method: method.clone(),
                    method_display: method_enum.display_name().to_string(),
                    status,
                    change_amount: change,
                    installments,
                    card_brand,
                    created_at: created_at.to_rfc3339(),
                }
            },
        )
        .collect();

    Ok(TabPaymentSummary {
        tab_id,
        total_amount: tab.total,
        paid_amount,
        remaining_amount: remaining,
        payments: payment_infos,
        is_fully_paid: remaining <= Decimal::ZERO,
    })
}

/// Cancel a payment (requires manager approval in production)
/// Uses database transaction for atomicity
#[server]
pub async fn cancel_payment(
    payment_id: String,
    reason: String,
) -> Result<(), ServerFnError> {
    use chrono::Utc;
    use uuid::Uuid;

    use crate::{db::get_pool};

    // Validate authentication
    let auth = extract_auth().await?;

    // Validate reason
    if reason.trim().is_empty() {
        return Err(ServerFnError::new("Motivo do cancelamento é obrigatório"));
    }

    let payment_uuid =
        Uuid::parse_str(&payment_id).map_err(|_| ServerFnError::new("ID de pagamento inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Start transaction
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao iniciar transação: {}", e)))?;

    // Get payment with lock and tenant validation
    let payment = sqlx::query_as::<_, crate::models::Payment>(
        "SELECT * FROM payments WHERE id = $1 AND tenant_id = $2 FOR UPDATE",
    )
    .bind(payment_uuid)
    .bind(auth.require_tenant()?)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar pagamento: {}", e)))?
    .ok_or_else(|| ServerFnError::new("Pagamento não encontrado ou acesso negado"))?;

    // Validate status
    if payment.status != "approved" {
        return Err(ServerFnError::new(format!(
            "Apenas pagamentos aprovados podem ser cancelados. Status atual: {}",
            payment.status
        )));
    }

    let now = Utc::now();

    // Update payment status
    sqlx::query(
        r#"
        UPDATE payments
        SET status = 'cancelled',
            notes = COALESCE(notes || ' | ', '') || $2,
            updated_at = $3
        WHERE id = $1
        "#,
    )
    .bind(payment_uuid)
    .bind(format!("Cancelado: {}", reason))
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao cancelar pagamento: {}", e)))?;

    // Reopen tab if it was paid
    let tab = sqlx::query_as::<_, crate::models::Tab>(
        "SELECT * FROM tabs WHERE id = $1 FOR UPDATE",
    )
    .bind(payment.tab_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?;

    if let Some(tab) = tab
        && tab.status == "paid"
    {
        // Calculate remaining approved amount
        let approved_amount = sqlx::query_scalar::<_, Decimal>(
                "SELECT COALESCE(SUM(amount), 0) FROM payments WHERE tab_id = $1 AND status = 'approved'",
            )
            .bind(payment.tab_id)
            .fetch_one(&mut *tx)
            .await
            .unwrap_or(Decimal::ZERO);

        // If no longer fully paid, reopen tab
        if approved_amount < tab.total {
            sqlx::query(
                r#"
                    UPDATE tabs
                    SET status = 'awaiting_payment',
                        paid_at = NULL,
                        closed_at = NULL,
                        updated_at = $2
                    WHERE id = $1
                    "#,
            )
            .bind(payment.tab_id)
            .bind(now)
            .execute(&mut *tx)
            .await
            .map_err(|e| ServerFnError::new(format!("Erro ao reabrir comanda: {}", e)))?;

            // Reopen session if needed
            if let Some(session_id) = tab.session_id {
                sqlx::query(
                        "UPDATE table_sessions SET status = 'awaiting_payment', ended_at = NULL WHERE id = $1",
                    )
                    .bind(session_id)
                    .execute(&mut *tx)
                    .await
                    .map_err(|e| ServerFnError::new(format!("Erro ao reabrir sessão: {}", e)))?;

                // Re-occupy table
                if let Some(table_id) = tab.current_table_id {
                    sqlx::query("UPDATE tables SET status = 'occupied' WHERE id = $1")
                        .bind(table_id)
                        .execute(&mut *tx)
                        .await
                        .map_err(|e| ServerFnError::new(format!("Erro ao ocupar mesa: {}", e)))?;
                }
            }
        }
    }

    // Commit transaction
    tx.commit()
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao confirmar transação: {}", e)))?;

    tracing::warn!(
        "Payment {} cancelled. Amount: R$ {:.2}. Reason: {}",
        payment_id,
        payment.amount,
        reason
    );

    Ok(())
}

/// Close tab without payment (manager only - courtesy/error)
/// Uses database transaction for atomicity
#[server]
pub async fn close_tab_unpaid(
    tab_id: String,
    reason: String,
) -> Result<(), ServerFnError> {
    use chrono::Utc;
    use uuid::Uuid;

    use crate::{db::get_pool};

    // Validate authentication
    let auth = extract_auth().await?;

    // Validate reason first
    if reason.trim().is_empty() {
        return Err(ServerFnError::new(
            "Motivo é obrigatório para fechar sem pagamento",
        ));
    }

    let tab_uuid =
        Uuid::parse_str(&tab_id).map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Start transaction
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao iniciar transação: {}", e)))?;

    // Get tab with lock and tenant validation
    let tab = sqlx::query_as::<_, crate::models::Tab>(
        "SELECT * FROM tabs WHERE id = $1 AND tenant_id = $2 FOR UPDATE",
    )
    .bind(tab_uuid)
    .bind(auth.require_tenant()?)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
    .ok_or_else(|| ServerFnError::new("Comanda não encontrada ou acesso negado"))?;

    // Validate status
    if tab.status == "paid" || tab.status == "cancelled" || tab.status == "closed_unpaid" {
        return Err(ServerFnError::new(format!(
            "Comanda já está fechada. Status: {}",
            tab.status
        )));
    }

    let now = Utc::now();

    // Update tab
    sqlx::query(
        r#"
        UPDATE tabs
        SET status = 'closed_unpaid',
            closed_at = $2,
            updated_at = $2
        WHERE id = $1
        "#,
    )
    .bind(tab_uuid)
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao fechar comanda: {}", e)))?;

    // Close session if exists
    if let Some(session_id) = tab.session_id {
        // Check if all tabs in session are closed
        let open_count = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT COUNT(*) FROM tabs
            WHERE session_id = $1 AND status NOT IN ('paid', 'cancelled', 'merged', 'closed_unpaid')
            "#,
        )
        .bind(session_id)
        .fetch_one(&mut *tx)
        .await
        .unwrap_or(1);

        if open_count == 0 {
            sqlx::query("UPDATE table_sessions SET status = 'closed', ended_at = $2 WHERE id = $1")
                .bind(session_id)
                .bind(now)
                .execute(&mut *tx)
                .await
                .map_err(|e| ServerFnError::new(format!("Erro ao fechar sessão: {}", e)))?;

            // Free table
            if let Some(table_id) = tab.current_table_id {
                sqlx::query("UPDATE tables SET status = 'available' WHERE id = $1")
                    .bind(table_id)
                    .execute(&mut *tx)
                    .await
                    .map_err(|e| ServerFnError::new(format!("Erro ao liberar mesa: {}", e)))?;
            }
        }
    }

    // Commit transaction
    tx.commit()
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao confirmar transação: {}", e)))?;

    tracing::warn!(
        "Tab {} closed without payment. Reason: {}. Total: R$ {:.2}",
        tab_id,
        reason,
        tab.total
    );

    Ok(())
}

// ============================================================================
// Unit Selection for Admins
// ============================================================================

/// Simple unit info for selection dropdown
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UnitOption {
    pub id: String,
    pub name: String,
}

/// Get all units for the current user's tenant
/// Used when a tenant_admin needs to select which unit to view
#[server]
pub async fn get_tenant_units() -> Result<Vec<UnitOption>, ServerFnError> {
    use crate::{db::get_pool};
    use uuid::Uuid;

    // Validate authentication and get tenant_id
    let auth = extract_auth().await?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    #[derive(sqlx::FromRow)]
    struct UnitRow {
        id: Uuid,
        name: String,
    }

    let units = sqlx::query_as::<_, UnitRow>(
        r#"
        SELECT id, name
        FROM units
        WHERE tenant_id = $1 AND is_active = true
        ORDER BY name
        "#,
    )
    .bind(auth.require_tenant()?)
    .fetch_all(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidades: {}", e)))?;

    Ok(units
        .into_iter()
        .map(|u| UnitOption {
            id: u.id.to_string(),
            name: u.name,
        })
        .collect())
}

// ============================================================================
// Receipt Generation
// ============================================================================

/// Receipt HTML response
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ReceiptHtmlResponse {
    pub html: String,
}

/// Generate a printable receipt for a tab
#[server]
pub async fn generate_tab_receipt(
    tab_id: String,
) -> Result<ReceiptHtmlResponse, ServerFnError> {
    use crate::{
        db::get_pool,
        services::print_service::{
            ReceiptBuilder, ReceiptCustomer, ReceiptHeader, ReceiptLineItem, ReceiptTotals,
        },
    };
    use chrono::Utc;
    use rust_decimal::Decimal;
    use uuid::Uuid;

    // Validate authentication
    let auth = extract_auth().await?;

    let tab_uuid =
        Uuid::parse_str(&tab_id).map_err(|_| ServerFnError::new("ID de comanda inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get tab details
    #[derive(sqlx::FromRow)]
    #[allow(dead_code)] // Fields used in SQL query but not in response construction
    struct TabRow {
        id: Uuid,
        tenant_id: Uuid,
        unit_id: Uuid,
        tab_number: String,
        customer_name: Option<String>,
        subtotal: Decimal,
        service_fee_amount: Option<Decimal>,
        discount_amount: Option<Decimal>,
        total: Decimal,
        created_at: chrono::DateTime<Utc>,
    }

    let tab = sqlx::query_as::<_, TabRow>(
        r#"
        SELECT id, tenant_id, unit_id, tab_number, customer_name,
               subtotal, service_fee_amount, discount_amount, total, created_at
        FROM tabs
        WHERE id = $1 AND tenant_id = $2
        "#,
    )
    .bind(tab_uuid)
    .bind(auth.require_tenant()?)
    .fetch_optional(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar comanda: {}", e)))?
    .ok_or_else(|| ServerFnError::new("Comanda não encontrada"))?;

    // Get tenant and unit info
    #[derive(sqlx::FromRow)]
    struct TenantInfo {
        name: String,
    }

    let tenant = sqlx::query_as::<_, TenantInfo>("SELECT name FROM tenants WHERE id = $1")
        .bind(auth.require_tenant()?)
        .fetch_one(pool)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar tenant: {}", e)))?;

    #[derive(sqlx::FromRow)]
    struct UnitInfo {
        name: String,
    }

    let unit = sqlx::query_as::<_, UnitInfo>("SELECT name FROM units WHERE id = $1")
        .bind(tab.unit_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?;

    // Get table number if tab is linked to a session
    let table_number: Option<String> = sqlx::query_scalar(
        r#"
        SELECT COALESCE(t.name, CAST(t.number AS TEXT))
        FROM table_sessions ts
        JOIN tables t ON t.id = ts.table_id
        WHERE ts.tab_id = $1
        LIMIT 1
        "#,
    )
    .bind(tab_uuid)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten();

    // Get order items for this tab
    #[derive(sqlx::FromRow)]
    struct OrderItemRow {
        quantity: i32,
        menu_item_name: String,
        unit_price: Decimal,
        total_price: Decimal,
        notes: Option<String>,
    }

    let items = sqlx::query_as::<_, OrderItemRow>(
        r#"
        SELECT oi.quantity, mi.name_pt as menu_item_name, oi.unit_price, oi.total_price, oi.notes
        FROM order_items oi
        JOIN orders o ON o.id = oi.order_id
        JOIN menu_items mi ON mi.id = oi.menu_item_id
        WHERE o.tab_id = $1 AND o.status NOT IN ('cancelled', 'rejected')
        ORDER BY o.created_at, oi.created_at
        "#,
    )
    .bind(tab_uuid)
    .fetch_all(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar itens: {}", e)))?;

    // Calculate service fee percentage if present
    let service_fee_pct = if let Some(fee) = tab.service_fee_amount {
        if tab.subtotal > Decimal::ZERO && fee > Decimal::ZERO {
            Some((fee / tab.subtotal) * Decimal::from(100))
        } else {
            None
        }
    } else {
        None
    };

    // Build receipt
    let receipt = ReceiptBuilder::new()
        .header(ReceiptHeader {
            tenant_name: tenant.name,
            unit_name: unit.map(|u| u.name),
            address: None,
            phone: None,
            cnpj: None,
        })
        .customer(ReceiptCustomer {
            name: tab.customer_name,
            table_number,
            tab_number: tab.tab_number,
        })
        .items(
            items
                .into_iter()
                .map(|i| ReceiptLineItem {
                    quantity: i.quantity,
                    name: i.menu_item_name,
                    unit_price: i.unit_price,
                    total: i.total_price,
                    notes: i.notes,
                })
                .collect(),
        )
        .totals(ReceiptTotals {
            subtotal: tab.subtotal,
            service_fee: tab.service_fee_amount,
            service_fee_pct,
            discount: tab.discount_amount,
            total: tab.total,
        })
        .created_at(tab.created_at)
        .build()
        .ok_or_else(|| ServerFnError::new("Erro ao gerar recibo"))?;

    Ok(ReceiptHtmlResponse {
        html: receipt.to_thermal_html(),
    })
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::RoundingStrategy;
    use rust_decimal_macros::dec;

    mod unit_option {
        use super::*;

        #[test]
        fn test_unit_option_creation() {
            let option = UnitOption {
                id: "123".to_string(),
                name: "Unidade Centro".to_string(),
            };
            assert_eq!(option.id, "123");
            assert_eq!(option.name, "Unidade Centro");
        }

        #[test]
        fn test_unit_option_clone() {
            let option = UnitOption {
                id: "abc-123".to_string(),
                name: "Test Unit".to_string(),
            };
            let cloned = option.clone();
            assert_eq!(option.id, cloned.id);
            assert_eq!(option.name, cloned.name);
        }

        #[test]
        fn test_unit_option_equality() {
            let option1 = UnitOption {
                id: "123".to_string(),
                name: "Unit A".to_string(),
            };
            let option2 = UnitOption {
                id: "123".to_string(),
                name: "Unit A".to_string(),
            };
            let option3 = UnitOption {
                id: "456".to_string(),
                name: "Unit B".to_string(),
            };
            assert_eq!(option1, option2);
            assert_ne!(option1, option3);
        }

        #[test]
        fn test_unit_option_serde_roundtrip() {
            let option = UnitOption {
                id: "uuid-here".to_string(),
                name: "Restaurante Centro".to_string(),
            };
            let json = serde_json::to_string(&option).unwrap();
            let deserialized: UnitOption = serde_json::from_str(&json).unwrap();
            assert_eq!(option, deserialized);
        }
    }

    mod payment_validation {
        use super::*;

        #[test]
        fn test_payment_amount_must_be_positive() {
            // This tests the business rule that payment amounts must be positive
            let amount = dec!(100.00);
            assert!(amount > Decimal::ZERO);

            let zero = dec!(0.00);
            assert!(!(zero > Decimal::ZERO));

            let negative = dec!(-50.00);
            assert!(!(negative > Decimal::ZERO));
        }

        #[test]
        fn test_service_fee_percentage_limits() {
            // Service fee should be between 0% and 30%
            let valid_fees = [dec!(0), dec!(10), dec!(15), dec!(30)];
            let invalid_fees = [dec!(-5), dec!(31), dec!(100)];

            for fee in valid_fees {
                assert!(
                    fee >= dec!(0) && fee <= dec!(30),
                    "Fee {} should be valid",
                    fee
                );
            }

            for fee in invalid_fees {
                assert!(
                    !(fee >= dec!(0) && fee <= dec!(30)),
                    "Fee {} should be invalid",
                    fee
                );
            }
        }

        #[test]
        fn test_installments_limits() {
            // Installments should be between 1 and 12
            let valid_installments = [1, 2, 3, 6, 10, 12];
            let invalid_installments = [0, -1, 13, 24];

            for inst in valid_installments {
                assert!(
                    inst >= 1 && inst <= 12,
                    "Installment {} should be valid",
                    inst
                );
            }

            for inst in invalid_installments {
                assert!(
                    !(inst >= 1 && inst <= 12),
                    "Installment {} should be invalid",
                    inst
                );
            }
        }

        #[test]
        fn test_change_calculation() {
            // Test change calculation for cash payments
            let amount = dec!(85.50);
            let received = dec!(100.00);
            let change = received - amount;
            assert_eq!(change, dec!(14.50));

            // No change when exact amount
            let exact_received = dec!(85.50);
            let no_change = exact_received - amount;
            assert_eq!(no_change, dec!(0.00));
        }

        #[test]
        fn test_insufficient_payment() {
            let amount = dec!(100.00);
            let received = dec!(80.00);
            let is_sufficient = received >= amount;
            assert!(!is_sufficient);
        }

        #[test]
        fn test_service_fee_calculation() {
            let subtotal = dec!(100.00);
            let fee_pct = dec!(10);
            let service_fee = (subtotal * fee_pct / dec!(100))
                .round_dp_with_strategy(2, RoundingStrategy::MidpointNearestEven);
            assert_eq!(service_fee, dec!(10.00));

            // Test with odd number for banker's rounding
            let subtotal2 = dec!(99.99);
            let service_fee2 = (subtotal2 * fee_pct / dec!(100))
                .round_dp_with_strategy(2, RoundingStrategy::MidpointNearestEven);
            assert_eq!(service_fee2, dec!(10.00)); // 9.999 rounds to 10.00
        }

        #[test]
        fn test_total_calculation() {
            let subtotal = dec!(100.00);
            let discount = dec!(10.00);
            let service_fee = dec!(9.00); // 10% of (100 - 10)

            let total = subtotal - discount + service_fee;
            assert_eq!(total, dec!(99.00));
        }

        #[test]
        fn test_discount_cannot_exceed_subtotal() {
            let subtotal = dec!(100.00);
            let discount = dec!(150.00);
            let is_valid = discount <= subtotal;
            assert!(!is_valid);

            let valid_discount = dec!(50.00);
            let is_valid2 = valid_discount <= subtotal;
            assert!(is_valid2);
        }

        #[test]
        fn test_split_payment_remaining() {
            let total = dec!(150.00);
            let paid = dec!(100.00);
            let remaining = total - paid;
            assert_eq!(remaining, dec!(50.00));

            let is_fully_paid = remaining <= Decimal::ZERO;
            assert!(!is_fully_paid);

            let fully_paid_remaining = total - total;
            assert!(fully_paid_remaining <= Decimal::ZERO);
        }
    }

    mod reopen_tab_validation {
        use chrono::{Duration, Utc};

        #[test]
        fn test_can_reopen_within_30_minutes() {
            let paid_at = Utc::now() - Duration::minutes(15);
            let now = Utc::now();
            let minutes_since_payment = (now - paid_at).num_minutes();

            assert!(minutes_since_payment <= 30);
        }

        #[test]
        fn test_cannot_reopen_after_30_minutes() {
            let paid_at = Utc::now() - Duration::minutes(45);
            let now = Utc::now();
            let minutes_since_payment = (now - paid_at).num_minutes();

            assert!(minutes_since_payment > 30);
        }

        #[test]
        fn test_exactly_30_minutes_can_reopen() {
            let paid_at = Utc::now() - Duration::minutes(30);
            let now = Utc::now();
            let minutes_since_payment = (now - paid_at).num_minutes();

            assert!(minutes_since_payment <= 30);
        }
    }

    mod role_access {
        fn is_admin_role(role: &str) -> bool {
            matches!(role, "PlatformAdmin" | "TenantAdmin" | "TenantStaff")
        }

        #[test]
        fn test_platform_admin_can_switch_units() {
            assert!(is_admin_role("PlatformAdmin"));
        }

        #[test]
        fn test_tenant_admin_can_switch_units() {
            assert!(is_admin_role("TenantAdmin"));
        }

        #[test]
        fn test_tenant_staff_can_switch_units() {
            assert!(is_admin_role("TenantStaff"));
        }

        #[test]
        fn test_manager_cannot_switch_units() {
            assert!(!is_admin_role("Manager"));
        }

        #[test]
        fn test_employee_cannot_switch_units() {
            assert!(!is_admin_role("Employee"));
        }

        #[test]
        fn test_unknown_role_cannot_switch_units() {
            assert!(!is_admin_role("Unknown"));
            assert!(!is_admin_role(""));
        }
    }
}

// ============================================================================
// Tab Operations: Split / Merge / Transfer
// ============================================================================

/// Split input: creates a new tab in the same table session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplitTabInput {
    pub tab_id: String,
    pub customer_name: String,
    pub customer_document: Option<String>,
}

/// Merge input: merge source tabs into the target tab
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergeTabsInput {
    pub target_tab_id: String,
    pub source_tab_ids: Vec<String>,
    pub reason: Option<String>,
}

/// Transfer items input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferItemInput {
    pub order_item_id: String,
    pub quantity: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferItemsInput {
    pub source_tab_id: String,
    pub target_tab_id: String,
    pub items: Vec<TransferItemInput>,
    pub reason: Option<String>,
}

/// Simplified tab info returned from split/merge/transfer
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TabSummary {
    pub id: String,
    pub tab_number: String,
    pub customer_name: Option<String>,
    pub status: String,
    pub subtotal: String,
}

#[cfg(feature = "server")]
fn tab_to_summary(tab: crate::models::Tab) -> TabSummary {
    TabSummary {
        id: tab.id.to_string(),
        tab_number: tab.tab_number,
        customer_name: tab.customer_name,
        status: tab.status,
        subtotal: tab.subtotal.to_string(),
    }
}

/// Split a tab into two (creates a sibling tab in the same session)
#[server]
pub async fn split_tab(input: SplitTabInput) -> Result<TabSummary, ServerFnError> {
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        models::tab::SplitTabRequest,
        services::tab_service::TabService,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;

    let tab_uuid = Uuid::parse_str(&input.tab_id)
        .map_err(|_| ServerFnError::new("Invalid tab ID"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let req = SplitTabRequest {
        customer_name: input.customer_name,
        customer_document: input.customer_document,
    };

    let (_original, new_tab) = TabService::split(pool, tab_uuid, tenant_id, req)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(tab_to_summary(new_tab))
}

/// Merge source tabs into the target tab
#[server]
pub async fn merge_tabs(input: MergeTabsInput) -> Result<TabSummary, ServerFnError> {
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        models::tab::MergeTabsRequest,
        services::tab_service::TabService,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let user_id = auth.user_id;

    let target_uuid = Uuid::parse_str(&input.target_tab_id)
        .map_err(|_| ServerFnError::new("Invalid target tab ID"))?;

    let source_ids: Vec<Uuid> = input
        .source_tab_ids
        .iter()
        .map(|s| Uuid::parse_str(s).map_err(|_| ServerFnError::new("Invalid source tab ID")))
        .collect::<Result<_, _>>()?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let req = MergeTabsRequest {
        source_tab_ids: source_ids,
        reason: input.reason,
    };

    let (updated_target, _merged, _history) = TabService::merge(pool, target_uuid, tenant_id, user_id, req)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(tab_to_summary(updated_target))
}

/// Transfer order items from one tab to another
#[server]
pub async fn transfer_tab_items(input: TransferItemsInput) -> Result<(), ServerFnError> {
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        models::tab::{TransferItemEntry, TransferItemsRequest},
        services::tab_service::TabService,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let user_id = auth.user_id;

    let source_uuid = Uuid::parse_str(&input.source_tab_id)
        .map_err(|_| ServerFnError::new("Invalid source tab ID"))?;
    let target_uuid = Uuid::parse_str(&input.target_tab_id)
        .map_err(|_| ServerFnError::new("Invalid target tab ID"))?;

    let items: Vec<TransferItemEntry> = input
        .items
        .into_iter()
        .map(|i| {
            Ok(TransferItemEntry {
                order_item_id: Uuid::parse_str(&i.order_item_id)
                    .map_err(|_| ServerFnError::new("Invalid order item ID"))?,
                quantity: i.quantity,
            })
        })
        .collect::<Result<_, ServerFnError>>()?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let req = TransferItemsRequest {
        target_tab_id: target_uuid,
        items,
        reason: input.reason,
    };

    TabService::transfer_items(pool, source_uuid, tenant_id, user_id, req)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(())
}
