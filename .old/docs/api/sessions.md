# API de Table Sessions

## Visao Geral

A API de Table Sessions gerencia as sessoes de ocupacao de mesas em restaurantes. Uma sessao representa o periodo em que uma mesa esta ocupada por clientes.

**Base URL:** `/api/v1`

**Autenticacao:** JWT via HttpOnly Cookie (obrigatorio)

---

## Conceitos

### Table Session vs Tab

| Conceito | Descricao |
|----------|-----------|
| **Table Session** | Sessao de ocupacao da mesa (1 por mesa ativa) |
| **Tab** | Comanda individual (N por sessao) |

Uma sessao pode ter multiplas Tabs quando clientes querem contas separadas.

### Status da Sessao

| Status | Descricao |
|--------|-----------|
| **active** | Sessao ativa, aceitando pedidos |
| **awaiting_payment** | Aguardando pagamento de todas as Tabs |
| **closed** | Sessao encerrada, mesa liberada |

---

## Endpoints

### Abrir Sessao na Mesa

Cria uma nova sessao para uma mesa.

```
POST /api/v1/units/:unit_id/tables/:table_id/sessions
```

**Permissoes:** `admin`, `manager`, `waiter`

**Path Parameters:**
| Parametro | Tipo | Descricao |
|-----------|------|-----------|
| unit_id | UUID | ID da unidade |
| table_id | UUID | ID da mesa |

**Request Body:**
```json
{
  "guests_count": 4,
  "notes": "Aniversario"
}
```

**Campos:**
| Campo | Tipo | Obrigatorio | Descricao |
|-------|------|-------------|-----------|
| guests_count | integer | Nao | Numero de convidados |
| notes | string | Nao | Observacoes |

**Response (201 Created):**
```json
{
  "message": "Session created successfully",
  "session": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "table_id": "...",
    "original_table_id": "...",
    "session_token": "abc123xyz...",
    "status": "active",
    "guests_count": 4,
    "notes": "Aniversario",
    "started_at": "2024-12-28T20:00:00Z",
    "ended_at": null,
    "tabs": []
  },
  "table": {
    "id": "...",
    "number": "05",
    "status": "occupied"
  }
}
```

**Erros:**
- `400 Bad Request`: Mesa ja tem sessao ativa
- `404 Not Found`: Mesa nao encontrada

---

### Buscar Sessao Ativa da Mesa

Retorna a sessao ativa de uma mesa.

```
GET /api/v1/units/:unit_id/tables/:table_id/sessions/active
```

**Permissoes:** `admin`, `manager`, `waiter`, `cashier`

**Response (200 OK):**
```json
{
  "session": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "table_id": "...",
    "original_table_id": "...",
    "status": "active",
    "guests_count": 4,
    "started_at": "2024-12-28T20:00:00Z",
    "tabs": [
      {
        "id": "...",
        "customer_name": "Joao",
        "total": 45.00,
        "status": "open"
      },
      {
        "id": "...",
        "customer_name": "Maria",
        "total": 32.00,
        "status": "open"
      }
    ]
  }
}
```

**Response (404 Not Found):**
```json
{
  "error": "No active session for this table"
}
```

---

### Buscar Sessao por ID

Retorna detalhes de uma sessao especifica.

```
GET /api/v1/sessions/:id
```

**Permissoes:** `admin`, `manager`, `waiter`, `cashier`

**Response (200 OK):**
```json
{
  "session": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "tenant_id": "...",
    "unit_id": "...",
    "table_id": "...",
    "original_table_id": "...",
    "session_token": "abc123xyz...",
    "status": "active",
    "guests_count": 4,
    "notes": "Aniversario",
    "started_at": "2024-12-28T20:00:00Z",
    "ended_at": null
  },
  "table": {
    "id": "...",
    "number": "05",
    "area": "Salao Principal"
  },
  "tabs": [
    {
      "id": "...",
      "tab_number": "05-A",
      "customer_name": "Joao",
      "subtotal": 45.00,
      "service_fee": 4.50,
      "total": 49.50,
      "status": "open",
      "orders_count": 3
    }
  ],
  "summary": {
    "total_tabs": 2,
    "open_tabs": 2,
    "paid_tabs": 0,
    "subtotal": 77.00,
    "total_with_fees": 84.70
  }
}
```

---

### Atualizar Status da Sessao

Muda o status da sessao.

```
PATCH /api/v1/sessions/:id/status
```

**Permissoes:** `admin`, `manager`, `cashier`

**Request Body:**
```json
{
  "status": "awaiting_payment"
}
```

**Status Permitidos:**
| De | Para | Descricao |
|----|------|-----------|
| active | awaiting_payment | Clientes pediram a conta |
| awaiting_payment | active | Voltou a pedir |
| awaiting_payment | closed | Todas Tabs pagas |

**Response (200 OK):**
```json
{
  "message": "Session status updated",
  "session": {
    "id": "...",
    "status": "awaiting_payment"
  }
}
```

**Erros:**
- `400 Bad Request`: Transicao de status invalida
- `400 Bad Request`: Nao pode fechar com Tabs abertas

---

### Transferir Sessao para Outra Mesa

Move a sessao para outra mesa.

```
POST /api/v1/sessions/:id/transfer-table
```

**Permissoes:** `admin`, `manager`, `waiter`

**Request Body:**
```json
{
  "new_table_id": "550e8400-e29b-41d4-a716-446655440001",
  "reason": "Cliente pediu - sol na mesa"
}
```

