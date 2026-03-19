# API de Units (Unidades/Filiais)

## Visao Geral

A API de Units gerencia as unidades fisicas (filiais/lojas) de cada tenant.
Cada tenant pode ter multiplas unidades, e cada unidade opera de forma independente.

**Autenticacao:** JWT via HttpOnly Cookie (obrigatorio)

**Regras de Negocio Importantes:**
- Units NAO podem ser deletadas, apenas desativadas via `is_active`
- Nome da unidade deve ser unico dentro do mesmo tenant
- Units desativadas nao contam para cobranca (billing per_unit)
- Cada unit herda configuracoes do tenant mas pode ter settings proprios

---

## Endpoints para Usuarios do Tenant

Base URL: `/api/v1/units`

### Criar Unit

Cria uma nova unidade para o tenant do usuario autenticado.

```
POST /api/v1/units
```

**Permissao:** `tenant_admin` ou `platform_admin`

**Request Body:**
```json
{
  "name": "Filial Centro",
  "full_address": "Rua das Flores, 123 - Centro",
  "city": "Sao Paulo",
  "state": "SP",
  "zip_code": "01310-100",
  "phone": "(11) 3333-4444",
  "operating_hours": {
    "monday": {"open": "11:00", "close": "23:00", "is_closed": false},
    "tuesday": {"open": "11:00", "close": "23:00", "is_closed": false},
    "wednesday": {"open": "11:00", "close": "23:00", "is_closed": false},
    "thursday": {"open": "11:00", "close": "23:00", "is_closed": false},
    "friday": {"open": "11:00", "close": "00:00", "is_closed": false},
    "saturday": {"open": "11:00", "close": "00:00", "is_closed": false},
    "sunday": {"open": "11:00", "close": "22:00", "is_closed": false}
  }
}
```

**Campos:**
| Campo | Tipo | Obrigatorio | Descricao |
|-------|------|-------------|-----------|
| name | string | Sim | Nome da unidade (unico por tenant) |
| full_address | string | Nao | Endereco completo |
| city | string | Nao | Cidade |
| state | string | Nao | Estado (sigla: SP, RJ, etc) |
| zip_code | string | Nao | CEP |
| phone | string | Nao | Telefone de contato |
| operating_hours | object | Nao | Horario de funcionamento |

**Response (201 Created):**
```json
{
  "message": "Unit created successfully",
  "unit": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "name": "Filial Centro",
    "full_address": "Rua das Flores, 123 - Centro",
    "city": "Sao Paulo",
    "state": "SP",
    "zip_code": "01310-100",
    "phone": "(11) 3333-4444",
    "operating_hours": {...},
    "is_active": true,
    "created_at": "2025-12-27T10:00:00Z"
  }
}
```

**Erros:**
- `400 Bad Request`: Dados invalidos
- `401 Unauthorized`: Token ausente ou invalido
- `403 Forbidden`: Usuario nao tem permissao ou tenant inativo
- `409 Conflict`: Nome da unidade ja existe para este tenant

---

### Listar Units

Retorna lista de unidades do tenant do usuario autenticado.

```
GET /api/v1/units
```

**Permissao:** Qualquer usuario autenticado do tenant

**Query Parameters:**
| Parametro | Tipo | Default | Descricao |
|-----------|------|---------|-----------|
| limit | integer | 20 | Quantidade por pagina (max: 100) |
| offset | integer | 0 | Quantidade de registros a pular |
| active_only | boolean | false | Retornar apenas unidades ativas |

**Response (200 OK):**
```json
{
  "units": [
    {
      "id": "aaaa1111-1111-1111-1111-111111111111",
      "tenant_id": "11111111-1111-1111-1111-111111111111",
      "name": "Centro",
      "full_address": "Rua das Flores, 123 - Centro",
      "city": "Sao Paulo",
      "state": "SP",
      "zip_code": "01310-100",
      "phone": "(11) 3333-4444",
      "operating_hours": {...},
      "is_active": true,
      "created_at": "2025-12-27T10:00:00Z"
    }
  ],
  "pagination": {
    "total": 2,
    "limit": 20,
    "offset": 0
  }
}
```

