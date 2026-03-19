# API de QR Codes

## Visao Geral

A API de QR Codes gerencia os identificadores fisicos (pulseiras, cartoes, QR de mesa) que vinculam clientes a comandas.

**Base URL:** `/api/v1`

**Autenticacao:** JWT via HttpOnly Cookie (obrigatorio)

---

## Conceitos

### Tipos de QR Code

| Tipo | Descricao | Uso |
|------|-----------|-----|
| **fixed** | Pulseira/cartao reutilizavel | Bar/Pub |
| **session** | QR fixo da mesa | Restaurante |
| **dynamic** | Gerado na hora | Pedido online |

### Status do QR Code

| Status | Descricao |
|--------|-----------|
| **inactive** | Cadastrado mas nao ativado |
| **ready** | Ativado, pronto para vincular a cliente |
| **in_use** | Vinculado a uma Tab ativa |
| **lost** | Perdido/extraviado |
| **damaged** | Danificado |
| **retired** | Aposentado/descartado |

---

## Endpoints

### Criar QR Code Individual

Cadastra um QR code individual.

```
POST /api/v1/units/:unit_id/qr-codes
```

**Permissoes:** `admin`, `manager`

**Path Parameters:**
| Parametro | Tipo | Descricao |
|-----------|------|-----------|
| unit_id | UUID | ID da unidade |

**Request Body:**
```json
{
  "code": "1037",
  "type": "fixed",
  "category": "pulseira",
  "batch": "Lote-2024-01"
}
```

**Campos:**
| Campo | Tipo | Obrigatorio | Descricao |
|-------|------|-------------|-----------|
| code | string | Sim | Codigo unico (numero da pulseira) |
| type | string | Sim | fixed, session, dynamic |
| category | string | Nao | pulseira, cartao, mesa, etc |
| batch | string | Nao | Identificador do lote |

**Response (201 Created):**
```json
{
  "message": "QR Code created successfully",
  "qr_code": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "code": "1037",
    "qr_hash": "a1b2c3d4e5f6...",
    "type": "fixed",
    "category": "pulseira",
    "batch": "Lote-2024-01",
    "status": "inactive",
    "current_tab_id": null,
    "table_id": null,
    "activated_at": null,
    "created_at": "2024-12-28T10:00:00Z"
  }
}
```

**Erros:**
- `400 Bad Request`: Dados invalidos
- `409 Conflict`: Codigo ja existe

---

### Criar Lote de QR Codes

Cadastra multiplos QR codes de uma vez.

```
POST /api/v1/units/:unit_id/qr-codes/batch
```

**Permissoes:** `admin`, `manager`

**Request Body:**
```json
{
  "prefix": "",
  "start_number": 1034,
  "end_number": 1050,
  "type": "fixed",
  "category": "pulseira",
  "batch": "Noite-2024-12-28"
}
```

**Campos:**
| Campo | Tipo | Obrigatorio | Descricao |
|-------|------|-------------|-----------|
| prefix | string | Nao | Prefixo para os codigos |
| start_number | integer | Sim | Numero inicial |
| end_number | integer | Sim | Numero final |
| type | string | Sim | fixed, session, dynamic |
| category | string | Nao | Categoria dos QR codes |
| batch | string | Nao | Identificador do lote |

**Response (201 Created):**
```json
{
  "message": "Batch created successfully",
  "count": 17,
  "qr_codes": [
    {
      "id": "...",
      "code": "1034",
      "status": "inactive"
    },
    {
      "id": "...",
      "code": "1035",
      "status": "inactive"
    }
  ]
}
```

---

### Listar QR Codes

Retorna lista de QR codes da unidade.

```
GET /api/v1/units/:unit_id/qr-codes
```

**Permissoes:** `admin`, `manager`, `cashier`

**Query Parameters:**
| Parametro | Tipo | Default | Descricao |
|-----------|------|---------|-----------|
| status | string | - | Filtrar por status |
| category | string | - | Filtrar por categoria |
| batch | string | - | Filtrar por lote |
| type | string | - | Filtrar por tipo |
| limit | integer | 50 | Quantidade por pagina |
| offset | integer | 0 | Paginacao |

**Response (200 OK):**
```json
{
  "qr_codes": [
    {
      "id": "...",
      "code": "1037",
      "qr_hash": "a1b2c3...",
      "type": "fixed",
      "category": "pulseira",
      "batch": "Lote-2024-01",
      "status": "ready",
      "current_tab_id": null,
      "activated_at": "2024-12-28T18:00:00Z"
    }
  ],
  "pagination": {
    "total": 100,
    "limit": 50,
    "offset": 0
  }
}
```

---

### Buscar QR Code por ID

Retorna detalhes de um QR code especifico.

```
GET /api/v1/units/:unit_id/qr-codes/:id
```

**Permissoes:** `admin`, `manager`, `cashier`

