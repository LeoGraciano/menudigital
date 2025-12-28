# API de KDS (Kitchen Display System)

## Visao Geral

A API de KDS gerencia o painel de exibicao para cozinha e bar, mostrando pedidos em tempo real via WebSocket.

**Base URL:** `/api/v1`

**Autenticacao:** JWT via HttpOnly Cookie (obrigatorio)

---

## Conceitos

### Destinos

| Destino | Descricao |
|---------|-----------|
| **kitchen** | Painel da cozinha |
| **bar** | Painel do bar |

### Agrupamento

- **Principal:** Por MESA
- **Secundario:** Por comanda (para cumim saber onde entregar)

### Prioridade

- **FIFO:** First In, First Out (por tempo de espera)

---

## Endpoints REST

### Listar Pedidos para Cozinha

Lista pedidos pendentes/em preparo para cozinha.

```
GET /api/v1/units/:unit_id/kds/kitchen
```

**Permissoes:** `admin`, `manager`, `kitchen`

**Query Parameters:**
| Parametro | Tipo | Default | Descricao |
|-----------|------|---------|-----------|
| status | string | pending,confirmed,preparing | Filtrar status |
| limit | integer | 50 | Quantidade |

**Response (200 OK):**
```json
{
  "orders": [
    {
      "id": "...",
      "order_number": 42,
      "status": "confirmed",
      "table": {
        "id": "...",
        "number": "05",
        "area": "Salao"
      },
      "tab": {
        "id": "...",
        "customer_name": "Joao"
      },
      "items": [
        {
          "id": "...",
          "name": "Picanha 400g",
          "quantity": 2,
          "notes": "Mal passado",
          "status": "pending"
        },
        {
          "id": "...",
          "name": "Arroz",
          "quantity": 2,
          "notes": null,
          "status": "pending"
        }
      ],
      "created_at": "2024-12-28T20:15:00Z",
      "waiting_time_minutes": 5
    }
  ],
  "summary": {
    "total_pending": 3,
    "total_preparing": 2,
    "oldest_order_minutes": 12
  }
}
```

---

### Listar Pedidos para Bar

Lista pedidos pendentes/em preparo para bar.

```
GET /api/v1/units/:unit_id/kds/bar
```

**Permissoes:** `admin`, `manager`, `bar`

**Response (200 OK):**
```json
{
  "orders": [
    {
      "id": "...",
      "order_number": 43,
      "status": "preparing",
      "table": {
        "number": "05"
      },
      "tab": {
        "customer_name": "Maria"
      },
      "items": [
        {
          "id": "...",
          "name": "Caipirinha",
          "quantity": 2,
          "notes": "Sem gelo",
          "status": "preparing"
        }
      ],
      "created_at": "2024-12-28T20:18:00Z",
      "waiting_time_minutes": 2
    }
  ]
}
```

---

### Iniciar Preparo

Marca pedido como "em preparo".

```
PATCH /api/v1/kds/orders/:id/start
```

**Permissoes:** `admin`, `manager`, `kitchen`, `bar`

**Response (200 OK):**
```json
{
  "message": "Order preparation started",
  "order": {
    "id": "...",
    "status": "preparing",
    "prep_started_at": "2024-12-28T20:20:00Z"
  }
}
```

---

### Marcar como Pronto

Marca pedido como pronto para entrega.

```
PATCH /api/v1/kds/orders/:id/ready
```

**Permissoes:** `admin`, `manager`, `kitchen`, `bar`

**Response (200 OK):**
```json
{
  "message": "Order ready for delivery",
  "order": {
    "id": "...",
    "status": "ready",
    "ready_at": "2024-12-28T20:35:00Z",
    "prep_time_minutes": 15
  }
}
```

---

### Marcar Item como Pronto

Marca um item especifico como pronto (para pedidos com multiplos itens).

```
PATCH /api/v1/kds/orders/:order_id/items/:item_id/ready
```

**Permissoes:** `admin`, `manager`, `kitchen`, `bar`