**Com active_only=true:**
```json
{
  "units": [...],
  "total": 2
}
```

---

### Buscar Unit por ID

Retorna detalhes de uma unidade especifica.

```
GET /api/v1/units/{id}
```

**Permissao:** Qualquer usuario autenticado do tenant

**Path Parameters:**
| Parametro | Tipo | Descricao |
|-----------|------|-----------|
| id | UUID | ID da unidade |

**Response (200 OK) - Para admins/managers:**
```json
{
  "unit": {
    "id": "aaaa1111-1111-1111-1111-111111111111",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "name": "Centro",
    "full_address": "Rua das Flores, 123 - Centro",
    "city": "Sao Paulo",
    "state": "SP",
    "zip_code": "01310-100",
    "phone": "(11) 3333-4444",
    "operating_hours": {...},
    "settings": {
      "tables_count": 20,
      "default_prep_time_minutes": 25
    },
    "is_active": true,
    "created_at": "2025-12-27T10:00:00Z",
    "updated_at": "2025-12-27T10:00:00Z"
  }
}
```

**Erros:**
- `404 Not Found`: Unidade nao encontrada

---

### Atualizar Unit

Atualiza dados de uma unidade.

```
PUT /api/v1/units/{id}
```

**Permissao:** `tenant_admin` ou `manager`

**Request Body:**
```json
{
  "name": "Centro - Matriz",
  "full_address": "Rua das Flores, 123 - Centro",
  "city": "Sao Paulo",
  "state": "SP",
  "zip_code": "01310-100",
  "phone": "(11) 3333-4444",
  "operating_hours": {...},
  "settings": {
    "tables_count": 25,
    "default_prep_time_minutes": 20,
    "allow_reservations": true
  }
}
```

**Response (200 OK):**
```json
{
  "message": "Unit updated successfully",
  "unit": {...}
}
```

---

### Atualizar Status da Unit

Ativa ou desativa uma unidade.

```
PATCH /api/v1/units/{id}/status
```

**Permissao:** `tenant_admin`

**Request Body:**
```json
{
  "is_active": false
}
```

**Response (200 OK):**
```json
{
  "message": "Unit deactivated successfully",
  "unit": {
    "id": "aaaa1111-1111-1111-1111-111111111111",
    "name": "Centro",
    "is_active": false,
    ...
  }
}
```

**Nota:** Unidades desativadas:
- Nao aparecem no cardapio publico
- Nao recebem novos pedidos
- Nao contam para cobranca (per_unit billing)
- Dados historicos sao preservados

---

### Contar Units Ativas

Retorna quantidade de unidades ativas (para informacao de billing).

```
GET /api/v1/units/count
```

**Permissao:** `tenant_admin`

**Response (200 OK):**
```json
{
  "active_units": 2
}
```

---

## Endpoints Administrativos (Staff Admin)

### Criar Unit para Tenant

Cria uma unidade para um tenant especifico.

```
POST /api/v1/admin/tenants/{tenant_id}/units
```

**Permissao:** `platform_admin`

**Path Parameters:**
| Parametro | Tipo | Descricao |
|-----------|------|-----------|
| tenant_id | UUID | ID do tenant |

**Request Body:** (mesmo do POST /units)

---

### Listar Units de um Tenant

Lista unidades de um tenant especifico.

```
GET /api/v1/admin/tenants/{tenant_id}/units
```

**Permissao:** `platform_admin`

**Query Parameters:** (mesmos do GET /units)

---

### Buscar Unit por ID (Qualquer Tenant)

Busca uma unidade independente do tenant.

```
GET /api/v1/admin/units/{id}
```