**Response (200 OK):**
```json
{
  "qr_code": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "code": "1037",
    "qr_hash": "a1b2c3d4e5f6...",
    "type": "fixed",
    "category": "pulseira",
    "batch": "Lote-2024-01",
    "status": "in_use",
    "current_tab_id": "...",
    "table_id": null,
    "activated_at": "2024-12-28T18:00:00Z",
    "created_at": "2024-12-28T10:00:00Z"
  },
  "current_tab": {
    "id": "...",
    "customer_name": "Joao Silva",
    "customer_document": "123.456.789-00",
    "total": 125.50,
    "status": "open"
  }
}
```

---

### Ativar QR Codes

Ativa QR codes para uso (status: inactive -> ready).

```
POST /api/v1/units/:unit_id/qr-codes/activate
```

**Permissoes:** `admin`, `manager`

**Request Body (por IDs):**
```json
{
  "qr_code_ids": [
    "550e8400-...",
    "550e8401-..."
  ]
}
```

**Request Body (por range):**
```json
{
  "range": {
    "start": "1034",
    "end": "1050"
  }
}
```

**Response (200 OK):**
```json
{
  "message": "QR Codes activated successfully",
  "count": 17,
  "activated_ids": ["...", "..."]
}
```

**Erros:**
- `400 Bad Request`: QR codes ja estao ativos ou em uso

---

### Desativar QR Codes

Desativa QR codes (status: ready -> inactive).

```
POST /api/v1/units/:unit_id/qr-codes/deactivate
```

**Permissoes:** `admin`, `manager`

**Request Body (por IDs):**
```json
{
  "qr_code_ids": ["...", "..."]
}
```

**Request Body (todos ready):**
```json
{
  "all_ready": true
}
```

**Response (200 OK):**
```json
{
  "message": "QR Codes deactivated successfully",
  "count": 15
}
```

**Erros:**
- `400 Bad Request`: Nao pode desativar QR codes em uso (in_use)

---

### Vincular QR Code a Cliente

Vincula QR code a um cliente e cria Tab automaticamente.

```
POST /api/v1/qr-codes/:id/bind
```

**Permissoes:** `admin`, `manager`, `cashier`, `reception`

**Request Body:**
```json
{
  "customer_name": "Joao Silva",
  "customer_document": "123.456.789-00",
  "customer_phone": "11999999999",
  "minimum_consumption": 50.00
}
```

**Campos:**
| Campo | Tipo | Obrigatorio | Descricao |
|-------|------|-------------|-----------|
| customer_name | string | Sim | Nome do cliente |
| customer_document | string | Sim* | CPF (*obrigatorio para bar) |
| customer_phone | string | Nao | Telefone |
| minimum_consumption | decimal | Nao | Consumo minimo |

**Response (201 Created):**
```json
{
  "message": "QR Code bound successfully",
  "qr_code": {
    "id": "...",
    "code": "1037",
    "status": "in_use",
    "current_tab_id": "..."
  },
  "tab": {
    "id": "...",
    "tab_number": "1037",
    "customer_name": "Joao Silva",
    "customer_document": "123.456.789-00",
    "type": "standalone",
    "status": "open",
    "minimum_consumption": 50.00,
    "total": 0.00
  }
}
```

**Erros:**
- `400 Bad Request`: QR code nao esta ready
- `409 Conflict`: QR code ja esta em uso

---

### Desvincular QR Code

Desvincula QR code do cliente (apos pagamento).

```
POST /api/v1/qr-codes/:id/unbind
```

**Permissoes:** `admin`, `manager`, `cashier`

**Response (200 OK):**
```json
{
  "message": "QR Code unbound successfully",
  "qr_code": {
    "id": "...",
    "code": "1037",
    "status": "ready",
    "current_tab_id": null
  }
}
```

**Erros:**
- `400 Bad Request`: Tab ainda nao foi paga/fechada

---

### Buscar QR Code por Hash (Lookup)

Busca QR code pelo hash (usado ao escanear).

```
GET /api/v1/qr-codes/:qr_hash/lookup
```

**Permissoes:** `admin`, `manager`, `waiter`, `cashier`, `reception`

**Path Parameters:**
| Parametro | Tipo | Descricao |
|-----------|------|-----------|
| qr_hash | string | Hash do QR code escaneado |

**Response (200 OK) - QR Ready:**
```json
{
  "qr_code": {
    "id": "...",
    "code": "1037",
    "status": "ready"
  },
  "tab": null,
  "message": "QR Code ready to bind"
}
```

**Response (200 OK) - QR em Uso:**
```json
{
  "qr_code": {
    "id": "...",
    "code": "1037",
    "status": "in_use"
  },
  "tab": {
    "id": "...",
    "customer_name": "Joao Silva",
    "total": 125.50,
    "status": "open"
  }
}
```

---

### Atualizar Status do QR Code

Marca QR code como perdido/danificado/aposentado.