**Campos:**
| Campo | Tipo | Obrigatorio | Descricao |
|-------|------|-------------|-----------|
| new_table_id | UUID | Sim | ID da nova mesa |
| reason | string | Nao | Motivo da transferencia |

**Response (200 OK):**
```json
{
  "message": "Session transferred successfully",
  "session": {
    "id": "...",
    "table_id": "550e8400-e29b-41d4-a716-446655440001",
    "original_table_id": "550e8400-e29b-41d4-a716-446655440000"
  },
  "old_table": {
    "id": "...",
    "number": "05",
    "status": "available"
  },
  "new_table": {
    "id": "...",
    "number": "08",
    "status": "occupied"
  },
  "transfer_record": {
    "id": "...",
    "from_table_id": "...",
    "to_table_id": "...",
    "transferred_at": "2024-12-28T21:30:00Z",
    "transferred_by": "...",
    "reason": "Cliente pediu - sol na mesa"
  }
}
```

**Erros:**
- `400 Bad Request`: Nova mesa nao esta disponivel
- `400 Bad Request`: Mesma mesa de origem

---

### Listar Sessoes da Unidade

Lista todas as sessoes de uma unidade.

```
GET /api/v1/units/:unit_id/sessions
```

**Permissoes:** `admin`, `manager`

**Query Parameters:**
| Parametro | Tipo | Default | Descricao |
|-----------|------|---------|-----------|
| status | string | - | Filtrar por status |
| date | string | today | Data (YYYY-MM-DD) |
| limit | integer | 50 | Quantidade por pagina |
| offset | integer | 0 | Paginacao |

**Response (200 OK):**
```json
{
  "sessions": [
    {
      "id": "...",
      "table": {
        "id": "...",
        "number": "05"
      },
      "status": "active",
      "guests_count": 4,
      "started_at": "2024-12-28T20:00:00Z",
      "tabs_count": 2,
      "total": 84.70
    }
  ],
  "pagination": {
    "total": 15,
    "limit": 50,
    "offset": 0
  }
}
```

---

### Historico de Transferencias

Lista historico de transferencias de mesa de uma sessao.

```
GET /api/v1/sessions/:id/transfers
```

**Permissoes:** `admin`, `manager`

**Response (200 OK):**
```json
{
  "session_id": "...",
  "transfers": [
    {
      "id": "...",
      "from_table": {
        "id": "...",
        "number": "05"
      },
      "to_table": {
        "id": "...",
        "number": "08"
      },
      "transferred_at": "2024-12-28T21:30:00Z",
      "transferred_by": {
        "id": "...",
        "name": "Garcom Joao"
      },
      "reason": "Cliente pediu - sol na mesa"
    }
  ]
}
```

---

## Fechamento Automatico

Quando todas as Tabs de uma sessao sao pagas:

1. Sistema verifica se existem Tabs nao-pagas
2. Se todas pagas (ou merged/cancelled):
   - Sessao status -> `closed`
   - Sessao ended_at -> agora
   - Mesa status -> `available`

```
Evento: Tab paga
         |
         v
+------------------+
| Verifica outras  |
| Tabs da sessao   |
+------------------+
         |
    +----+----+
    |         |
  Existem   Todas
  abertas   fechadas
    |         |
    v         v
+-------+  +------------------+
| Nada  |  | Fecha sessao     |
| fazer |  | automaticamente  |
+-------+  +------------------+
                    |
                    v
           +------------------+
           | Libera mesa      |
           +------------------+
```

---

## Modelo de Dados

### TableSession

```typescript
interface TableSession {
  id: string;                    // UUID
  tenant_id: string;             // UUID
  unit_id: string;               // UUID
  table_id: string;              // UUID - mesa atual
  original_table_id: string;     // UUID - mesa inicial
  session_token: string;         // Token unico
  status: SessionStatus;         // active, awaiting_payment, closed
  guests_count?: number;
  notes?: string;
  started_at: string;            // ISO 8601
  ended_at?: string;             // ISO 8601
  created_at: string;
  updated_at: string;
}

type SessionStatus = 'active' | 'awaiting_payment' | 'closed';
```

### SessionTableTransfer

```typescript
interface SessionTableTransfer {
  id: string;
  session_id: string;
  from_table_id: string;
  to_table_id: string;
  transferred_at: string;
  transferred_by: string;        // User ID
  reason?: string;
}
```

---

## Exemplos de Uso

### cURL - Abrir Sessao

```bash
curl -X POST http://localhost:3001/api/v1/units/:unit_id/tables/:table_id/sessions \
  -H "Content-Type: application/json" \
  --cookie "access_token=<JWT_TOKEN>" \
  -d '{
    "guests_count": 4,
    "notes": "Aniversario"
  }'
```

### cURL - Transferir Mesa

```bash
curl -X POST http://localhost:3001/api/v1/sessions/:id/transfer-table \
  -H "Content-Type: application/json" \
  --cookie "access_token=<JWT_TOKEN>" \
  -d '{
    "new_table_id": "550e8400-...",
    "reason": "Cliente pediu"
  }'
```

---

## Veja Tambem

- [PRD - Product Requirements Document](../PRD.md)
- [Fluxos de Sessoes, Comandas e Pedidos](../flows/sessions-tabs-orders.md)
- [API de Tabs](./tabs.md)
- [API de Tables](./tables.md)
