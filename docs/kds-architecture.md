# Arquitetura do Sistema KDS (Kitchen Display System)

Este documento descreve a arquitetura, fluxo de dados e decisões de design do sistema KDS para o Menu Digital.

---

## Visão Geral

O KDS é um sistema de exibição em tempo real para gerenciamento de pedidos na cozinha e expedição. Ele consiste em:

1. **Painel Cozinha** - Lista de pedidos ativos para preparo
2. **Painel Expedição (Cumim/Garçom)** - Pedidos prontos para entrega
3. **WebSocket** - Atualizações em tempo real
4. **Configuração de Tempo** - Limites configuráveis por unidade/tenant

---

## Arquitetura de Alto Nível

```
┌─────────────────────────────────────────────────────────────────────┐
│                         FRONTEND (Next.js)                           │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────────┐   │
│  │Painel Cozinha│  │Painel Cumim  │  │   Configurações KDS      │   │
│  └──────────────┘  └──────────────┘  └──────────────────────────┘   │
│         │                 │                      │                   │
│         └────────────────┼──────────────────────┘                   │
│                          │                                           │
│                    WebSocket + REST                                  │
└─────────────────────────────────────────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────────────┐
│                         BACKEND (Rust/Axum)                          │
│                                                                      │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │                      WebSocket Hub                           │    │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐          │    │
│  │  │ Unit 1 Room │  │ Unit 2 Room │  │ Unit N Room │          │    │
│  │  │  (clients)  │  │  (clients)  │  │  (clients)  │          │    │
│  │  └─────────────┘  └─────────────┘  └─────────────┘          │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                          │                                           │
│  ┌───────────────────────┼──────────────────────────────────────┐   │
│  │                   KDS Service                                 │   │
│  │  - get_orders_for_station()   - update_order_status()        │   │
│  │  - get_expedition_orders()     - broadcast_event()           │   │
│  │  - get_kds_config()           - calculate_time_status()      │   │
│  └───────────────────────────────────────────────────────────────┘   │
│                          │                                           │
│  ┌───────────────────────┼──────────────────────────────────────┐   │
│  │               KDS View Repository                             │   │
│  │  - find_orders_for_station()  - get_time_config()            │   │
│  │  - find_expedition_orders()   - find_order_items()           │   │
│  └───────────────────────────────────────────────────────────────┘   │
│                          │                                           │
└─────────────────────────────────────────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────────────┐
│                         PostgreSQL                                   │
│  ┌──────────┐ ┌──────────┐ ┌─────────────┐ ┌─────────────────────┐  │
│  │  orders  │ │order_items│ │kds_stations │ │ units / tenants     │  │
│  └──────────┘ └──────────┘ └─────────────┘ │ (kds_warning/critical│  │
│                                             └─────────────────────┘  │
└─────────────────────────────────────────────────────────────────────┘
```

---

## Fluxo de Dados

### 1. Carga Inicial (REST)

Quando o painel KDS é aberto, o frontend faz requisições REST para carregar o estado inicial:

```
GET /api/v1/kds/stations/:station_id/orders
GET /api/v1/kds/config
```

### 2. Atualizações em Tempo Real (WebSocket)

Após a carga inicial, o frontend conecta via WebSocket para receber atualizações:

```
ws://api/ws/kds/:unit_id?token=JWT
```

### 3. Fluxo de Novo Pedido

```
1. Cliente confirma pedido → POST /orders/:id/confirm
2. OrderService confirma pedido e muda status para "confirmed"
3. OrderService notifica KdsHub: "order:new"
4. KdsHub broadcast para todos os clientes da unit_id
5. Frontend recebe evento e adiciona pedido à lista
```

### 4. Fluxo de Mudança de Status

```
1. Cozinheiro arrasta pedido para "Pronto"
2. Frontend envia: { type: "order_mark_ready", payload: { order_id } }
3. WebSocket handler valida e chama KdsService.update_order_status()
4. KdsService atualiza no banco e notifica KdsHub
5. KdsHub broadcast "order:status_changed" para todos
6. Todos os painéis atualizam em tempo real
```

