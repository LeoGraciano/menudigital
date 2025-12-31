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

### Estacoes KDS

Estacoes sao configuradas por unidade e podem filtrar por:
- **Categorias**: Mostrar apenas itens de categorias especificas
- **Destino**: kitchen ou bar

### Configuracao de Tempo (Cascata)

A configuracao de tempo para alertas segue uma hierarquia em cascata:
- **Unit** tem prioridade (se configurado)
- **Tenant** e o fallback (valores padrao: warning=15min, critical=25min)

### Cores por Item (Batch Preparation)

Itens iguais recebem o mesmo `color_index` para facilitar preparo em lote.
O frontend mapeia o `color_index` (0-N) para uma paleta de cores.

### Referencia do Cliente

Formato: `Mesa {numero} - {nome}` ou apenas `Mesa {numero}` se sem nome.

---

## Endpoints REST

### Gerenciamento de Estacoes KDS

#### Listar Estacoes

```
GET /api/v1/units/:unit_id/kds/stations
```

**Permissoes:** `admin`, `manager`, `kitchen`, `bar`

**Response (200 OK):**
```json
[
  {
    "id": "550e8400-...",
    "unit_id": "...",
    "name": "Cozinha Principal",
    "destination": "kitchen",
    "category_ids": ["...", "..."],
    "is_active": true,
    "created_at": "2024-12-28T20:00:00Z",
    "updated_at": "2024-12-28T20:00:00Z"
  }
]
```

#### Criar Estacao

```
POST /api/v1/units/:unit_id/kds/stations
```

**Permissoes:** `admin`, `manager`

**Request Body:**
```json
{
  "name": "Cozinha Principal",
  "destination": "kitchen",
  "category_ids": ["uuid-categoria-1", "uuid-categoria-2"]
}
```

**Response (201 Created):**
```json
{
  "id": "550e8400-...",
  "unit_id": "...",
  "name": "Cozinha Principal",
  "destination": "kitchen",
  "category_ids": ["...", "..."],
  "is_active": true,
  "created_at": "2024-12-28T20:00:00Z",
  "updated_at": "2024-12-28T20:00:00Z"
}
```

#### Atualizar Estacao

```
PATCH /api/v1/kds/stations/:id
```

**Permissoes:** `admin`, `manager`

**Request Body:**
```json
{
  "name": "Cozinha Quente",
  "is_active": true
}
```

#### Deletar Estacao

```
DELETE /api/v1/kds/stations/:id
```

**Permissoes:** `admin`, `manager`

**Response:** 204 No Content

---

### Visualizacao KDS (Painel Cozinha)

#### Listar Pedidos para Estacao

Lista pedidos ativos para uma estacao KDS especifica.

```
GET /api/v1/kds/stations/:id/orders
```

**Permissoes:** `admin`, `manager`, `kitchen`, `bar`

**Response (200 OK):**
```json
{
  "orders": [
    {
      "id": "550e8400-...",
      "order_number": 42,
      "status": "preparing",
      "customer_reference": "Mesa 05 - Joao",
      "elapsed_minutes": 12,
      "time_status": "warning",
      "notes": "Cliente vegetariano",
      "items": [
        {
          "menu_item_id": "...",
          "menu_item_name": "Picanha 400g",
          "total_quantity": 3,
          "color_index": 0,
          "items": [
            { 
              "id": "...", 
              "quantity": 2, 
              "notes": "Mal passado",
              "status": "preparing"
            },
            { 
              "id": "...", 
              "quantity": 1, 
              "notes": null,
              "status": "preparing"
            }
          ]
        },
        {
          "menu_item_id": "...",
          "menu_item_name": "Arroz",
          "total_quantity": 2,
          "color_index": 1,
          "items": [
            { "id": "...", "quantity": 2, "notes": null, "status": "pending" }
          ]
        }
      ],
      "created_at": "2024-12-28T20:15:00Z"
    }
  ],
  "summary": {
    "total_confirmed": 5,
    "total_preparing": 3,
    "oldest_minutes": 18
  }
}
```

