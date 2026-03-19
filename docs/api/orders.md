# API de Orders (Pedidos)

## Visao Geral

A API de Orders gerencia os pedidos feitos nas comandas. Um pedido contem itens do cardapio e passa por diversos estados ate a entrega.

**Base URL:** `/api/v1`

**Autenticacao:** JWT via HttpOnly Cookie (obrigatorio)

---

## Conceitos

### Status do Pedido

| Status | Descricao |
|--------|-----------|
| **pending** | Criado, aguardando confirmacao |
| **confirmed** | Confirmado, na fila do KDS |
| **preparing** | Em preparo |
| **ready** | Pronto para entrega |
| **delivered** | Entregue ao cliente |
| **cancelled** | Cancelado |

### Destino do Pedido

| Destino | Descricao |
|---------|-----------|
| **kitchen** | Cozinha |
| **bar** | Bar (drinks) |
| **both** | Ambos (pedido misto) |

---

## Endpoints

### Criar Pedido

Cria um novo pedido em uma Tab.

```
POST /api/v1/tabs/:tab_id/orders
```

**Permissoes:** `admin`, `manager`, `waiter`
**Cliente pode:** Se `allow_customer_orders = true`

**Request Body:**
```json
{
  "items": [
    {
      "menu_item_id": "550e8400-...",
      "quantity": 2,
      "notes": "Mal passado"
    },
    {
      "menu_item_id": "550e8401-...",
      "quantity": 1,
      "notes": "Sem gelo"
    }
  ],
  "customer_name": "Joao",
  "notes": "Mesa perto da janela"
}
```

**Campos:**
| Campo | Tipo | Obrigatorio | Descricao |
|-------|------|-------------|-----------|
| items | array | Sim | Lista de itens |
| items[].menu_item_id | UUID | Sim | ID do item do cardapio |
| items[].quantity | integer | Sim | Quantidade |
| items[].notes | string | Nao | Observacoes do item |
| customer_name | string | Nao | Nome de quem pediu |
| notes | string | Nao | Observacoes gerais |

**Response (201 Created):**
```json
{
  "message": "Order created successfully",
  "order": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "tab_id": "...",
    "order_number": 42,
    "status": "pending",
    "destination": "both",
    "customer_name": "Joao",
    "attendant_id": "...",
    "notes": "Mesa perto da janela",
    "created_at": "2024-12-28T20:15:00Z",
    "items": [
      {
        "id": "...",
        "menu_item": {
          "id": "...",
          "name": "Picanha 400g",
          "price": 89.90
        },
        "quantity": 2,
        "unit_price": 89.90,
        "total_price": 179.80,
        "notes": "Mal passado",
        "status": "pending",
        "destination": "kitchen"
      },
      {
        "id": "...",
        "menu_item": {
          "id": "...",
          "name": "Caipirinha",
          "price": 18.00
        },
        "quantity": 1,
        "unit_price": 18.00,
        "total_price": 18.00,
        "notes": "Sem gelo",
        "status": "pending",
        "destination": "bar"
      }
    ],
    "subtotal": 197.80
  },
  "tab": {
    "id": "...",
    "new_subtotal": 322.80,
    "new_total": 355.08
  }
}
```

**Erros:**
- `400 Bad Request`: Tab nao esta aberta
- `400 Bad Request`: Item do cardapio nao encontrado
- `400 Bad Request`: Item nao disponivel

---

### Buscar Pedido por ID

Retorna detalhes de um pedido.

```
GET /api/v1/orders/:id
```

**Permissoes:** `admin`, `manager`, `waiter`, `cashier`, `kitchen`