---

## WebSocket - Arquitetura

### Conexão

```
ws://api/ws/kds/:unit_id?token=JWT
```

- **Autenticação**: JWT no query param (validado na conexão)
- **Salas**: Cada `unit_id` é uma sala separada
- **Heartbeat**: Ping/pong a cada 30 segundos

### Eventos Server → Client

| Evento | Payload | Descrição |
|--------|---------|-----------|
| `order:new` | `KdsOrderResponse` | Novo pedido confirmado |
| `order:status_changed` | `{ order_id, old_status, new_status }` | Status alterado |
| `order:cancelled` | `{ order_id, reason }` | Pedido cancelado |
| `item:status_changed` | `{ order_id, item_id, new_status }` | Item individual alterado |
| `config:updated` | `KdsConfigResponse` | Configuração KDS alterada |

### Eventos Client → Server

| Evento | Payload | Descrição |
|--------|---------|-----------|
| `order:start_prep` | `{ order_id }` | Iniciar preparo (confirmed → preparing) |
| `order:mark_ready` | `{ order_id }` | Marcar pronto (preparing → ready) |
| `order:back_to_prep` | `{ order_id, reason? }` | Reverter para preparo (ready → preparing) |
| `order:delivered` | `{ order_id }` | Marcar entregue (ready → delivered) |
| `item:mark_ready` | `{ item_id }` | Item individual pronto |

### Exemplo de Payload

```json
{
  "type": "order:new",
  "payload": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "order_number": 42,
    "status": "confirmed",
    "customer_reference": "Mesa 05 - João",
    "elapsed_minutes": 0,
    "time_status": "ok",
    "items": [
      {
        "menu_item_id": "...",
        "menu_item_name": "Picanha 400g",
        "total_quantity": 3,
        "color_index": 2,
        "destination": "kitchen",
        "items": [
          { "id": "...", "quantity": 2, "notes": "Mal passado", "status": "pending" },
          { "id": "...", "quantity": 1, "notes": null, "status": "pending" }
        ]
      }
    ],
    "notes": "Cliente vegetariano na mesa"
  }
}
```

---

## Configuração de Tempo (Cascata)

### Prioridade

```
1. Unit (prioridade máxima) - se definido
2. Tenant (fallback) - padrão
```

### Colunas no Banco

```sql
-- units
kds_warning_minutes INT DEFAULT NULL  -- NULL = herda do tenant
kds_critical_minutes INT DEFAULT NULL

-- tenants  
kds_warning_minutes INT DEFAULT 15   -- Padrão: 15 minutos
kds_critical_minutes INT DEFAULT 25  -- Padrão: 25 minutos
```

### Query de Configuração

```sql
SELECT 
    u.kds_warning_minutes as unit_warning,
    u.kds_critical_minutes as unit_critical,
    t.kds_warning_minutes as tenant_warning,
    t.kds_critical_minutes as tenant_critical
FROM units u
JOIN tenants t ON u.tenant_id = t.id
WHERE u.id = $1;

-- Resultado usa COALESCE lógico:
-- warning = unit_warning ?? tenant_warning
-- critical = unit_critical ?? tenant_critical
```

### Indicadores de Tempo

| Status | Cor | Condição |
|--------|-----|----------|
| `ok` | Verde | elapsed < warning_minutes |
| `warning` | Amarelo | warning_minutes <= elapsed < critical_minutes |
| `critical` | Vermelho | elapsed >= critical_minutes |

---

## Cores de Itens para Preparo em Lote

### Problema

A cozinha precisa identificar rapidamente itens iguais em diferentes pedidos para preparar em lote (ex: 5 picanhas de 3 pedidos diferentes).

### Solução

Cada `menu_item_id` recebe um `color_index` consistente baseado em hash:

```rust
pub fn calculate_color_index(menu_item_id: Uuid, palette_size: u32) -> u32 {
    let bytes = menu_item_id.as_bytes();
    let hash: u32 = bytes.iter().fold(0u32, |acc, &b| acc.wrapping_add(b as u32));
    hash % palette_size
}
```