**Campos Importantes:**

| Campo | Descricao |
|-------|-----------|
| `elapsed_minutes` | Minutos desde a criacao do pedido |
| `time_status` | `ok`, `warning`, ou `critical` |
| `color_index` | Indice para cor do item (preparo em lote) |
| `customer_reference` | "Mesa X - Nome" ou "Mesa X" |

---

### Visualizacao Cumim/Garcom

#### Listar Pedidos Prontos (Expedicao)

Lista pedidos prontos agrupados por mesa/cliente.

```
GET /api/v1/units/:unit_id/kds/expedition/orders
```

**Permissoes:** `admin`, `manager`, `kitchen`, `bar`, `waiter`

**Response (200 OK):**
```json
{
  "groups": [
    {
      "table_number": "05",
      "customer_name": "Joao",
      "customer_reference": "Mesa 05 - Joao",
      "elapsed_minutes": 5,
      "orders": [
        {
          "id": "...",
          "order_number": 42,
          "items": [
            { "name": "Picanha 400g", "quantity": 2 },
            { "name": "Arroz", "quantity": 2 }
          ]
        }
      ]
    },
    {
      "table_number": "12",
      "customer_name": "Ana",
      "customer_reference": "Mesa 12 - Ana",
      "elapsed_minutes": 8,
      "orders": [
        {
          "id": "...",
          "order_number": 45,
          "items": [
            { "name": "Sobremesa", "quantity": 1 }
          ]
        }
      ]
    }
  ],
  "total_ready": 2
}
```

---

### Configuracao de Tempo

#### Obter Configuracao KDS

Retorna configuracao de tempo com fonte (unit ou tenant).

```
GET /api/v1/units/:unit_id/kds/config
```

**Permissoes:** `admin`, `manager`

**Response (200 OK):**
```json
{
  "warning_minutes": 15,
  "critical_minutes": 25,
  "source": "tenant"
}
```

Ou se a unit tiver configuracao propria:

```json
{
  "warning_minutes": 10,
  "critical_minutes": 20,
  "source": "unit"
}
```

---

### Acoes KDS

#### Atualizar Status do Pedido

Atualiza status de um pedido via KDS (suporta reversao).

```
PATCH /api/v1/kds/orders/:id/status
```

**Permissoes:** `admin`, `manager`, `kitchen`, `bar`

**Request Body:**
```json
{
  "status": "preparing",
  "reason": "Corrigindo status acidental"
}
```

**Transicoes Permitidas:**
- `confirmed` -> `preparing` (iniciar preparo)
- `preparing` -> `ready` (marcar pronto)
- `ready` -> `preparing` (reversao - erro acidental)
- `ready` -> `delivered` (marcar entregue)

**Response (200 OK):**
```json
{
  "id": "...",
  "status": "preparing",
  "updated_at": "2024-12-28T20:20:00Z"
}
```

#### Atualizar Status de Item

Atualiza status de um item especifico.

```
PATCH /api/v1/kds/order-items/:id/status
```

**Permissoes:** `admin`, `manager`, `kitchen`, `bar`

**Request Body:**
```json
{
  "status": "ready"
}
```

**Response (200 OK):**
```json
{
  "id": "...",
  "status": "ready",
  "order_id": "...",
  "all_items_ready": false,
  "ready_count": 2,
  "total_count": 3
}
```

---

### Print Jobs

#### Listar Trabalhos de Impressao

```
GET /api/v1/units/:unit_id/kds/print-jobs
```

**Query Parameters:**
| Parametro | Tipo | Default | Descricao |
|-----------|------|---------|-----------|
| status | string | pending | Filtrar por status |
| printer_id | uuid | - | Filtrar por impressora |

#### Criar Trabalho de Impressao