**Response (200 OK):**
```json
{
  "order": {
    "id": "...",
    "tenant_id": "...",
    "unit_id": "...",
    "tab_id": "...",
    "order_number": 42,
    "status": "preparing",
    "destination": "both",
    "customer_name": "Joao",
    "attendant": {
      "id": "...",
      "name": "Garcom Pedro"
    },
    "notes": "Mesa perto da janela",
    "created_at": "2024-12-28T20:15:00Z",
    "confirmed_at": "2024-12-28T20:16:00Z",
    "prep_started_at": "2024-12-28T20:18:00Z",
    "ready_at": null,
    "delivered_at": null
  },
  "items": [
    {
      "id": "...",
      "menu_item": {
        "id": "...",
        "name": "Picanha 400g",
        "category": "Carnes"
      },
      "quantity": 2,
      "unit_price": 89.90,
      "total_price": 179.80,
      "notes": "Mal passado",
      "status": "preparing",
      "destination": "kitchen"
    }
  ],
  "tab": {
    "id": "...",
    "customer_name": "Joao",
    "table": {
      "number": "05"
    }
  }
}
```

---

### Listar Pedidos da Tab

Lista todos os pedidos de uma Tab.

```
GET /api/v1/tabs/:tab_id/orders
```

**Permissoes:** `admin`, `manager`, `waiter`, `cashier`

**Query Parameters:**
| Parametro | Tipo | Default | Descricao |
|-----------|------|---------|-----------|
| status | string | - | Filtrar por status |
| limit | integer | 50 | Quantidade |
| offset | integer | 0 | Paginacao |

**Response (200 OK):**
```json
{
  "orders": [
    {
      "id": "...",
      "order_number": 42,
      "status": "delivered",
      "destination": "kitchen",
      "items_count": 2,
      "subtotal": 179.80,
      "created_at": "2024-12-28T20:15:00Z",
      "delivered_at": "2024-12-28T20:45:00Z"
    }
  ],
  "pagination": {
    "total": 5,
    "limit": 50,
    "offset": 0
  }
}
```

---

### Atualizar Status do Pedido

Muda o status de um pedido.

```
PATCH /api/v1/orders/:id/status
```

**Permissoes:** Depende da transicao

**Request Body:**
```json
{
  "status": "confirmed"
}
```

**Transicoes Permitidas:**
| De | Para | Quem pode |
|----|------|-----------|
| pending | confirmed | waiter, manager, admin |
| confirmed | preparing | kitchen |
| preparing | ready | kitchen |
| ready | delivered | waiter, manager |
| pending-preparing | cancelled | manager, admin |

**Response (200 OK):**
```json
{
  "message": "Order status updated",
  "order": {
    "id": "...",
    "status": "confirmed",
    "confirmed_at": "2024-12-28T20:16:00Z"
  }
}
```

---

### Cancelar Pedido

Cancela um pedido.

```
DELETE /api/v1/orders/:id
```

**Permissoes:** `admin`, `manager`

**Request Body:**
```json
{
  "reason": "Cliente desistiu"
}
```

**Response (200 OK):**
```json
{
  "message": "Order cancelled",
  "order": {
    "id": "...",
    "status": "cancelled",
    "cancelled_at": "2024-12-28T20:20:00Z",
    "cancellation_reason": "Cliente desistiu"
  },
  "tab": {
    "id": "...",
    "new_subtotal": 143.00,
    "new_total": 157.30
  }
}
```

**Erros:**
- `400 Bad Request`: Pedido ja entregue
- `400 Bad Request`: Pedido ja cancelado

---

### Atualizar Item do Pedido

Atualiza observacoes ou quantidade de um item.

```
PATCH /api/v1/orders/:order_id/items/:item_id
```

**Permissoes:** `admin`, `manager`, `waiter`

**Request Body:**
```json
{
  "quantity": 3,
  "notes": "Bem passado, sem sal"
}
```

**Response (200 OK):**
```json
{
  "message": "Order item updated",
  "item": {
    "id": "...",
    "quantity": 3,
    "unit_price": 89.90,
    "total_price": 269.70,
    "notes": "Bem passado, sem sal"
  },
  "order": {
    "new_subtotal": 287.70
  }
}
```

**Erros:**
- `400 Bad Request`: Item ja em preparo