### Uso no Frontend

```typescript
const COLOR_PALETTE = [
  '#FF6B6B', // 0 - Vermelho
  '#4ECDC4', // 1 - Teal
  '#45B7D1', // 2 - Azul
  '#96CEB4', // 3 - Verde
  '#FFEAA7', // 4 - Amarelo
  '#DDA0DD', // 5 - Lilás
  '#98D8C8', // 6 - Menta
  '#F7DC6F', // 7 - Dourado
];

function getItemColor(colorIndex: number): string {
  return COLOR_PALETTE[colorIndex % COLOR_PALETTE.length];
}
```

---

## Referência do Cliente

### Formato

```
{table_name} ({table_number}) - {customer_name}
ou
Mesa {table_number} - {customer_name}
ou
Mesa {table_number}
ou
Sem mesa - {customer_name}
```

### Implementação

```rust
pub fn format_customer_reference(
    table_number: Option<i32>,
    table_name: Option<&str>,
    customer_name: Option<&str>,
) -> String {
    let table_part = match (table_number, table_name) {
        (Some(num), Some(name)) if !name.is_empty() => format!("{} ({})", name, num),
        (Some(num), _) => format!("Mesa {}", num),
        (None, Some(name)) if !name.is_empty() => name.to_string(),
        _ => "Sem mesa".to_string(),
    };

    match customer_name {
        Some(name) if !name.is_empty() => format!("{} - {}", table_part, name),
        _ => table_part,
    }
}
```

---

## Reversão de Status (Ready → Preparing)

### Justificativa

Cozinheiros podem acidentalmente marcar um pedido como pronto. A reversão permite corrigir sem cancelar e recriar o pedido.

### Regras

1. Qualquer staff pode reverter `ready` → `preparing`
2. A ação é registrada com motivo opcional
3. Timestamp de `ready_at` é limpo ao reverter
4. Broadcast para todos os painéis via WebSocket

### Transições Permitidas

```
pending → confirmed → preparing → ready → delivered
                           ↑         │
                           └─────────┘ (reversão)
```

---

## Estrutura de Response Principal

### GET /kds/stations/:id/orders

```json
{
  "orders": [
    {
      "id": "uuid",
      "order_number": 42,
      "status": "preparing",
      "customer_reference": "Mesa 05 - João",
      "elapsed_minutes": 12,
      "time_status": "warning",
      "notes": "Cliente vegetariano na mesa",
      "items": [
        {
          "menu_item_id": "uuid",
          "menu_item_name": "Picanha 400g",
          "total_quantity": 3,
          "color_index": 2,
          "destination": "kitchen",
          "items": [
            { "id": "uuid", "quantity": 2, "notes": "Mal passado", "status": "preparing" },
            { "id": "uuid", "quantity": 1, "notes": null, "status": "pending" }
          ]
        }
      ],
      "created_at": "2024-01-15T10:30:00Z",
      "confirmed_at": "2024-01-15T10:31:00Z"
    }
  ],
  "summary": {
    "total_confirmed": 5,
    "total_preparing": 3,
    "oldest_minutes": 18
  }
}
```

### GET /kds/expedition/orders

```json
{
  "groups": [
    {
      "table_number": 5,
      "table_name": "VIP",
      "customer_reference": "VIP (5) - João",
      "orders": [
        {
          "id": "uuid",
          "order_number": 42,
          "ready_since_minutes": 3,
          "items_summary": "2x Picanha, 1x Cerveja",
          "ready_at": "2024-01-15T10:45:00Z"
        }
      ],
      "oldest_ready_minutes": 5,
      "total_items": 3
    }
  ],
  "total_ready_orders": 12
}
```

---

## Endpoints REST