```
POST /api/v1/units/:unit_id/kds/print-jobs
```

**Request Body:**
```json
{
  "station_id": "...",
  "order_id": "...",
  "printer_name": "Cozinha-01",
  "content": "..."
}
```

#### Atualizar Status do Print Job

```
PATCH /api/v1/kds/print-jobs/:id
```

**Request Body:**
```json
{
  "status": "printed"
}
```

---

## WebSocket

### Conexao

```
WebSocket: /ws/kds/:unit_id?token=JWT_TOKEN
```

**Parametros:**
| Parametro | Tipo | Descricao |
|-----------|------|-----------|
| unit_id | UUID | ID da unidade |
| token | string | JWT token (query param) |

**Exemplo de Conexao:**
```javascript
const ws = new WebSocket(
  'wss://api.example.com/ws/kds/unit-id?token=JWT_TOKEN'
);
```

---

### Eventos Server -> Client

#### Novo Pedido

```json
{
  "type": "order:new",
  "order_id": "550e8400-...",
  "order_number": 42,
  "tab_id": "...",
  "status": "confirmed",
  "items": [
    {
      "id": "...",
      "menu_item_name": "Picanha 400g",
      "quantity": 2,
      "notes": "Mal passado"
    }
  ]
}
```

#### Status do Pedido Alterado

```json
{
  "type": "order:status_changed",
  "order_id": "550e8400-...",
  "old_status": "confirmed",
  "new_status": "preparing"
}
```

#### Pedido Cancelado

```json
{
  "type": "order:cancelled",
  "order_id": "550e8400-...",
  "reason": "Cliente desistiu"
}
```

#### Status do Item Alterado

```json
{
  "type": "item:status_changed",
  "order_id": "550e8400-...",
  "item_id": "...",
  "old_status": "preparing",
  "new_status": "ready"
}
```

#### Configuracao Atualizada

```json
{
  "type": "config:updated",
  "warning_minutes": 10,
  "critical_minutes": 20
}
```

#### Pong (resposta a Ping)

```json
{
  "type": "pong"
}
```

#### Erro

```json
{
  "type": "error",
  "message": "Pedido nao encontrado"
}
```

---

### Eventos Client -> Server

#### Ping (keep-alive)

```json
{
  "type": "ping"
}
```

#### Iniciar Preparo

```json
{
  "type": "order:start_prep",
  "order_id": "550e8400-..."
}
```

#### Marcar Pedido Pronto

```json
{
  "type": "order:mark_ready",
  "order_id": "550e8400-..."
}
```

#### Voltar para Preparo (Reversao)

```json
{
  "type": "order:back_to_prep",
  "order_id": "550e8400-..."
}
```

#### Marcar Pedido Entregue

```json
{
  "type": "order:delivered",
  "order_id": "550e8400-..."
}
```

#### Marcar Item Pronto

```json
{
  "type": "item:mark_ready",
  "item_id": "550e8400-..."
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
| | 5 min [OK]  | | 12 min [!]  | | 18 min [!!] |   |
| +-------------+ +-------------+ +-------------+   |
| | Joao        | | Maria       | | Pedro       |   |
| |             | |             | |             |   |
| | [COR 0]     | | [COR 1]     | | [COR 0]     |   |
| | 3x Picanha  | | 1x Salmao   | | 2x Picanha  |   |
| |   2x Mal p. | |   Sem sal   | |   Bem pass. |   |
| |   1x Normal | |             | |             |   |
| |             | |             | |             |   |
| | [COR 2]     | | [COR 2]     | | [COR 1]     |   |
| | 2x Arroz    | | 2x Arroz    | | 1x Batata   |   |
| |             | |             | |             |   |
| | [INICIAR]   | | PREPARANDO  | | [PRONTO]    |   |
| +-------------+ +-------------+ +-------------+   |
|                                                   |
+--------------------------------------------------+
| Confirmados: 5  |  Preparando: 3  |  Mais antigo: 18min |
+--------------------------------------------------+
```