---

### Cancelar Item do Pedido

Remove um item especifico do pedido.

```
DELETE /api/v1/orders/:order_id/items/:item_id
```

**Permissoes:** `admin`, `manager`

**Request Body:**
```json
{
  "reason": "Item errado"
}
```

**Response (200 OK):**
```json
{
  "message": "Order item cancelled",
  "item": {
    "id": "...",
    "status": "cancelled"
  },
  "order": {
    "new_subtotal": 18.00
  }
}
```

---

## Fluxo de Estados

```
                +----------+
                |  pending |
                +----------+
                     |
          +----------+----------+
          |                     |
          v                     v
    +-----------+         +-----------+
    | confirmed |         | cancelled |
    +-----------+         +-----------+
          |
          v
    +-----------+
    | preparing |-------> cancelled
    +-----------+           (manager)
          |
          v
    +-----------+
    |   ready   |
    +-----------+
          |
          v
    +-----------+
    | delivered |
    +-----------+
```

---

## Modelo de Dados

### Order

```typescript
interface Order {
  id: string;                    // UUID
  tenant_id: string;
  unit_id: string;
  tab_id: string;
  order_number: number;          // Sequencial do dia
  status: OrderStatus;
  destination: OrderDestination;
  customer_name?: string;        // Quem pediu
  attendant_id?: string;         // Quem registrou
  notes?: string;
  created_at: string;
  confirmed_at?: string;
  prep_started_at?: string;
  ready_at?: string;
  delivered_at?: string;
  cancelled_at?: string;
  cancellation_reason?: string;
}

type OrderStatus = 'pending' | 'confirmed' | 'preparing' | 'ready' | 'delivered' | 'cancelled';
type OrderDestination = 'kitchen' | 'bar' | 'both';
```

### OrderItem

```typescript
interface OrderItem {
  id: string;
  order_id: string;
  menu_item_id: string;
  quantity: number;
  unit_price: number;            // Preco no momento do pedido
  total_price: number;           // quantity * unit_price
  notes?: string;                // "Sem cebola", "Mal passado"
  status: OrderItemStatus;
  destination: ItemDestination;
  created_at: string;
  updated_at: string;
}

type OrderItemStatus = 'pending' | 'preparing' | 'ready' | 'delivered' | 'cancelled';
type ItemDestination = 'kitchen' | 'bar';
```

---

## Atualizacoes em Tempo Real

O sistema KDS usa **polling** com Server Functions para receber atualizacoes de pedidos.
Consulte a [API de KDS](./kds.md) para detalhes sobre como os paineis recebem novos pedidos.

---

## Exemplos de Uso

### cURL - Criar Pedido

```bash
curl -X POST http://localhost:3001/api/v1/tabs/:tab_id/orders \
  -H "Content-Type: application/json" \
  --cookie "access_token=<JWT_TOKEN>" \
  -d '{
    "items": [
      {
        "menu_item_id": "...",
        "quantity": 2,
        "notes": "Mal passado"
      }
    ],
    "customer_name": "Joao"
  }'
```

### cURL - Confirmar Pedido

```bash
curl -X PATCH http://localhost:3001/api/v1/orders/:id/status \
  -H "Content-Type: application/json" \
  --cookie "access_token=<JWT_TOKEN>" \
  -d '{
    "status": "confirmed"
  }'
```

### cURL - Cancelar Pedido

```bash
curl -X DELETE http://localhost:3001/api/v1/orders/:id \
  -H "Content-Type: application/json" \
  --cookie "access_token=<JWT_TOKEN>" \
  -d '{
    "reason": "Cliente desistiu"
  }'
```

---

## Veja Tambem

- [PRD - Product Requirements Document](../PRD.md)
- [Fluxos de Sessoes, Comandas e Pedidos](../flows/sessions-tabs-orders.md)
- [API de Tabs](./tabs.md)
- [API de KDS](./kds.md)
- [API de Menu Items](./menu-items.md)