| Método | Endpoint | Descrição |
|--------|----------|-----------|
| GET | `/kds/stations/:id/orders` | Lista pedidos para estação KDS |
| GET | `/kds/stations/:id/summary` | Resumo com contagem por status |
| GET | `/kds/expedition/orders` | Pedidos prontos (cumim) |
| GET | `/kds/config` | Configuração de tempo (cascata) |
| PATCH | `/kds/orders/:id/status` | Atualiza status (com reversão) |
| PATCH | `/kds/order-items/:id/status` | Atualiza status de item |

---

## Segurança

### Autenticação

- **REST**: JWT no header `Authorization: Bearer <token>`
- **WebSocket**: JWT no query param `?token=<jwt>`

### Autorização

- Usuários só veem dados da sua `tenant_id`
- Usuários só conectam em salas da sua `unit_id`
- Roles permitidos: `admin`, `manager`, `staff`

### Multi-Tenant

Todas as queries incluem filtro por `tenant_id`:

```sql
SELECT * FROM orders 
WHERE unit_id = $1 
  AND tenant_id = $2  -- SEMPRE incluir
  AND status IN ('confirmed', 'preparing');
```

---

## Considerações de Performance

### Queries Otimizadas

1. **Índices**: 
   - `idx_orders_unit_status` em `(unit_id, status)`
   - `idx_order_items_order_id` em `order_id`

2. **Paginação**: Limite padrão de 50 pedidos por requisição

3. **Agregação no Backend**: Agrupamento de itens é feito no Rust, não no SQL

### WebSocket

1. **Salas por Unit**: Broadcast apenas para clientes interessados
2. **Heartbeat**: Detecta conexões mortas
3. **Reconexão**: Frontend deve implementar reconexão automática

---

## Guia de Integração Frontend

### 1. Conexão WebSocket

```typescript
const ws = new WebSocket(`${WS_URL}/ws/kds/${unitId}?token=${jwt}`);

ws.onopen = () => console.log('Conectado ao KDS');
ws.onclose = () => setTimeout(reconnect, 3000);
ws.onerror = (err) => console.error('Erro WebSocket', err);

ws.onmessage = (event) => {
  const message = JSON.parse(event.data);
  
  switch (message.type) {
    case 'order:new':
      addOrder(message.payload);
      break;
    case 'order:status_changed':
      updateOrderStatus(message.payload);
      break;
    // ...
  }
};
```

### 2. Enviar Ações

```typescript
function markOrderReady(orderId: string) {
  ws.send(JSON.stringify({
    type: 'order:mark_ready',
    payload: { order_id: orderId }
  }));
}
```

### 3. Carga Inicial

```typescript
async function loadInitialData(stationId: string) {
  const [orders, config] = await Promise.all([
    fetch(`/api/v1/kds/stations/${stationId}/orders`),
    fetch(`/api/v1/kds/config`)
  ]);
  
  setOrders(await orders.json());
  setConfig(await config.json());
}
```

---

## Arquivos do Sistema

### Backend

| Arquivo | Descrição |
|---------|-----------|
| `src/models/kds_view.rs` | DTOs de response e eventos WebSocket |
| `src/repositories/kds_view_repository.rs` | Queries otimizadas para display |
| `src/services/kds_service.rs` | Lógica de negócio KDS |
| `src/controllers/kds_controller.rs` | Handlers HTTP |
| `src/routes/kds.rs` | Definição de rotas |
| `src/websocket/mod.rs` | Módulo WebSocket |
| `src/websocket/kds_hub.rs` | Gerenciador de conexões |
| `src/websocket/events.rs` | Tipos de eventos |
| `migrations/20251230000001_add_kds_time_config.sql` | Campos de tempo |

### Documentação

| Arquivo | Descrição |
|---------|-----------|
| `docs/kds-architecture.md` | Este documento |
| `docs/api/kds.md` | Documentação da API REST e WebSocket |

---

## Próximos Passos (Fora do Escopo Atual)

1. **Som/Alertas no Navegador** - Notificações sonoras para novos pedidos
2. **Impressão Automática** - Integração com impressoras térmicas
3. **App Mobile** - Versão mobile do painel KDS
4. **Métricas e Analytics** - Dashboard com tempo médio de preparo, etc.