**Permissao:** `platform_admin`

---

## Codigos de Erro

| Codigo | Descricao |
|--------|-----------|
| 400 | Bad Request - Dados invalidos (ex: estado invalido) |
| 401 | Unauthorized - Token JWT ausente ou expirado |
| 403 | Forbidden - Usuario nao tem permissao ou tenant inativo |
| 404 | Not Found - Unidade nao encontrada |
| 409 | Conflict - Nome da unidade ja existe para este tenant |
| 500 | Internal Server Error - Erro interno do servidor |

---

## Exemplos de Uso

### cURL - Criar Unit

```bash
curl -X POST http://localhost:3001/api/v1/units \
  -H "Content-Type: application/json" \
  --cookie "access_token=<JWT_TOKEN>" \
  -d '{
    "name": "Nova Filial",
    "city": "Rio de Janeiro",
    "state": "RJ"
  }'
```

### cURL - Desativar Unit

```bash
curl -X PATCH http://localhost:3001/api/v1/units/aaaa1111-1111-1111-1111-111111111111/status \
  -H "Content-Type: application/json" \
  --cookie "access_token=<JWT_TOKEN>" \
  -d '{"is_active": false}'
```

### TypeScript/Fetch

```typescript
// Listar unidades ativas
const response = await fetch('/api/v1/units?active_only=true', {
  method: 'GET',
  credentials: 'include',
});

const data = await response.json();
console.log(`Total de unidades ativas: ${data.total}`);

// Criar nova unidade
const createResponse = await fetch('/api/v1/units', {
  method: 'POST',
  credentials: 'include',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    name: 'Nova Filial',
    city: 'Curitiba',
    state: 'PR',
    operating_hours: {
      monday: { open: '10:00', close: '22:00', is_closed: false },
      // ... outros dias
    }
  }),
});
```

---

## Modelo de Dados

### Unit

```typescript
interface Unit {
  id: string;                           // UUID
  tenant_id: string;                    // UUID do tenant
  name: string;                         // Nome da unidade
  full_address?: string;                // Endereco completo
  city?: string;                        // Cidade
  state?: string;                       // Estado (sigla)
  zip_code?: string;                    // CEP
  phone?: string;                       // Telefone
  operating_hours?: OperatingHours;     // Horarios de funcionamento
  settings?: UnitSettings;              // Configuracoes da unidade
  is_active: boolean;                   // Se a unidade esta ativa
  created_at: string;                   // Data de criacao (ISO 8601)
  updated_at: string;                   // Data de atualizacao (ISO 8601)
}
```

### OperatingHours

```typescript
interface OperatingHours {
  monday?: DayHours;
  tuesday?: DayHours;
  wednesday?: DayHours;
  thursday?: DayHours;
  friday?: DayHours;
  saturday?: DayHours;
  sunday?: DayHours;
}

interface DayHours {
  open: string;       // Hora de abertura (HH:MM)
  close: string;      // Hora de fechamento (HH:MM)
  is_closed: boolean; // Se esta fechado neste dia
}
```

### UnitSettings

```typescript
interface UnitSettings {
  tables_count?: number;              // Quantidade de mesas (restaurante)
  areas_count?: number;               // Quantidade de areas (bar/pub)
  default_prep_time_minutes?: number; // Tempo medio de preparo
  allow_reservations?: boolean;       // Permite reservas
  minimum_consumption?: number;       // Consumo minimo (bar/pub)
  require_customer_photo?: boolean;   // Exigir foto do cliente
  // Outras configuracoes especificas da unidade
}
```

---

## Veja Tambem

- [API de Tenants](./tenants.md) - Gerenciamento de tenants
- [API de Tables](./tables.md) - Gerenciamento de mesas (restaurante)
- [API de Areas](./areas.md) - Gerenciamento de areas (bar/pub)
- [API de Auth](./auth.md) - Autenticacao e tokens
