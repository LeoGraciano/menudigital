# API de Tenants

## Visao Geral

A API de Tenants gerencia os estabelecimentos (restaurantes, bares, pubs) na plataforma multi-tenant.
Apenas usuarios com role `platform_admin` podem gerenciar tenants diretamente.

**Base URL:** `/api/v1/admin/tenants`

**Autenticacao:** JWT via HttpOnly Cookie (obrigatorio)

**Regras de Negocio Importantes:**
- Tenants NAO podem ser deletados uma vez criados
- Para desativar um tenant, use a atualizacao de status para `suspended` ou `cancelled`
- Cada tenant pode customizar nomes de roles/personas via settings
- Slug deve ser unico em toda a plataforma
- CNPJ deve ser unico (quando informado)

---

## Endpoints

### Criar Tenant

Cria um novo tenant (estabelecimento) na plataforma.

```
POST /api/v1/admin/tenants
```

**Permissao:** `platform_admin`

**Request Body:**
```json
{
  "slug": "meu-restaurante",
  "name": "Meu Restaurante",
  "business_type": "restaurant",
  "cnpj": "12.345.678/0001-90",
  "contact_email": "contato@meurestaurante.com",
  "phone": "(11) 99999-9999"
}
```

**Campos:**
| Campo | Tipo | Obrigatorio | Descricao |
|-------|------|-------------|-----------|
| slug | string | Sim | Identificador unico URL-friendly |
| name | string | Sim | Nome do estabelecimento |
| business_type | string | Sim | Tipo: `restaurant`, `bar`, `pub`, `hybrid` |
| cnpj | string | Nao | CNPJ do estabelecimento |
| contact_email | string | Sim | Email de contato principal |
| phone | string | Nao | Telefone de contato |

**Response (201 Created):**
```json
{
  "message": "Tenant created successfully",
  "tenant": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "slug": "meu-restaurante",
    "name": "Meu Restaurante",
    "business_type": "restaurant",
    "contact_email": "contato@meurestaurante.com",
    "phone": "(11) 99999-9999",
    "logo_url": null,
    "subscription_plan": "trial",
    "status": "active"
  }
}
```

**Erros:**
- `400 Bad Request`: Dados invalidos ou business_type invalido
- `401 Unauthorized`: Token ausente ou invalido
- `403 Forbidden`: Usuario nao tem permissao (nao e platform_admin)
- `409 Conflict`: Slug ou CNPJ ja em uso

---

### Listar Tenants

Retorna lista paginada de todos os tenants.

```
GET /api/v1/admin/tenants
```

**Permissao:** `platform_admin`

**Query Parameters:**
| Parametro | Tipo | Default | Descricao |
|-----------|------|---------|-----------|
| limit | integer | 20 | Quantidade por pagina (max: 100) |
| offset | integer | 0 | Quantidade de registros a pular |

**Response (200 OK):**
```json
{
  "tenants": [
    {
      "id": "11111111-1111-1111-1111-111111111111",
      "slug": "restaurante-bom-sabor",
      "name": "Restaurante Bom Sabor",
      "business_type": "restaurant",
      "contact_email": "contato@bomsabor.com",
      "phone": "(11) 99999-8888",
      "logo_url": null,
      "subscription_plan": "professional",
      "status": "active"
    }
  ],
  "pagination": {
    "total": 15,
    "limit": 20,
    "offset": 0
  }
}
```

---

### Buscar Tenant por ID

Retorna detalhes de um tenant especifico.

```
GET /api/v1/admin/tenants/{id}
```

**Permissao:** `platform_admin`

**Path Parameters:**
| Parametro | Tipo | Descricao |
|-----------|------|-----------|
| id | UUID | ID do tenant |

**Response (200 OK):**
```json
{
  "tenant": {
    "id": "11111111-1111-1111-1111-111111111111",
    "slug": "restaurante-bom-sabor",
    "name": "Restaurante Bom Sabor",
    "business_type": "restaurant",
    "contact_email": "contato@bomsabor.com",
    "phone": "(11) 99999-8888",
    "logo_url": null,
    "subscription_plan": "professional",
    "status": "active"
  }
}
```

**Erros:**
- `404 Not Found`: Tenant nao encontrado

---

### Buscar Tenant por Slug

Retorna detalhes de um tenant pelo slug.

```
GET /api/v1/admin/tenants/slug/{slug}
```

**Permissao:** `platform_admin`

**Path Parameters:**
| Parametro | Tipo | Descricao |
|-----------|------|-----------|
| slug | string | Slug do tenant |

**Response (200 OK):**
```json
{
  "tenant": {
    "id": "11111111-1111-1111-1111-111111111111",
    "slug": "restaurante-bom-sabor",
    "name": "Restaurante Bom Sabor",
    "business_type": "restaurant",
    "contact_email": "contato@bomsabor.com",
    "phone": "(11) 99999-8888",
    "logo_url": null,
    "subscription_plan": "professional",
    "status": "active"
  }
}
```

