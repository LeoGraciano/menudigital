//! Table Events
//!
//! Eventos relacionados a mesas (tables).
//!
//! Exemplos de uso:
//! - Quando mesa é criada -> gerar QR code
//! - Quando mesa é ocupada -> notificar dashboard
//! - Quando mesa é liberada -> atualizar estatísticas

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{DomainEvent, EventMetadata};

/// Eventos de domínio relacionados a mesas
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TableEvent {
    /// Mesa criada - trigger: gerar QR code hash
    Created {
        metadata: EventMetadata,
        table_id: Uuid,
        tenant_id: Uuid,
        unit_id: Uuid,
        number: String,
    },

    /// Mesa atualizada
    Updated {
        metadata: EventMetadata,
        table_id: Uuid,
        tenant_id: Uuid,
        changes: Vec<String>,
    },

    /// Status da mesa alterado
    StatusChanged {
        metadata: EventMetadata,
        table_id: Uuid,
        tenant_id: Uuid,
        old_status: String,
        new_status: String,
    },

    /// Mesa ocupada (cliente sentou)
    Occupied {
        metadata: EventMetadata,
        table_id: Uuid,
        tenant_id: Uuid,
        session_id: Uuid,
    },

    /// Mesa liberada (cliente saiu)
    Released {
        metadata: EventMetadata,
        table_id: Uuid,
        tenant_id: Uuid,
        session_id: Uuid,
        duration_minutes: i64,
    },

    /// QR code regenerado
    QrCodeRegenerated {
        metadata: EventMetadata,
        table_id: Uuid,
        tenant_id: Uuid,
        old_hash: String,
        new_hash: String,
    },

    /// Mesa desativada
    Deactivated {
        metadata: EventMetadata,
        table_id: Uuid,
        tenant_id: Uuid,
        reason: Option<String>,
    },

    /// Mesa reativada
    Reactivated {
        metadata: EventMetadata,
        table_id: Uuid,
        tenant_id: Uuid,
    },
}

impl DomainEvent for TableEvent {
    fn event_name(&self) -> &'static str {
        match self {
            TableEvent::Created { .. } => "table.created",
            TableEvent::Updated { .. } => "table.updated",
            TableEvent::StatusChanged { .. } => "table.status_changed",
            TableEvent::Occupied { .. } => "table.occupied",
            TableEvent::Released { .. } => "table.released",
            TableEvent::QrCodeRegenerated { .. } => "table.qr_code_regenerated",
            TableEvent::Deactivated { .. } => "table.deactivated",
            TableEvent::Reactivated { .. } => "table.reactivated",
        }
    }

    fn occurred_at(&self) -> DateTime<Utc> {
        match self {
            TableEvent::Created { metadata, .. }
            | TableEvent::Updated { metadata, .. }
            | TableEvent::StatusChanged { metadata, .. }
            | TableEvent::Occupied { metadata, .. }
            | TableEvent::Released { metadata, .. }
            | TableEvent::QrCodeRegenerated { metadata, .. }
            | TableEvent::Deactivated { metadata, .. }
            | TableEvent::Reactivated { metadata, .. } => metadata.occurred_at,
        }
    }

    fn tenant_id(&self) -> Option<Uuid> {
        match self {
            TableEvent::Created { tenant_id, .. }
            | TableEvent::Updated { tenant_id, .. }
            | TableEvent::StatusChanged { tenant_id, .. }
            | TableEvent::Occupied { tenant_id, .. }
            | TableEvent::Released { tenant_id, .. }
            | TableEvent::QrCodeRegenerated { tenant_id, .. }
            | TableEvent::Deactivated { tenant_id, .. }
            | TableEvent::Reactivated { tenant_id, .. } => Some(*tenant_id),
        }
    }
}

impl TableEvent {
    /// Cria evento de mesa criada
    pub fn created(table_id: Uuid, tenant_id: Uuid, unit_id: Uuid, number: String) -> Self {
        TableEvent::Created {
            metadata: EventMetadata::new().with_tenant(tenant_id),
            table_id,
            tenant_id,
            unit_id,
            number,
        }
    }

    /// Cria evento de mesa ocupada
    pub fn occupied(table_id: Uuid, tenant_id: Uuid, session_id: Uuid) -> Self {
        TableEvent::Occupied {
            metadata: EventMetadata::new().with_tenant(tenant_id),
            table_id,
            tenant_id,
            session_id,
        }
    }

    /// Cria evento de mesa liberada
    pub fn released(
        table_id: Uuid,
        tenant_id: Uuid,
        session_id: Uuid,
        duration_minutes: i64,
    ) -> Self {
        TableEvent::Released {
            metadata: EventMetadata::new().with_tenant(tenant_id),
            table_id,
            tenant_id,
            session_id,
            duration_minutes,
        }
    }

    /// Cria evento de status alterado
    pub fn status_changed(
        table_id: Uuid,
        tenant_id: Uuid,
        old_status: String,
        new_status: String,
    ) -> Self {
        TableEvent::StatusChanged {
            metadata: EventMetadata::new().with_tenant(tenant_id),
            table_id,
            tenant_id,
            old_status,
            new_status,
        }
    }
}
