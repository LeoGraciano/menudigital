//! Domain Events System
//!
//! Sistema de eventos de domínio para notificações e integrações.
//! Eventos são disparados quando ações importantes acontecem no sistema.
//!
//! Uso:
//! ```rust
//! use crate::server::events::{DomainEvent, EventDispatcher};
//!
//! EventDispatcher::dispatch(DomainEvent::TableCreated { table_id, unit_id }).await;
//! ```

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Domain events that can be dispatched
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum DomainEvent {
    /// Table was created
    TableCreated {
        table_id: Uuid,
        unit_id: Uuid,
        tenant_id: Uuid,
        table_number: String,
    },

    /// Table status changed
    TableStatusChanged {
        table_id: Uuid,
        unit_id: Uuid,
        tenant_id: Uuid,
        old_status: String,
        new_status: String,
    },

    /// QR code was regenerated for a table
    QrCodeRegenerated {
        table_id: Uuid,
        unit_id: Uuid,
        tenant_id: Uuid,
        old_hash: String,
        new_hash: String,
    },
}

/// Event dispatcher
///
/// Centraliza o disparo de eventos de domínio.
/// Atualmente integra com:
/// - Logging (todos os eventos são logados)
///
/// Nota: Eventos relacionados a pedidos (OrderCreated, OrderStatusChanged) são
/// disparados diretamente via `broadcast_kds_event` em `orders.rs` e `kds.rs`
/// para manter a latência baixa no KDS.
///
/// Futuramente pode integrar com:
/// - Webhooks externos
/// - Sistema de auditoria
/// - Notificações push
/// - Integração com eventos de pedidos (se necessário)
#[cfg(feature = "server")]
pub struct EventDispatcher;

#[cfg(feature = "server")]
impl EventDispatcher {
    /// Dispatch a domain event
    ///
    /// This method handles all side effects of domain events:
    /// - Logging
    /// - KDS integration (if applicable)
    /// - Future integrations (webhooks, audit, etc.)
    pub async fn dispatch(event: DomainEvent) {
        // Log all events
        match &event {
            DomainEvent::TableCreated {
                table_id,
                unit_id,
                table_number,
                ..
            } => {
                tracing::info!(
                    "Domain event: TableCreated - table_id={}, unit_id={}, number={}",
                    table_id,
                    unit_id,
                    table_number
                );
            }
            DomainEvent::TableStatusChanged {
                table_id,
                unit_id,
                old_status,
                new_status,
                ..
            } => {
                tracing::info!(
                    "Domain event: TableStatusChanged - table_id={}, unit_id={}, {} -> {}",
                    table_id,
                    unit_id,
                    old_status,
                    new_status
                );
            }
            DomainEvent::QrCodeRegenerated {
                table_id,
                unit_id,
                old_hash,
                new_hash,
                ..
            } => {
                tracing::info!(
                    "Domain event: QrCodeRegenerated - table_id={}, unit_id={}, old_hash={}..{}, new_hash={}..{}",
                    table_id,
                    unit_id,
                    &old_hash[..8.min(old_hash.len())],
                    &old_hash[old_hash.len().saturating_sub(8)..],
                    &new_hash[..8.min(new_hash.len())],
                    &new_hash[new_hash.len().saturating_sub(8)..]
                );
            }
        }

        // Future integrations can be added here:
        // - Webhook dispatcher
        // - Audit log
        // - Push notifications
        // - etc.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_domain_event_serialization() {
        let event = DomainEvent::TableCreated {
            table_id: Uuid::new_v4(),
            unit_id: Uuid::new_v4(),
            tenant_id: Uuid::new_v4(),
            table_number: "1".to_string(),
        };

        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("TableCreated"));
        assert!(json.contains("table_id"));
    }

    #[tokio::test]
    async fn test_table_status_changed_event() {
        let event = DomainEvent::TableStatusChanged {
            table_id: Uuid::new_v4(),
            unit_id: Uuid::new_v4(),
            tenant_id: Uuid::new_v4(),
            old_status: "available".to_string(),
            new_status: "occupied".to_string(),
        };

        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("TableStatusChanged"));
        assert!(json.contains("available"));
        assert!(json.contains("occupied"));
    }

    #[tokio::test]
    async fn test_qr_code_regenerated_event() {
        let event = DomainEvent::QrCodeRegenerated {
            table_id: Uuid::new_v4(),
            unit_id: Uuid::new_v4(),
            tenant_id: Uuid::new_v4(),
            old_hash: "old_hash_123".to_string(),
            new_hash: "new_hash_456".to_string(),
        };

        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("QrCodeRegenerated"));
        assert!(json.contains("old_hash_123"));
        assert!(json.contains("new_hash_456"));
    }

    #[tokio::test]
    async fn test_event_dispatcher_dispatch() {
        // Test that dispatch doesn't panic
        let event = DomainEvent::TableCreated {
            table_id: Uuid::new_v4(),
            unit_id: Uuid::new_v4(),
            tenant_id: Uuid::new_v4(),
            table_number: "1".to_string(),
        };

        // Should not panic
        EventDispatcher::dispatch(event).await;
    }
}