### Layout Sugerido - Cumim/Expedicao

```
+--------------------------------------------------+
|                   PEDIDOS PRONTOS                 |
+--------------------------------------------------+
|                                                   |
| +--------------------------------------------+    |
| | MESA 05 - Joao                             |    |
| | Pronto ha 2 min                            |    |
| |                                            |    |
| | Pedido #42:                                |    |
| | - 2x Picanha 400g                          |    |
| | - 2x Arroz                                 |    |
| |                                            |    |
| | [ENTREGUE]                                 |    |
| +--------------------------------------------+    |
|                                                   |
| +--------------------------------------------+    |
| | MESA 12 - Ana                       [!!!]  |    |
| | Pronto ha 8 min                            |    |
| |                                            |    |
| | Pedido #45:                                |    |
| | - 1x Sobremesa                             |    |
| |                                            |    |
| | [ENTREGUE]                                 |    |
| +--------------------------------------------+    |
|                                                   |
+--------------------------------------------------+
| Total Prontos: 2                                  |
+--------------------------------------------------+
```

---

## Alertas e Cores

### Tempo de Espera (TimeStatus)

| Status | Cor | Condicao |
|--------|-----|----------|
| `ok` | Verde | elapsed < warning_minutes |
| `warning` | Amarelo | elapsed >= warning_minutes E < critical_minutes |
| `critical` | Vermelho | elapsed >= critical_minutes |

**Valores Padrao (tenant):**
- warning_minutes: 15
- critical_minutes: 25

### Status do Pedido

| Status | Cor | Descricao |
|--------|-----|-----------|
| pending | Cinza | Aguardando confirmacao |
| confirmed | Azul | Confirmado, aguardando preparo |
| preparing | Amarelo | Em preparo |
| ready | Verde | Pronto para entrega |
| delivered | - | Entregue (removido do KDS) |
| cancelled | - | Cancelado (removido do KDS) |

### Color Index (Preparo em Lote)

O `color_index` e calculado automaticamente via hash do `menu_item_id`.
Itens iguais sempre terao o mesmo indice de cor, facilitando identificacao visual para preparo em lote.

Frontend mapeia para paleta de cores:
```javascript
const COLORS = ['#FF6B6B', '#4ECDC4', '#45B7D1', '#96CEB4', '#FFEAA7', '#DDA0DD'];
const itemColor = COLORS[item.color_index % COLORS.length];
```

---

## Modelo de Dados

### KdsOrderResponse

```typescript
interface KdsOrderResponse {
  id: string;
  order_number: number;
  status: OrderStatus;
  customer_reference: string;  // "Mesa 05 - Joao"
  elapsed_minutes: number;
  time_status: 'ok' | 'warning' | 'critical';
  notes?: string;
  items: KdsOrderItemGroup[];
  created_at: string;
}

interface KdsOrderItemGroup {
  menu_item_id: string;
  menu_item_name: string;
  total_quantity: number;
  color_index: number;
  items: KdsOrderItemDetail[];
}

interface KdsOrderItemDetail {
  id: string;
  quantity: number;
  notes?: string;
  status: OrderItemStatus;
}
```

### ExpeditionGroupResponse

```typescript
interface ExpeditionGroupResponse {
  table_number: string;
  customer_name?: string;
  customer_reference: string;
  elapsed_minutes: number;
  orders: ExpeditionOrder[];
}

interface ExpeditionOrder {
  id: string;
  order_number: number;
  items: ExpeditionItem[];
}

interface ExpeditionItem {
  name: string;
  quantity: number;
}
```

### KdsConfigResponse

```typescript
interface KdsConfigResponse {
  warning_minutes: number;
  critical_minutes: number;
  source: 'unit' | 'tenant';
}
```

---

## Exemplos de Uso

### JavaScript - Conexao WebSocket Completa