---

### Atualizar Tenant

Atualiza dados basicos de um tenant.

```
PUT /api/v1/admin/tenants/{id}
```

**Permissao:** `platform_admin`

**Request Body:**
```json
{
  "name": "Restaurante Bom Sabor - Matriz",
  "business_type": "restaurant",
  "cnpj": "12.345.678/0001-90",
  "contact_email": "matriz@bomsabor.com",
  "phone": "(11) 98888-7777",
  "logo_url": "https://storage.example.com/logos/bomsabor.png"
}
```

**Response (200 OK):**
```json
{
  "message": "Tenant updated successfully",
  "tenant": {
    "id": "11111111-1111-1111-1111-111111111111",
    "slug": "restaurante-bom-sabor",
    "name": "Restaurante Bom Sabor - Matriz",
    "business_type": "restaurant",
    "contact_email": "matriz@bomsabor.com",
    "phone": "(11) 98888-7777",
    "logo_url": "https://storage.example.com/logos/bomsabor.png",
    "subscription_plan": "professional",
    "status": "active"
  }
}
```

**Nota:** O `slug` nao pode ser alterado apos a criacao.

---

### Atualizar Settings do Tenant

Atualiza configuracoes personalizaveis do tenant (roles, temas, etc).

```
PUT /api/v1/admin/tenants/{id}/settings
```

**Permissao:** `platform_admin` ou `tenant_admin` (apenas proprio tenant)

**Request Body:**
```json
{
  "roles": [
    {
      "system_role": "waiter",
      "display_name_pt": "Atendente",
      "display_name_en": "Attendant",
      "is_enabled": true
    },
    {
      "system_role": "kitchen",
      "display_name_pt": "Cozinheiro",
      "display_name_en": "Cook",
      "is_enabled": true
    }
  ],
  "order_statuses": [
    {
      "system_status": "pending",
      "display_name_pt": "Aguardando",
      "display_name_en": "Waiting",
      "color": "#FFA500"
    }
  ],
  "theme": {
    "primary_color": "#2E7D32",
    "secondary_color": "#FFA000"
  },
  "service_fee_enabled": true,
  "service_fee_percentage": 10.0,
  "minimum_consumption_enabled": false,
  "require_customer_photo": false
}
```

**Campos de Settings:**
| Campo | Tipo | Descricao |
|-------|------|-----------|
| roles | array | Configuracao de nomes de roles |
| order_statuses | array | Configuracao de status de pedidos |
| theme | object | Cores do tema (primary_color, secondary_color) |
| service_fee_enabled | boolean | Taxa de servico habilitada |
| service_fee_percentage | number | Percentual da taxa de servico |
| minimum_consumption_enabled | boolean | Consumo minimo habilitado (bar/pub) |
| minimum_consumption_value | number | Valor do consumo minimo |
| require_customer_photo | boolean | Exigir foto do cliente (bar/pub) |

**System Roles Disponiveis:**
- `tenant_admin` - Administrador do tenant
- `manager` - Gerente
- `waiter` - Garccom/Atendente
- `kitchen` - Cozinha
- `cashier` - Caixa
- `reception` - Recepcao (bar/pub)

**Response (200 OK):**
```json
{
  "message": "Tenant settings updated successfully",
  "tenant": { ... }
}
```

---

### Atualizar Status do Tenant

Atualiza o status do tenant (suspender, reativar, cancelar).

```
PATCH /api/v1/admin/tenants/{id}/status
```

**Permissao:** `platform_admin`

**Request Body:**
```json
{
  "status": "suspended"
}
```

**Status Disponiveis:**
| Status | Descricao |
|--------|-----------|
| active | Tenant ativo e operacional |
| suspended | Tenant suspenso temporariamente |
| cancelled | Tenant cancelado (contrato encerrado) |
| trial | Periodo de teste (14 dias) |

**Response (200 OK):**
```json
{
  "message": "Tenant status updated successfully",
  "tenant": {
    "id": "11111111-1111-1111-1111-111111111111",
    "slug": "restaurante-bom-sabor",
    "name": "Restaurante Bom Sabor",
    "business_type": "restaurant",
    "contact_email": "contato@bomsabor.com",
    "phone": "(11) 99999-8888",
    "logo_url": null,
    "subscription_plan": "professional",
    "status": "suspended"
  }
}
```

**Nota:** Use este endpoint para "desativar" tenants. NAO existe endpoint de DELETE.

---

### Atualizar Assinatura do Tenant

Atualiza plano de assinatura, tipo de cobranca e modo de pagamento.

```
PATCH /api/v1/admin/tenants/{id}/subscription
```

**Permissao:** `platform_admin`

**Request Body:**
```json
{
  "subscription_plan": "professional",
  "billing_type": "per_order",
  "payment_mode": "integrated"
}
```