```
PATCH /api/v1/qr-codes/:id/status
```

**Permissoes:** `admin`, `manager`

**Request Body:**
```json
{
  "status": "lost",
  "notes": "Cliente foi embora com a pulseira"
}
```

**Status Permitidos:**
- `lost` - Perdido
- `damaged` - Danificado
- `retired` - Aposentado

**Response (200 OK):**
```json
{
  "message": "QR Code status updated",
  "qr_code": {
    "id": "...",
    "code": "1037",
    "status": "lost"
  }
}
```

---

### Estatisticas de QR Codes

Retorna estatisticas de uso dos QR codes.

```
GET /api/v1/units/:unit_id/qr-codes/stats
```

**Permissoes:** `admin`, `manager`

**Response (200 OK):**
```json
{
  "stats": {
    "total": 100,
    "by_status": {
      "inactive": 50,
      "ready": 30,
      "in_use": 18,
      "lost": 1,
      "damaged": 1,
      "retired": 0
    },
    "by_category": {
      "pulseira": 80,
      "cartao": 20
    }
  }
}
```

---

### Historico de Uso do QR Code

Retorna historico completo de uso de um QR code.

```
GET /api/v1/units/:unit_id/qr-codes/:id/history
```

**Permissoes:** `admin`, `manager`

**Response (200 OK):**
```json
{
  "qr_code": {
    "id": "...",
    "code": "1037"
  },
  "history": [
    {
      "id": "...",
      "action": "activated",
      "performed_by": {
        "id": "...",
        "name": "Admin"
      },
      "performed_at": "2024-12-28T18:00:00Z"
    },
    {
      "id": "...",
      "action": "bound",
      "tab_id": "...",
      "customer_document": "123.456.789-00",
      "performed_by": {
        "id": "...",
        "name": "Recepcao"
      },
      "performed_at": "2024-12-28T22:15:00Z"
    },
    {
      "id": "...",
      "action": "unbound",
      "tab_id": "...",
      "performed_by": {
        "id": "...",
        "name": "Caixa"
      },
      "performed_at": "2024-12-29T03:30:00Z"
    }
  ]
}
```

---

## Modelo de Dados

### QrCode

```typescript
interface QrCode {
  id: string;                    // UUID
  tenant_id: string;             // UUID
  unit_id: string;               // UUID
  code: string;                  // Codigo unico
  qr_hash: string;               // Hash do QR
  type: QrCodeType;              // fixed, session, dynamic
  category?: string;             // pulseira, cartao, etc
  batch?: string;                // Lote
  status: QrCodeStatus;          // inactive, ready, in_use, etc
  current_tab_id?: string;       // Tab vinculada
  table_id?: string;             // Mesa (se type=session)
  activated_at?: string;         // Data de ativacao
  deactivated_at?: string;       // Data de desativacao
  created_at: string;
  updated_at: string;
  notes?: string;
}

type QrCodeType = 'fixed' | 'session' | 'dynamic';
type QrCodeStatus = 'inactive' | 'ready' | 'in_use' | 'lost' | 'damaged' | 'retired';
```

### QrCodeUsageLog

```typescript
interface QrCodeUsageLog {
  id: string;
  qr_code_id: string;
  tab_id?: string;
  action: QrCodeAction;
  performed_by: string;          // User ID
  performed_at: string;
  customer_document?: string;
  notes?: string;
}

type QrCodeAction = 'activated' | 'deactivated' | 'bound' | 'unbound' | 'marked_lost' | 'marked_damaged' | 'retired';
```

---

## Exemplos de Uso

### cURL - Criar Lote de Pulseiras

```bash
curl -X POST http://localhost:3001/api/v1/units/:unit_id/qr-codes/batch \
  -H "Content-Type: application/json" \
  --cookie "access_token=<JWT_TOKEN>" \
  -d '{
    "start_number": 1001,
    "end_number": 1100,
    "type": "fixed",
    "category": "pulseira",
    "batch": "Lote-2024-01"
  }'
```

### cURL - Ativar Range

```bash
curl -X POST http://localhost:3001/api/v1/units/:unit_id/qr-codes/activate \
  -H "Content-Type: application/json" \
  --cookie "access_token=<JWT_TOKEN>" \
  -d '{
    "range": {
      "start": "1034",
      "end": "1050"
    }
  }'
```

### cURL - Vincular Cliente

```bash
curl -X POST http://localhost:3001/api/v1/qr-codes/:id/bind \
  -H "Content-Type: application/json" \
  --cookie "access_token=<JWT_TOKEN>" \
  -d '{
    "customer_name": "Joao Silva",
    "customer_document": "123.456.789-00"
  }'
```

---

## Veja Tambem

- [PRD - Product Requirements Document](../PRD.md)
- [Fluxos de Sessoes, Comandas e Pedidos](../flows/sessions-tabs-orders.md)
- [API de Tabs](./tabs.md)