```javascript
class KdsWebSocket {
  constructor(unitId, token) {
    this.unitId = unitId;
    this.token = token;
    this.ws = null;
    this.reconnectAttempts = 0;
  }

  connect() {
    this.ws = new WebSocket(
      `wss://api.example.com/ws/kds/${this.unitId}?token=${this.token}`
    );

    this.ws.onopen = () => {
      console.log('Connected to KDS');
      this.reconnectAttempts = 0;
      this.startPingInterval();
    };

    this.ws.onmessage = (event) => {
      const message = JSON.parse(event.data);
      this.handleMessage(message);
    };

    this.ws.onclose = () => {
      console.log('Disconnected from KDS');
      this.scheduleReconnect();
    };

    this.ws.onerror = (error) => {
      console.error('WebSocket error:', error);
    };
  }

  handleMessage(message) {
    switch (message.type) {
      case 'order:new':
        this.addOrderToDisplay(message);
        this.playNotificationSound();
        break;
      case 'order:status_changed':
        this.updateOrderStatus(message);
        break;
      case 'order:cancelled':
        this.removeOrder(message.order_id);
        break;
      case 'item:status_changed':
        this.updateItemStatus(message);
        break;
      case 'pong':
        // Keep-alive response
        break;
      case 'error':
        console.error('KDS error:', message.message);
        break;
    }
  }

  // Acoes
  startPrep(orderId) {
    this.send({ type: 'order:start_prep', order_id: orderId });
  }

  markReady(orderId) {
    this.send({ type: 'order:mark_ready', order_id: orderId });
  }

  backToPrep(orderId) {
    this.send({ type: 'order:back_to_prep', order_id: orderId });
  }

  markDelivered(orderId) {
    this.send({ type: 'order:delivered', order_id: orderId });
  }

  markItemReady(itemId) {
    this.send({ type: 'item:mark_ready', item_id: itemId });
  }

  send(message) {
    if (this.ws.readyState === WebSocket.OPEN) {
      this.ws.send(JSON.stringify(message));
    }
  }

  startPingInterval() {
    setInterval(() => {
      this.send({ type: 'ping' });
    }, 30000);
  }

  scheduleReconnect() {
    const delay = Math.min(1000 * Math.pow(2, this.reconnectAttempts), 30000);
    this.reconnectAttempts++;
    setTimeout(() => this.connect(), delay);
  }
}

// Uso
const kds = new KdsWebSocket('unit-uuid', 'jwt-token');
kds.connect();
```

### cURL - Listar Pedidos da Estacao

```bash
curl -X GET "http://localhost:3001/api/v1/kds/stations/:station_id/orders" \
  --cookie "access_token=<JWT_TOKEN>"
```

### cURL - Atualizar Status do Pedido

```bash
curl -X PATCH "http://localhost:3001/api/v1/kds/orders/:order_id/status" \
  --cookie "access_token=<JWT_TOKEN>" \
  -H "Content-Type: application/json" \
  -d '{"status": "preparing"}'
```

### cURL - Reverter Pedido (Ready -> Preparing)

```bash
curl -X PATCH "http://localhost:3001/api/v1/kds/orders/:order_id/status" \
  --cookie "access_token=<JWT_TOKEN>" \
  -H "Content-Type: application/json" \
  -d '{"status": "preparing", "reason": "Erro acidental"}'
```

### cURL - Obter Configuracao KDS

```bash
curl -X GET "http://localhost:3001/api/v1/units/:unit_id/kds/config" \
  --cookie "access_token=<JWT_TOKEN>"
```

---

## Veja Tambem

- [Arquitetura KDS](../kds-architecture.md) - Documentacao tecnica detalhada
- [PRD - Product Requirements Document](../PRD.md)
- [Fluxos de Sessoes, Comandas e Pedidos](../flows/sessions-tabs-orders.md)
- [API de Orders](./orders.md)
- [API de Tabs](./tabs.md)