**Response (200 OK):**
```json
{
  "message": "Item ready",
  "item": {
    "id": "...",
    "status": "ready"
  },
  "order": {
    "id": "...",
    "all_items_ready": false,
    "ready_items": 2,
    "total_items": 3
  }
}
```

---

### Chamar Cumim

Notifica que pedido esta pronto para ser levado.

```
POST /api/v1/kds/orders/:id/call-runner
```

**Permissoes:** `admin`, `manager`, `kitchen`, `bar`

**Response (200 OK):**
```json
{
  "message": "Runner notified",
  "order": {
    "id": "...",
    "table": {
      "number": "05"
    },
    "tab": {
      "customer_name": "Joao"
    }
  }
}
```

---

## WebSocket

### Conexao

```
WebSocket: /ws/kds/:unit_id/:destination
```

**Parametros:**
| Parametro | Tipo | Descricao |
|-----------|------|-----------|
| unit_id | UUID | ID da unidade |
| destination | string | kitchen ou bar |

**Autenticacao:** Token JWT no header ou query param

```javascript
// Exemplo de conexao
const ws = new WebSocket(
  'wss://api.example.com/ws/kds/unit-id/kitchen?token=JWT_TOKEN'
);
```

---

### Eventos Server -> Client

#### Novo Pedido

```json
{
  "type": "order:new",
  "data": {
    "order_id": "550e8400-...",
    "order_number": 42,
    "table_number": "05",
    "tab_customer": "Joao",
    "destination": "kitchen",
    "items": [
      {
        "id": "...",
        "name": "Picanha 400g",
        "quantity": 2,
        "notes": "Mal passado"
      }
    ],
    "created_at": "2024-12-28T20:15:00Z"
  }
}
```

#### Status Alterado

```json
{
  "type": "order:status_changed",
  "data": {
    "order_id": "...",
    "order_number": 42,
    "old_status": "confirmed",
    "new_status": "preparing",
    "changed_at": "2024-12-28T20:20:00Z"
  }
}
```

#### Pedido Cancelado

```json
{
  "type": "order:cancelled",
  "data": {
    "order_id": "...",
    "order_number": 42,
    "reason": "Cliente desistiu",
    "cancelled_at": "2024-12-28T20:22:00Z"
  }
}
```

#### Mesa Transferida

```json
{
  "type": "table:transferred",
  "data": {
    "session_id": "...",
    "old_table_number": "05",
    "new_table_number": "08",
    "affected_orders": ["...", "..."]
  }
}
```

#### Pedido Pronto (para Cumim)

```json
{
  "type": "order:ready",
  "data": {
    "order_id": "...",
    "order_number": 42,
    "table_number": "05",
    "tab_customer": "Joao",
    "items": [
      {
        "name": "Picanha 400g",
        "quantity": 2
      }
    ]
  }
}
```

---

### Eventos Client -> Server

#### Iniciar Preparo

```json
{
  "type": "order:start_prep",
  "data": {
    "order_id": "..."
  }
}
```

#### Marcar Pronto

```json
{
  "type": "order:mark_ready",
  "data": {
    "order_id": "..."
  }
}
```

#### Item Pronto

```json
{
  "type": "item:mark_ready",
  "data": {
    "order_id": "...",
    "item_id": "..."
  }
}
```

#### Chamar Cumim

```json
{
  "type": "order:call_runner",
  "data": {
    "order_id": "..."
  }
}
```

---

## Visualizacao no KDS

### Layout Sugerido - Cozinha

```
+--------------------------------------------------+
|                    KDS COZINHA                    |
+--------------------------------------------------+
|                                                   |
| +-------------+ +-------------+ +-------------+   |
| | MESA 05     | | MESA 08     | | MESA 12     |   |
| | 5 min       | | 2 min       | | 8 min !!!   |   |
| +-------------+ +-------------+ +-------------+   |
| | Joao        | | Maria       | | Pedro       |   |
| |             | |             | |             |   |
| | 2x Picanha  | | 1x Salmao   | | 3x Frango   |   |
| |   Mal pass. | |   Sem sal   | |             |   |
| | 1x Arroz    | | 2x Arroz    | | 2x Batata   |   |
| |             | |             | |             |   |
| | [INICIAR]   | | [PRONTO]    | | PREPARANDO  |   |
| +-------------+ +-------------+ +-------------+   |
|                                                   |
+--------------------------------------------------+
| Pendentes: 3  |  Em Preparo: 2  |  Prontos: 1    |
+--------------------------------------------------+
```

