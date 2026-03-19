# Sistema de Eventos de Domínio

**Data:** 2026-01-13  
**Status:** ✅ Implementado

---

## Visão Geral

O sistema de eventos de domínio fornece uma arquitetura centralizada para notificações e integrações quando ações importantes acontecem no sistema.

## Arquitetura

```
┌─────────────────────────────────────────────────────────┐
│              EventDispatcher (Centralizado)              │
│                                                          │
│  ┌──────────────────────────────────────────────────┐  │
│  │  Logging (todos os eventos)                      │  │
│  └──────────────────────────────────────────────────┘  │
│                                                          │
│  ┌──────────────────────────────────────────────────┐  │
│  │  Integrações Futuras:                            │  │
│  │  - Webhooks externos                             │  │
│  │  - Sistema de auditoria                          │  │
│  │  - Notificações push                             │  │
│  └──────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────┘
```

## Eventos Implementados

### TableCreated
Disparado quando uma nova mesa é criada.

```rust
DomainEvent::TableCreated {
    table_id: Uuid,
    unit_id: Uuid,
    tenant_id: Uuid,
    table_number: String,
}
```

**Onde é disparado:**
- `src/server/services/table_service.rs::create_table()`

### TableStatusChanged
Disparado quando o status de uma mesa muda (ex: available → occupied).

```rust
DomainEvent::TableStatusChanged {
    table_id: Uuid,
    unit_id: Uuid,
    tenant_id: Uuid,
    old_status: String,
    new_status: String,
}
```

**Onde é disparado:**
- `src/server/services/table_service.rs::update_table_status()`

### QrCodeRegenerated
Disparado quando o QR code de uma mesa é regenerado (invalida sessões ativas).

```rust
DomainEvent::QrCodeRegenerated {
    table_id: Uuid,
    unit_id: Uuid,
    tenant_id: Uuid,
    old_hash: String,
    new_hash: String,
}
```

**Onde é disparado:**
- `src/server/services/table_service.rs::regenerate_qr_code()`

## Uso

### Disparar um Evento

```rust
use crate::server::events::{DomainEvent, EventDispatcher};

// Em um service ou function
EventDispatcher::dispatch(DomainEvent::TableCreated {
    table_id: table.id,
    unit_id: table.unit_id,
    tenant_id: table.tenant_id,
    table_number: table.number.clone(),
})
.await;
```

### Adicionar um Novo Evento

1. Adicione o evento ao enum `DomainEvent` em `src/server/events.rs`:

```rust
pub enum DomainEvent {
    // ... eventos existentes ...
    
    /// Novo evento
    NewEvent {
        field1: Type1,
        field2: Type2,
    },
}
```

2. Adicione o logging no `EventDispatcher::dispatch()`:

```rust
DomainEvent::NewEvent { field1, field2, .. } => {
    tracing::info!(
        "Domain event: NewEvent - field1={}, field2={}",
        field1,
        field2
    );
}
```

3. Dispare o evento onde necessário.

## Integração com KDS

**Nota importante:** Eventos relacionados a pedidos (OrderCreated, OrderStatusChanged) são disparados diretamente via `broadcast_kds_event` em `orders.rs` e `kds.rs` para manter a latência baixa no KDS.

O sistema de eventos de domínio é usado para eventos de mesa e outras operações que não requerem latência ultra-baixa.

## Logging

Todos os eventos são logados usando `tracing::info!` com informações estruturadas:

```
Domain event: TableCreated - table_id=..., unit_id=..., number=1
Domain event: TableStatusChanged - table_id=..., unit_id=..., available -> occupied
Domain event: QrCodeRegenerated - table_id=..., unit_id=..., old_hash=..., new_hash=...
```

## Testes

Testes unitários estão em `src/server/events.rs`:

- `test_domain_event_serialization()` - Testa serialização JSON
- `test_table_status_changed_event()` - Testa evento de mudança de status
- `test_qr_code_regenerated_event()` - Testa evento de regeneração de QR
- `test_event_dispatcher_dispatch()` - Testa que dispatch não panica

## Extensões Futuras

### Webhooks
Adicionar dispatcher de webhooks para integrações externas:

```rust
// No EventDispatcher::dispatch()
if let Some(webhook_url) = get_webhook_url_for_event(&event) {
    webhook_dispatcher::send(webhook_url, &event).await;
}
```

### Auditoria
Armazenar eventos em tabela de auditoria:

```rust
// No EventDispatcher::dispatch()
audit_log::record(&event).await;
```

### Notificações Push
Enviar notificações push para clientes:

```rust
// No EventDispatcher::dispatch()
if should_notify(&event) {
    push_notification::send(&event).await;
}
```

---

**Última atualização:** 2026-01-13