**Campos:**
| Campo | Tipo | Valores Aceitos |
|-------|------|-----------------|
| subscription_plan | string | trial, starter, professional, enterprise |
| billing_type | string | per_unit, per_order |
| payment_mode | string | manual, integrated |

**Tipos de Cobranca:**
| Tipo | Descricao |
|------|-----------|
| per_unit | Cobranca fixa por unidade/filial ativa |
| per_order | Cobranca por numero de pedidos processados |

**Modos de Pagamento:**
| Modo | Descricao |
|------|-----------|
| manual | Cliente paga no local (dinheiro, cartao fisico) |
| integrated | Pagamento integrado via gateway (PIX, cartao online) |

**Response (200 OK):**
```json
{
  "message": "Tenant subscription updated successfully",
  "tenant": { ... }
}
```

---

## Codigos de Erro

| Codigo | Descricao |
|--------|-----------|
| 400 | Bad Request - Dados invalidos ou campos obrigatorios ausentes |
| 401 | Unauthorized - Token JWT ausente ou expirado |
| 403 | Forbidden - Usuario nao tem permissao para a acao |
| 404 | Not Found - Tenant nao encontrado |
| 409 | Conflict - Slug ou CNPJ ja em uso |
| 422 | Unprocessable Entity - Erro de validacao |
| 500 | Internal Server Error - Erro interno do servidor |

---

## Exemplos de Uso

### cURL - Criar Tenant

```bash
curl -X POST http://localhost:3001/api/v1/admin/tenants \
  -H "Content-Type: application/json" \
  --cookie "access_token=<JWT_TOKEN>" \
  -d '{
    "slug": "pizzaria-bella",
    "name": "Pizzaria Bella",
    "business_type": "restaurant",
    "contact_email": "contato@pizzariabella.com"
  }'
```

### cURL - Suspender Tenant

```bash
curl -X PATCH http://localhost:3001/api/v1/admin/tenants/11111111-1111-1111-1111-111111111111/status \
  -H "Content-Type: application/json" \
  --cookie "access_token=<JWT_TOKEN>" \
  -d '{"status": "suspended"}'
```

### TypeScript/Fetch

```typescript
// Listar tenants
const response = await fetch('/api/v1/admin/tenants?limit=10&offset=0', {
  method: 'GET',
  credentials: 'include', // Importante para enviar cookies
});

const data = await response.json();
console.log(data.tenants);
console.log(data.pagination);
```

---

## Modelo de Dados

### Tenant

```typescript
interface Tenant {
  id: string;                    // UUID
  slug: string;                  // URL-friendly identifier
  name: string;                  // Nome do estabelecimento
  business_type: BusinessType;   // Tipo de negocio
  cnpj?: string;                 // CNPJ (opcional)
  contact_email: string;         // Email de contato
  phone?: string;                // Telefone (opcional)
  logo_url?: string;             // URL do logo
  settings?: TenantSettings;     // Configuracoes personalizaveis
  subscription_plan: string;     // Plano de assinatura
  billing_type: BillingType;     // Tipo de cobranca
  payment_mode: PaymentMode;     // Modo de pagamento
  default_language: string;      // Idioma padrao (pt-BR)
  supported_languages: string[]; // Idiomas suportados
  status: TenantStatus;          // Status do tenant
  created_at: string;            // Data de criacao (ISO 8601)
  updated_at: string;            // Data de atualizacao (ISO 8601)
}

type BusinessType = 'restaurant' | 'bar' | 'pub' | 'hybrid';
type BillingType = 'per_unit' | 'per_order';
type PaymentMode = 'manual' | 'integrated';
type TenantStatus = 'active' | 'suspended' | 'cancelled' | 'trial';
```

### TenantSettings

```typescript
interface TenantSettings {
  roles: RoleConfig[];
  order_statuses: OrderStatusConfig[];
  theme: ThemeConfig;
  service_fee_enabled: boolean;
  service_fee_percentage: number;
  minimum_consumption_enabled: boolean;
  minimum_consumption_value: number;
  require_customer_photo: boolean;
}

interface RoleConfig {
  system_role: string;      // Identificador interno (nunca muda)
  display_name_pt: string;  // Nome em portugues
  display_name_en: string;  // Nome em ingles
  is_enabled: boolean;      // Se o role esta habilitado
}

interface OrderStatusConfig {
  system_status: string;
  display_name_pt: string;
  display_name_en: string;
  color: string;            // Cor hexadecimal
}

interface ThemeConfig {
  primary_color: string;    // Cor primaria (hex)
  secondary_color: string;  // Cor secundaria (hex)
}
```

---

## Veja Tambem

- [API de Units](./units.md) - Gerenciamento de unidades/filiais
- [API de Users](./users.md) - Gerenciamento de usuarios
- [API de Auth](./auth.md) - Autenticacao e tokens
