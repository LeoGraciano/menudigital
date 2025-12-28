//! Domain Events Module
//!
//! Define os eventos de domínio do sistema.
//! Eventos são disparados quando ações importantes acontecem no sistema.
//!
//! Similar ao sistema de signals do Django, mas usando pattern de eventos.

pub mod table_events;

pub use table_events::*;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Trait base para todos os eventos de domínio
pub trait DomainEvent: Send + Sync {
    /// Nome do evento para logging/debugging
    fn event_name(&self) -> &'static str;

    /// Timestamp do evento
    fn occurred_at(&self) -> DateTime<Utc>;

    /// ID do tenant relacionado (se aplicável)
    fn tenant_id(&self) -> Option<Uuid>;
}

/// Metadata comum a todos os eventos
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventMetadata {
    pub event_id: Uuid,
    pub occurred_at: DateTime<Utc>,
    pub tenant_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub correlation_id: Option<Uuid>,
}

impl Default for EventMetadata {
    fn default() -> Self {
        Self {
            event_id: Uuid::new_v4(),
            occurred_at: Utc::now(),
            tenant_id: None,
            user_id: None,
            correlation_id: None,
        }
    }
}

impl EventMetadata {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_tenant(mut self, tenant_id: Uuid) -> Self {
        self.tenant_id = Some(tenant_id);
        self
    }

    pub fn with_user(mut self, user_id: Uuid) -> Self {
        self.user_id = Some(user_id);
        self
    }

    pub fn with_correlation(mut self, correlation_id: Uuid) -> Self {
        self.correlation_id = Some(correlation_id);
        self
    }
}
