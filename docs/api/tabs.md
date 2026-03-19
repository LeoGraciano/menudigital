# API de Tabs (Comandas)

## Visao Geral

A API de Tabs gerencia as comandas de consumo. Uma Tab pode ser vinculada a uma sessao de mesa (restaurante) ou ser standalone (bar/pub).

**Base URL:** `/api/v1`

**Autenticacao:** JWT via HttpOnly Cookie (obrigatorio)

---

## Conceitos

### Tipos de Tab

| Tipo | Descricao | Uso |
|------|-----------|-----|
| **session** | Vinculada a uma TableSession | Restaurante |
| **standalone** | Vinculada a um cliente (CPF) | Bar/Pub |

### Status da Tab

| Status | Descricao |
|--------|-----------|
| **open** | Aberta, aceitando pedidos |
| **awaiting_payment** | Fechada, aguardando pagamento |
| **paid** | Paga |
| **cancelled** | Cancelada |
| **merged** | Absorvida por outra Tab |
| **closed_unpaid** | Fechada sem pagamento (gerente) |

---

## Endpoints

### Criar Tab na Sessao (Restaurante)

Cria uma nova Tab vinculada a uma sessao de mesa.

```
POST /api/v1/sessions/:session_id/tabs
```

**Permissoes:** `admin`, `manager`, `waiter`

**Request Body:**
```json
{
  "customer_name": "Joao Silva",
  "customer_phone": "11999999999"
}
```

**Campos:**
| Campo | Tipo | Obrigatorio | Descricao |
|-------|------|-------------|-----------|
| customer_name | string | Sim | Nome do cliente |
| customer_phone | string | Nao | Telefone |
| customer_document | string | Nao | CPF |

**Response (201 Created):**
```json
{
  "message": "Tab created successfully",
  "tab": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "session_id": "...",
    "tab_number": "05-A",
    "type": "session",
    "customer_name": "Joao Silva",
    "status": "open",
    "subtotal": 0.00,
    "total": 0.00,
    "opened_at": "2024-12-28T20:00:00Z"
  }
}
```

---

### Criar Tab Standalone (Bar/Pub)

Cria uma Tab avulsa para bar/pub.

```
POST /api/v1/units/:unit_id/tabs
```

**Permissoes:** `admin`, `manager`, `waiter`, `cashier`, `reception`

**Request Body:**
```json
{
  "customer_name": "Joao Silva",
  "customer_document": "123.456.789-00",
  "customer_phone": "11999999999",
  "current_table_id": "...",
  "current_area_id": "...",
  "minimum_consumption": 50.00
}
```

**Campos:**
| Campo | Tipo | Obrigatorio | Descricao |
|-------|------|-------------|-----------|
| customer_name | string | Sim | Nome do cliente |
| customer_document | string | Sim* | CPF (*obrigatorio para bar) |
| customer_phone | string | Nao | Telefone |
| current_table_id | UUID | Nao | Mesa atual |
| current_area_id | UUID | Nao | Area atual (Balcao) |
| minimum_consumption | decimal | Nao | Consumo minimo |

**Response (201 Created):**
```json
{
  "message": "Tab created successfully",
  "tab": {
    "id": "...",
    "session_id": null,
    "tab_number": "0042",
    "type": "standalone",
    "customer_name": "Joao Silva",
    "customer_document": "123.456.789-00",
    "current_table_id": "...",
    "status": "open",
    "minimum_consumption": 50.00,
    "subtotal": 0.00,
    "total": 0.00,
    "opened_at": "2024-12-28T22:00:00Z"
  }
}
```

---

### Buscar Tab por ID

Retorna detalhes de uma Tab.

```
GET /api/v1/tabs/:id
```

**Permissoes:** `admin`, `manager`, `waiter`, `cashier`

