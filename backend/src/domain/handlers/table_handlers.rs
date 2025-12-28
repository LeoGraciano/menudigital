//! Table Event Handlers
//!
//! Handlers para eventos relacionados a mesas.
//!
//! Responsabilidades:
//! - TableCreated: Gerar QR code hash único
//! - TableOccupied: Notificar dashboard (futuro: websocket)
//! - TableReleased: Atualizar estatísticas

use sqlx::PgPool;
use tracing::{info, warn};

use crate::domain::events::{DomainEvent, TableEvent};
use crate::error::AppResult;

/// Processa evento de mesa
pub async fn handle_table_event(pool: &PgPool, event: TableEvent) -> AppResult<()> {
    match event {
        TableEvent::Created {
            table_id,
            tenant_id,
            unit_id,
            number,
            ..
        } => {
            handle_table_created(pool, table_id, tenant_id, unit_id, &number).await?;
        }

        TableEvent::Occupied {
            table_id,
            tenant_id,
            session_id,
            ..
        } => {
            handle_table_occupied(pool, table_id, tenant_id, session_id).await?;
        }

        TableEvent::Released {
            table_id,
            tenant_id,
            session_id,
            duration_minutes,
            ..
        } => {
            handle_table_released(pool, table_id, tenant_id, session_id, duration_minutes).await?;
        }

        TableEvent::StatusChanged {
            table_id,
            tenant_id,
            old_status,
            new_status,
            ..
        } => {
            handle_table_status_changed(pool, table_id, tenant_id, &old_status, &new_status)
                .await?;
        }

        TableEvent::QrCodeRegenerated {
            table_id,
            tenant_id,
            old_hash,
            new_hash,
            ..
        } => {
            handle_qr_regenerated(pool, table_id, tenant_id, &old_hash, &new_hash).await?;
        }

        TableEvent::Deactivated {
            table_id,
            tenant_id,
            reason,
            ..
        } => {
            handle_table_deactivated(pool, table_id, tenant_id, reason.as_deref()).await?;
        }

        TableEvent::Reactivated {
            table_id,
            tenant_id,
            ..
        } => {
            handle_table_reactivated(pool, table_id, tenant_id).await?;
        }

        _ => {
            warn!("Unhandled table event: {:?}", event.event_name());
        }
    }

    Ok(())
}

/// Handler: Mesa criada
/// - Gera QR code hash se não existir
async fn handle_table_created(
    _pool: &PgPool,
    table_id: uuid::Uuid,
    tenant_id: uuid::Uuid,
    unit_id: uuid::Uuid,
    number: &str,
) -> AppResult<()> {
    info!(
        event = "table.created",
        table_id = %table_id,
        tenant_id = %tenant_id,
        unit_id = %unit_id,
        number = %number,
        "Table created"
    );

    // QR hash é gerado no momento da criação no repository
    // Aqui podemos adicionar lógica adicional como:
    // - Notificar via WebSocket
    // - Enviar email de confirmação
    // - Atualizar cache

    Ok(())
}

/// Handler: Mesa ocupada
/// - Notifica dashboard em tempo real
async fn handle_table_occupied(
    _pool: &PgPool,
    table_id: uuid::Uuid,
    tenant_id: uuid::Uuid,
    session_id: uuid::Uuid,
) -> AppResult<()> {
    info!(
        event = "table.occupied",
        table_id = %table_id,
        tenant_id = %tenant_id,
        session_id = %session_id,
        "Table occupied"
    );

    // TODO: Fase 2 - Notificar via WebSocket
    // broadcast_to_unit(unit_id, TableOccupied { table_id, session_id }).await;

    Ok(())
}

/// Handler: Mesa liberada
/// - Atualiza estatísticas de uso
async fn handle_table_released(
    _pool: &PgPool,
    table_id: uuid::Uuid,
    tenant_id: uuid::Uuid,
    session_id: uuid::Uuid,
    duration_minutes: i64,
) -> AppResult<()> {
    info!(
        event = "table.released",
        table_id = %table_id,
        tenant_id = %tenant_id,
        session_id = %session_id,
        duration_minutes = %duration_minutes,
        "Table released"
    );

    // TODO: Atualizar estatísticas de uso da mesa
    // - Tempo médio de ocupação
    // - Número de clientes por dia
    // - Revenue por mesa

    Ok(())
}

/// Handler: Status da mesa alterado
async fn handle_table_status_changed(
    _pool: &PgPool,
    table_id: uuid::Uuid,
    tenant_id: uuid::Uuid,
    old_status: &str,
    new_status: &str,
) -> AppResult<()> {
    info!(
        event = "table.status_changed",
        table_id = %table_id,
        tenant_id = %tenant_id,
        old_status = %old_status,
        new_status = %new_status,
        "Table status changed"
    );

    // TODO: Notificar via WebSocket para atualizar dashboard

    Ok(())
}

/// Handler: QR code regenerado
/// - Invalida sessões ativas (segurança)
async fn handle_qr_regenerated(
    pool: &PgPool,
    table_id: uuid::Uuid,
    tenant_id: uuid::Uuid,
    old_hash: &str,
    new_hash: &str,
) -> AppResult<()> {
    info!(
        event = "table.qr_regenerated",
        table_id = %table_id,
        tenant_id = %tenant_id,
        old_hash = %old_hash,
        new_hash = %new_hash,
        "QR code regenerated"
    );

    // Invalidar sessões ativas com o hash antigo
    sqlx::query(
        r#"
        UPDATE table_sessions
        SET status = 'closed', ended_at = NOW(), updated_at = NOW()
        WHERE table_id = $1 AND tenant_id = $2 AND status IN ('active', 'awaiting_payment')
        "#,
    )
    .bind(table_id)
    .bind(tenant_id)
    .execute(pool)
    .await?;

    warn!(
        table_id = %table_id,
        "Active sessions invalidated due to QR regeneration"
    );

    Ok(())
}

/// Handler: Mesa desativada
/// - Fecha sessões ativas
async fn handle_table_deactivated(
    pool: &PgPool,
    table_id: uuid::Uuid,
    tenant_id: uuid::Uuid,
    reason: Option<&str>,
) -> AppResult<()> {
    info!(
        event = "table.deactivated",
        table_id = %table_id,
        tenant_id = %tenant_id,
        reason = ?reason,
        "Table deactivated"
    );

    // Fechar sessões ativas
    sqlx::query(
        r#"
        UPDATE table_sessions
        SET status = 'closed', ended_at = NOW(), updated_at = NOW()
        WHERE table_id = $1 AND tenant_id = $2 AND status IN ('active', 'awaiting_payment')
        "#,
    )
    .bind(table_id)
    .bind(tenant_id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Handler: Mesa reativada
async fn handle_table_reactivated(
    _pool: &PgPool,
    table_id: uuid::Uuid,
    tenant_id: uuid::Uuid,
) -> AppResult<()> {
    info!(
        event = "table.reactivated",
        table_id = %table_id,
        tenant_id = %tenant_id,
        "Table reactivated"
    );

    Ok(())
}