### Layout Sugerido - Cumim

```
+--------------------------------------------------+
|                   PEDIDOS PRONTOS                 |
+--------------------------------------------------+
|                                                   |
| +--------------------------------------------+    |
| | MESA 05 - Comanda Joao                     |    |
| | Pronto ha 2 min                            |    |
| |                                            |    |
| | - 2x Picanha 400g                          |    |
| | - 1x Arroz                                 |    |
| |                                            |    |
| | [ENTREGUE]                                 |    |
| +--------------------------------------------+    |
|                                                   |
| +--------------------------------------------+    |
| | MESA 12 - Comanda Ana                      |    |
| | Pronto ha 5 min !!!                        |    |
| |                                            |    |
| | - 1x Sobremesa                             |    |
| |                                            |    |
| | [ENTREGUE]                                 |    |
| +--------------------------------------------+    |
|                                                   |
+--------------------------------------------------+
```

---

## Alertas e Cores

### Tempo de Espera

| Tempo | Cor | Indicador |
|-------|-----|-----------|
| < 5 min | Verde | Normal |
| 5-10 min | Amarelo | Atencao |
| > 10 min | Vermelho | Urgente !!! |

### Status do Pedido

| Status | Cor |
|--------|-----|
| pending | Cinza |
| confirmed | Azul |
| preparing | Amarelo |
| ready | Verde |

---

## Modelo de Dados

### KdsOrder (Agregado para exibicao)

```typescript
interface KdsOrder {
  id: string;
  order_number: number;
  status: OrderStatus;
  table: {
    id: string;
    number: string;
    area?: string;
  };
  tab: {
    id: string;
    customer_name: string;
  };
  items: KdsOrderItem[];
  created_at: string;
  confirmed_at?: string;
  prep_started_at?: string;
  ready_at?: string;
  waiting_time_minutes: number;
  prep_time_minutes?: number;
}

interface KdsOrderItem {
  id: string;
  name: string;
  quantity: number;
  notes?: string;
  status: OrderItemStatus;
}
```

---

## Exemplos de Uso

### JavaScript - Conexao WebSocket

```javascript
const ws = new WebSocket('wss://api.example.com/ws/kds/unit-id/kitchen');

ws.onopen = () => {
  console.log('Connected to KDS');
};

ws.onmessage = (event) => {
  const message = JSON.parse(event.data);
  
  switch (message.type) {
    case 'order:new':
      addOrderToDisplay(message.data);
      playNotificationSound();
      break;
    case 'order:status_changed':
      updateOrderStatus(message.data);
      break;
    case 'order:cancelled':
      removeOrderFromDisplay(message.data.order_id);
      break;
  }
};

// Marcar pedido como pronto
function markOrderReady(orderId) {
  ws.send(JSON.stringify({
    type: 'order:mark_ready',
    data: { order_id: orderId }
  }));
}
```

### cURL - Iniciar Preparo

```bash
curl -X PATCH http://localhost:3001/api/v1/kds/orders/:id/start \
  --cookie "access_token=<JWT_TOKEN>"
```

### cURL - Marcar Pronto

```bash
curl -X PATCH http://localhost:3001/api/v1/kds/orders/:id/ready \
  --cookie "access_token=<JWT_TOKEN>"
```

---

## Veja Tambem

- [PRD - Product Requirements Document](../PRD.md)
- [Fluxos de Sessoes, Comandas e Pedidos](../flows/sessions-tabs-orders.md)
- [API de Orders](./orders.md)
- [API de Tabs](./tabs.md)