**Response (200 OK):**
```json
{
  "tab": {
    "id": "...",
    "tenant_id": "...",
    "unit_id": "...",
    "session_id": "...",
    "current_table_id": "...",
    "tab_number": "05-A",
    "type": "session",
    "customer_name": "Joao Silva",
    "customer_document": "123.456.789-00",
    "customer_phone": "11999999999",
    "status": "open",
    "minimum_consumption": 0.00,
    "subtotal": 125.00,
    "discount": 0.00,
    "service_fee": 12.50,
    "service_fee_pct": 10.00,
    "include_service_fee": true,
    "reservation_fee": 0.00,
    "include_reservation_fee": false,
    "total": 137.50,
    "opened_at": "2024-12-28T20:00:00Z",
    "closed_at": null
  },
  "orders": [
    {
      "id": "...",
      "order_number": 42,
      "status": "delivered",
      "items_count": 3,
      "total": 75.00,
      "created_at": "2024-12-28T20:15:00Z"
    }
  ],
  "session": {
    "id": "...",
    "table": {
      "number": "05"
    }
  }
}
```

---

### Listar Tabs Abertas

Lista todas as Tabs abertas de uma unidade.

```
GET /api/v1/units/:unit_id/tabs/open
```

**Permissoes:** `admin`, `manager`, `waiter`, `cashier`

**Query Parameters:**
| Parametro | Tipo | Default | Descricao |
|-----------|------|---------|-----------|
| type | string | - | session ou standalone |
| table_id | UUID | - | Filtrar por mesa |
| limit | integer | 50 | Quantidade |
| offset | integer | 0 | Paginacao |

**Response (200 OK):**
```json
{
  "tabs": [
    {
      "id": "...",
      "tab_number": "05-A",
      "type": "session",
      "customer_name": "Joao",
      "table": {
        "id": "...",
        "number": "05"
      },
      "total": 137.50,
      "status": "open",
      "opened_at": "2024-12-28T20:00:00Z"
    }
  ],
  "pagination": {
    "total": 25,
    "limit": 50,
    "offset": 0
  }
}
```

---

### Atualizar Status da Tab

Muda o status da Tab.

```
PATCH /api/v1/tabs/:id/status
```

**Permissoes:** `admin`, `manager`, `cashier`

**Request Body:**
```json
{
  "status": "awaiting_payment"
}
```

**Transicoes Permitidas:**
| De | Para | Quem pode |
|----|------|-----------|
| open | awaiting_payment | Todos |
| awaiting_payment | open | Todos |
| awaiting_payment | paid | Todos |
| open | cancelled | Manager+ |

**Response (200 OK):**
```json
{
  "message": "Tab status updated",
  "tab": {
    "id": "...",
    "status": "awaiting_payment"
  }
}
```

---

### Atualizar Localizacao da Tab

Atualiza onde o cliente esta (bar/pub).

```
PATCH /api/v1/tabs/:id/location
```

**Permissoes:** `admin`, `manager`, `waiter`

**Request Body:**
```json
{
  "table_id": "...",
  "area_id": null
}
```

**Response (200 OK):**
```json
{
  "message": "Tab location updated",
  "tab": {
    "id": "...",
    "current_table_id": "...",
    "current_area_id": null
  },
  "location_history": {
    "id": "...",
    "table_id": "...",
    "moved_at": "2024-12-28T23:00:00Z"
  }
}
```

---

### Fechar Tab (Paga)

Fecha a Tab como paga.

```
PATCH /api/v1/tabs/:id/close
```

**Permissoes:** `admin`, `manager`, `cashier`

**Request Body:**
```json
{
  "payment_method": "credit_card"
}
```

**Response (200 OK):**
```json
{
  "message": "Tab closed successfully",
  "tab": {
    "id": "...",
    "status": "paid",
    "total": 137.50,
    "closed_at": "2024-12-28T23:30:00Z"
  }
}
```

---

### Fechar Tab sem Pagamento (Gerente)

Fecha a Tab sem pagamento (cortesia/prejuizo).

```
POST /api/v1/tabs/:id/close-unpaid
```

**Permissoes:** `admin`, `manager`

**Request Body:**
```json
{
  "reason": "Cortesia para cliente VIP",
  "manager_password": "senha123"
}
```

**Campos:**
| Campo | Tipo | Obrigatorio | Descricao |
|-------|------|-------------|-----------|
| reason | string | Sim | Motivo obrigatorio |
| manager_password | string | Sim | Confirmacao de senha |

**Response (200 OK):**
```json
{
  "message": "Tab closed without payment",
  "tab": {
    "id": "...",
    "status": "closed_unpaid",
    "closed_unpaid_by": "...",
    "closed_unpaid_reason": "Cortesia para cliente VIP",
    "total": 137.50,
    "closed_at": "2024-12-28T23:30:00Z"
  }
}
```

**Erros:**
- `403 Forbidden`: Senha incorreta
- `403 Forbidden`: Usuario nao e gerente+

---

### Atualizar Taxas da Tab

Atualiza taxas e descontos.

```
PATCH /api/v1/tabs/:id/fees
```

**Permissoes:** `admin`, `manager`, `cashier`

**Request Body:**
```json
{
  "include_service_fee": true,
  "service_fee_pct": 10.00,
  "include_reservation_fee": false,
  "reservation_fee": 0.00,
  "discount": 20.00
}
```

**Response (200 OK):**
```json
{
  "message": "Tab fees updated",
  "tab": {
    "id": "...",
    "subtotal": 125.00,
    "service_fee": 12.50,
    "discount": 20.00,
    "total": 117.50
  }
}
```

---

## Operacoes de Split/Merge/Transfer

### Split de Tab (Criar Nova)

Cria nova Tab na mesma sessao.

```
POST /api/v1/tabs/:tab_id/split
```

**Permissoes:** `admin`, `manager`, `waiter`, `cashier`

**Request Body:**
```json
{
  "customer_name": "Maria",
  "customer_document": "987.654.321-00"
}
```

**Response (201 Created):**
```json
{
  "message": "Tab split successfully",
  "original_tab": {
    "id": "...",
    "customer_name": "Joao"
  },
  "new_tab": {
    "id": "...",
    "tab_number": "05-B",
    "customer_name": "Maria",
    "status": "open",
    "total": 0.00
  }
}
```

---

### Merge de Tabs

Absorve outras Tabs nesta.

```
POST /api/v1/tabs/:target_tab_id/merge
```

**Permissoes:** `admin`, `manager`, `waiter`, `cashier`

**Request Body:**
```json
{
  "source_tab_ids": [
    "550e8400-...",
    "550e8401-..."
  ],
  "reason": "Joao vai pagar tudo"
}
```

**Response (200 OK):**
```json
{
  "message": "Tabs merged successfully",
  "target_tab": {
    "id": "...",
    "customer_name": "Joao",
    "subtotal": 200.00,
    "total": 220.00
  },
  "merged_tabs": [
    {
      "id": "...",
      "customer_name": "Maria",
      "status": "merged",
      "merged_into_tab_id": "..."
    }
  ],
  "merge_history": [
    {
      "source_tab_id": "...",
      "merged_at": "2024-12-28T23:00:00Z"
    }
  ]
}
```

---

### Transferir Itens entre Tabs

Move itens de uma Tab para outra.

```
POST /api/v1/tabs/:tab_id/transfer-items
```

**Permissoes:** `admin`, `manager`, `waiter`, `cashier`
**Cliente pode:** Se `allow_customer_transfer = true`

**Request Body:**
```json
{
  "target_tab_id": "550e8400-...",
  "items": [
    {
      "order_item_id": "...",
      "quantity": 1
    }
  ],
  "reason": "Pedido errado"
}
```

**Response (200 OK):**
```json
{
  "message": "Items transferred successfully",
  "source_tab": {
    "id": "...",
    "new_total": 80.00
  },
  "target_tab": {
    "id": "...",
    "new_total": 57.50
  },
  "transfers": [
    {
      "id": "...",
      "order_item_id": "...",
      "quantity": 1,
      "transferred_at": "2024-12-28T22:30:00Z"
    }
  ]
}
```

---

### Dividir Item entre Tabs

Divide um item entre multiplas Tabs.

```
POST /api/v1/tabs/:tab_id/split-item
```

**Permissoes:** `admin`, `manager`, `waiter`, `cashier`

**Request Body:**
```json
{
  "order_item_id": "...",
  "splits": [
    {
      "tab_id": "...",
      "quantity": 1
    },
    {
      "tab_id": "...",
      "quantity": 1
    },
    {
      "tab_id": "...",
      "quantity": 1
    }
  ]
}
```

**Exemplo:** Pizza de 3 pedacos, R$60, dividida em 3 Tabs = R$20 cada.

**Response (200 OK):**
```json
{
  "message": "Item split successfully",
  "original_item": {
    "id": "...",
    "name": "Pizza Grande",
    "original_quantity": 3,
    "original_total": 60.00
  },
  "splits": [
    {
      "tab_id": "...",
      "customer_name": "Joao",
      "quantity": 1,
      "amount": 20.00
    },
    {
      "tab_id": "...",
      "customer_name": "Maria",
      "quantity": 1,
      "amount": 20.00
    },
    {
      "tab_id": "...",
      "customer_name": "Pedro",
      "quantity": 1,
      "amount": 20.00
    }
  ]
}
```

---

## Modelo de Dados

### Tab

```typescript
interface Tab {
  id: string;                    // UUID
  tenant_id: string;
  unit_id: string;
  session_id?: string;           // null para standalone
  current_table_id?: string;     // Localizacao atual
  current_area_id?: string;
  tab_number: string;
  qr_code_hash?: string;
  type: TabType;                 // session ou standalone
  customer_name: string;
  customer_phone?: string;
  customer_document?: string;    // CPF
  customer_photo_url?: string;
  status: TabStatus;
  merged_into_tab_id?: string;
  closed_unpaid_by?: string;
  closed_unpaid_reason?: string;
  minimum_consumption: number;
  subtotal: number;
  discount: number;
  service_fee: number;
  service_fee_pct: number;
  reservation_fee: number;
  include_service_fee: boolean;
  include_reservation_fee: boolean;
  total: number;
  opened_at: string;
  closed_at?: string;
  notes?: string;
  created_at: string;
  updated_at: string;
}

type TabType = 'session' | 'standalone';
type TabStatus = 'open' | 'awaiting_payment' | 'paid' | 'cancelled' | 'merged' | 'closed_unpaid';
```

### TabLocationHistory

```typescript
interface TabLocationHistory {
  id: string;
  tab_id: string;
  table_id?: string;
  area_id?: string;
  moved_at: string;
  moved_by: string;
}
```

### TabItemTransfer

```typescript
interface TabItemTransfer {
  id: string;
  order_item_id: string;
  from_tab_id: string;
  to_tab_id: string;
  quantity: number;
  transferred_at: string;
  transferred_by: string;
  reason?: string;
}
```

### TabMergeHistory

```typescript
interface TabMergeHistory {
  id: string;
  source_tab_id: string;
  target_tab_id: string;
  merged_at: string;
  merged_by: string;
  reason?: string;
}
```

---

## Exemplos de Uso

### cURL - Criar Tab na Sessao

```bash
curl -X POST http://localhost:3001/api/v1/sessions/:session_id/tabs \
  -H "Content-Type: application/json" \
  --cookie "access_token=<JWT_TOKEN>" \
  -d '{
    "customer_name": "Joao Silva"
  }'
```

### cURL - Merge de Tabs

```bash
curl -X POST http://localhost:3001/api/v1/tabs/:id/merge \
  -H "Content-Type: application/json" \
  --cookie "access_token=<JWT_TOKEN>" \
  -d '{
    "source_tab_ids": ["...", "..."],
    "reason": "Joao paga tudo"
  }'
```

### cURL - Fechar sem Pagamento

```bash
curl -X POST http://localhost:3001/api/v1/tabs/:id/close-unpaid \
  -H "Content-Type: application/json" \
  --cookie "access_token=<JWT_TOKEN>" \
  -d '{
    "reason": "Cortesia VIP",
    "manager_password": "senha123"
  }'
```

---

## Veja Tambem

- [PRD - Product Requirements Document](../PRD.md)
- [Fluxos de Sessoes, Comandas e Pedidos](../flows/sessions-tabs-orders.md)
- [API de Sessions](./sessions.md)
- [API de Orders](./orders.md)
- [API de QR Codes](./qr-codes.md)
