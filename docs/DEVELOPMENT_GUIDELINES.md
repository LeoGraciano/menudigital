# Regras de Desenvolvimento - Menu Digital

Este documento define as regras, convencoes e boas praticas para o desenvolvimento do projeto.

---

## IMPORTANTE: Versoes das Tecnologias

**SEMPRE consulte a documentacao das versoes EXATAS listadas abaixo. NAO use informacoes de versoes anteriores.**

### Backend (Rust + Axum) - API RESTful MVC

| Tecnologia | Versao | Documentacao |
|------------|--------|--------------|
| **Rust** | Edition 2024 | https://doc.rust-lang.org/edition-guide/rust-2024/ |
| **Axum** | 0.8 | https://docs.rs/axum/0.8 |
| **SQLx** | 0.8 | https://docs.rs/sqlx/0.8 |
| **Tokio** | 1.48 | https://docs.rs/tokio/1.48 |
| **Serde** | 1.0 | https://docs.rs/serde/1.0 |
| **jsonwebtoken** | 10 | https://docs.rs/jsonwebtoken/10 |
| **validator** | 0.20 | https://docs.rs/validator/0.20 |
| **chrono** | 0.4 | https://docs.rs/chrono/0.4 |
| **uuid** | 1.x | https://docs.rs/uuid/1 |
| **thiserror** | 2.x | https://docs.rs/thiserror/2 |

### Frontend (Next.js + React)

| Tecnologia | Versao | Documentacao |
|------------|--------|--------------|
| **Next.js** | 16.1.1 | https://nextjs.org/docs (App Router) |
| **React** | 19.2.3 | https://react.dev |
| **TypeScript** | 5.x | https://www.typescriptlang.org/docs/ |
| **Tailwind CSS** | 4.x | https://tailwindcss.com/docs |
| **Vitest** | 3.x | https://vitest.dev |

### ATENCAO: Mudancas entre versoes do Next.js

O projeto usa **Next.js 16** que tem diferencas significativas das versoes anteriores:

| Feature | Next.js 14 | Next.js 15 | Next.js 16 |
|---------|------------|------------|------------|
| React | 18 | 19 RC | 19 stable |
| Turbopack | Beta | Stable (dev) | Default |
| `cookies()`, `headers()` | Sync | Async | Async |
| `params`, `searchParams` | Sync | Async | Async |
| Caching | Aggressive | Opt-in | Opt-in |
| `next.config` | .js/.mjs | .ts suporte | .ts nativo |

**NAO use patterns de Next.js 14/15 que foram deprecados ou alterados no 16!**

---

## Arquitetura do Backend

O backend segue o padrao **RESTful API** com arquitetura **MVC adaptada**:

```
┌─────────────────────────────────────────────────────────────┐
│                        CLIENTE                               │
│                    (Next.js Frontend)                        │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼ HTTP/REST
┌─────────────────────────────────────────────────────────────┐
│                         ROUTES                               │
│              (Definicao de endpoints REST)                   │
│         GET /api/v1/qr-codes, POST /api/v1/tabs, etc        │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      CONTROLLERS                             │
│              (Handlers HTTP - View Layer)                    │
│      Recebe Request → Valida → Chama Service → Response     │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                       SERVICES                               │
│              (Logica de Negocio - Controller)                │
│     Regras de negocio, validacoes, orquestracao             │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                     REPOSITORIES                             │
│                (Acesso a Dados - Model)                      │
│         Queries SQL, CRUD, abstrai banco de dados           │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                       MODELS                                 │
│              (Entities, DTOs, Filters)                       │
│     Structs que representam dados do dominio                │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      PostgreSQL                              │
└─────────────────────────────────────────────────────────────┘
```

### Camadas e Responsabilidades

| Camada | Arquivo | Responsabilidade |
|--------|---------|------------------|
| **Routes** | `src/routes/*.rs` | Define endpoints REST, aplica middlewares |
| **Controllers** | `src/controllers/*.rs` | Handlers HTTP, extrai dados do request, retorna response |
| **Services** | `src/services/*.rs` | Logica de negocio, validacoes, regras |
| **Repositories** | `src/repositories/*.rs` | Acesso ao banco, queries SQL |
| **Models** | `src/models/*.rs` | Entities, DTOs, enums, filters |

### Principios REST

| Metodo | Uso | Exemplo |
|--------|-----|---------|
| `GET` | Buscar recurso(s) | `GET /api/v1/qr-codes` |
| `POST` | Criar recurso | `POST /api/v1/qr-codes` |
| `PUT` | Atualizar recurso completo | `PUT /api/v1/qr-codes/:id` |
| `PATCH` | Atualizar parcialmente | `PATCH /api/v1/qr-codes/:id/status` |
| `DELETE` | Remover recurso | `DELETE /api/v1/qr-codes/:id` |

### Codigos de Status HTTP

| Codigo | Significado | Quando usar |
|--------|-------------|-------------|
| `200 OK` | Sucesso | GET, PUT, PATCH, DELETE com retorno |
| `201 Created` | Criado | POST que cria recurso |
| `204 No Content` | Sucesso sem corpo | DELETE sem retorno |
| `400 Bad Request` | Dados invalidos | Validacao falhou |
| `401 Unauthorized` | Nao autenticado | Token ausente/invalido |
| `403 Forbidden` | Sem permissao | Role nao permite acao |
| `404 Not Found` | Nao encontrado | Recurso nao existe |
| `409 Conflict` | Conflito | Recurso ja existe |
| `422 Unprocessable` | Erro de negocio | Regra de negocio violada |
| `500 Internal Error` | Erro servidor | Erro inesperado |

---

## Indice

1. [Fluxo de Trabalho](#1-fluxo-de-trabalho)
2. [Regras de Commit e Branch](#2-regras-de-commit-e-branch)
3. [Rust - Backend](#3-rust---backend)
4. [Next.js - Frontend](#4-nextjs---frontend)
5. [Testes](#5-testes)
6. [Banco de Dados](#6-banco-de-dados)
7. [Documentacao](#7-documentacao)
8. [Code Review](#8-code-review)
9. [MCP (Model Context Protocol)](#9-mcp-model-context-protocol)

---

## 1. Fluxo de Trabalho

### Regra de Ouro: Uma Feature, Uma Branch, Um Commit

Cada modulo/feature deve ser desenvolvido em sua propria branch e comitado antes de iniciar o proximo.

```bash
# Fluxo correto
git checkout -b feat/qr-codes
# ... desenvolve QR Codes ...
git add .
git commit -m "feat(qr-codes): implement QR code management module"
git push origin feat/qr-codes
# Abre PR, merge
git checkout main
git pull

# Proximo modulo
git checkout -b feat/table-sessions
# ... desenvolve Sessions ...
```

### Ordem de Implementacao de Modulos

Para cada novo modulo, seguir esta ordem:

1. **Migration** - Criar tabelas no banco
2. **Model** - Entities, DTOs, Filters
3. **Repository** - Acesso ao banco
4. **Service** - Logica de negocio
5. **Controller** - Handlers HTTP
6. **Routes** - Definicao de endpoints
7. **Testes** - Seguindo TESTING_GUIDELINES.md
8. **Documentacao** - Atualizar docs/api/

### Checklist Antes do Commit

- [ ] Codigo compila sem erros (`cargo build`)
- [ ] Lint passa (`cargo clippy`)
- [ ] Codigo formatado (`cargo fmt`)
- [ ] Testes passam (`cargo test`)
- [ ] Documentacao atualizada
- [ ] Nenhum `TODO` ou `FIXME` pendente critico

---

## 2. Regras de Commit e Branch

### Nomenclatura de Branches

```
feat/<modulo>       # Nova feature
fix/<descricao>     # Correcao de bug
refactor/<area>     # Refatoracao
docs/<assunto>      # Documentacao
test/<modulo>       # Testes
chore/<tarefa>      # Manutencao
```

**Exemplos:**
```
feat/qr-codes
feat/table-sessions
fix/auth-token-expiry
refactor/user-service
docs/api-orders
test/tab-http-tests
chore/update-deps
```

### Formato de Commits (Conventional Commits)

```
<tipo>(<escopo>): <descricao>

[corpo opcional]

[rodape opcional]
```

**Tipos:**
- `feat`: Nova feature
- `fix`: Correcao de bug
- `docs`: Documentacao
- `style`: Formatacao (nao afeta codigo)
- `refactor`: Refatoracao
- `test`: Testes
- `chore`: Manutencao

**Exemplos:**
```
feat(qr-codes): implement batch creation endpoint
fix(auth): handle expired token correctly
docs(api): add tabs endpoint documentation
refactor(user-service): extract validation logic
test(sessions): add multi-tenant isolation tests
```

---

## 3. Rust - Backend

### Convencoes de Nomenclatura

| Elemento | Convencao | Exemplo |
|----------|-----------|---------|
| Structs | PascalCase | `TableSession` |
| Enums | PascalCase | `TabStatus` |
| Funcoes | snake_case | `create_session` |
| Variaveis | snake_case | `tab_number` |
| Constantes | SCREAMING_SNAKE | `MAX_RETRIES` |
| Modulos | snake_case | `table_session` |
| Arquivos | snake_case | `table_session.rs` |

### Estrutura de Arquivos

```
src/
├── models/
│   ├── mod.rs              # Exporta todos os models
│   ├── qr_code.rs          # QrCode, QrCodeUsageLog
│   └── table_session.rs    # TableSession, SessionTableTransfer
├── repositories/
│   ├── mod.rs
│   └── qr_code_repository.rs
├── services/
│   ├── mod.rs
│   └── qr_code_service.rs
├── controllers/
│   ├── mod.rs
│   └── qr_code_controller.rs
└── routes/
    ├── mod.rs
    └── qr_codes.rs
```

### Regras de Codigo Rust

#### 1. Tratamento de Erros

```rust
// CORRETO - Usar Result e propagacao de erros
pub async fn create_tab(&self, input: CreateTabInput) -> Result<Tab, AppError> {
    let tab = self.repository.create(input).await?;
    Ok(tab)
}

// ERRADO - Usar unwrap() em producao
pub async fn create_tab(&self, input: CreateTabInput) -> Tab {
    self.repository.create(input).await.unwrap() // NUNCA fazer isso
}
```

#### 2. Validacao de Input

```rust
// CORRETO - Validar na camada de DTO
#[derive(Deserialize, Validate)]
pub struct CreateTabInput {
    #[validate(length(min = 1, max = 100))]
    pub customer_name: String,
    
    #[validate(custom = "validate_cpf")]
    pub customer_document: Option<String>,
}

// Usar no controller
pub async fn create_tab(
    Json(input): Json<CreateTabInput>,
) -> Result<impl IntoResponse, AppError> {
    input.validate()?;
    // ...
}
```

#### 3. Queries SQL

```rust
// CORRETO - Usar sqlx com parametros tipados
let tab = sqlx::query_as!(
    Tab,
    r#"
    SELECT * FROM tabs
    WHERE id = $1 AND tenant_id = $2
    "#,
    id,
    tenant_id
)
.fetch_optional(&pool)
.await?;

// ERRADO - String interpolation
let query = format!("SELECT * FROM tabs WHERE id = '{}'", id); // SQL INJECTION!
```

#### 4. Isolamento Multi-Tenant

```rust
// CORRETO - Sempre filtrar por tenant_id
pub async fn find_by_id(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Tab>, AppError> {
    sqlx::query_as!(
        Tab,
        "SELECT * FROM tabs WHERE id = $1 AND tenant_id = $2",
        id,
        tenant_id  // SEMPRE incluir tenant_id
    )
    .fetch_optional(&self.pool)
    .await
    .map_err(AppError::from)
}

// ERRADO - Busca sem tenant_id
pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Tab>, AppError> {
    sqlx::query_as!(Tab, "SELECT * FROM tabs WHERE id = $1", id) // VAZAMENTO DE DADOS!
    .fetch_optional(&self.pool)
    .await
    .map_err(AppError::from)
}
```

### Clippy e Formatacao

```bash
# Rodar antes de cada commit
cargo fmt           # Formata codigo
cargo clippy        # Verifica lint

# Configuracao do clippy (em Cargo.toml ou .cargo/config.toml)
[lints.clippy]
unwrap_used = "deny"
expect_used = "warn"
panic = "deny"
```

### Regras de Clippy Obrigatorias

| Regra | Nivel | Motivo |
|-------|-------|--------|
| `unwrap_used` | deny | Pode causar panic |
| `panic` | deny | Nao usar panic em producao |
| `todo` | warn | Indica codigo incompleto |
| `dbg_macro` | deny | Nao deixar debug em producao |
| `print_stdout` | warn | Usar log ao inves de print |

---

## 4. Next.js - Frontend

### Convencoes de Nomenclatura

| Elemento | Convencao | Exemplo |
|----------|-----------|---------|
| Componentes | PascalCase | `OrderCard.tsx` |
| Hooks | camelCase com "use" | `useOrders.ts` |
| Funcoes | camelCase | `fetchOrders` |
| Variaveis | camelCase | `orderList` |
| Constantes | SCREAMING_SNAKE | `API_BASE_URL` |
| CSS Modules | camelCase | `styles.orderCard` |
| Arquivos componentes | PascalCase | `OrderCard.tsx` |
| Arquivos utils | camelCase | `formatDate.ts` |

### Estrutura de Arquivos

```
src/
├── app/
│   ├── (auth)/
│   │   └── login/
│   │       └── page.tsx
│   ├── (dashboard)/
│   │   ├── layout.tsx
│   │   ├── orders/
│   │   │   └── page.tsx
│   │   └── tables/
│   │       └── page.tsx
│   └── kds/
│       ├── kitchen/
│       │   └── page.tsx
│       └── bar/
│           └── page.tsx
├── components/
│   ├── ui/                    # Componentes base (button, input)
│   ├── orders/                # Componentes de pedidos
│   │   ├── OrderCard.tsx
│   │   └── OrderList.tsx
│   └── kds/
│       └── KdsPanel.tsx
├── hooks/
│   ├── useOrders.ts
│   └── useWebSocket.ts
├── lib/
│   ├── api.ts                 # Cliente API
│   └── utils.ts
├── types/
│   └── index.ts               # Tipos TypeScript
└── styles/
    └── globals.css
```

### Regras de Codigo Next.js/React

#### 1. Componentes

```tsx
// CORRETO - Componente funcional com tipos
interface OrderCardProps {
  order: Order;
  onStatusChange: (status: OrderStatus) => void;
}

export function OrderCard({ order, onStatusChange }: OrderCardProps) {
  return (
    <div className="order-card">
      <h3>{order.orderNumber}</h3>
      {/* ... */}
    </div>
  );
}

// ERRADO - any, sem tipos
export function OrderCard({ order, onStatusChange }: any) { // NUNCA usar any
  // ...
}
```

#### 2. Hooks Customizados

```tsx
// CORRETO - Hook com tipos e tratamento de erro
export function useOrders(tabId: string) {
  const [orders, setOrders] = useState<Order[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<Error | null>(null);

  useEffect(() => {
    async function fetchOrders() {
      try {
        setLoading(true);
        const data = await api.getOrders(tabId);
        setOrders(data);
      } catch (err) {
        setError(err instanceof Error ? err : new Error('Unknown error'));
      } finally {
        setLoading(false);
      }
    }
    fetchOrders();
  }, [tabId]);

  return { orders, loading, error };
}
```

#### 3. API Calls

```tsx
// lib/api.ts
const API_BASE = process.env.NEXT_PUBLIC_API_URL;

export async function fetchWithAuth<T>(
  endpoint: string,
  options?: RequestInit
): Promise<T> {
  const response = await fetch(`${API_BASE}${endpoint}`, {
    ...options,
    credentials: 'include', // Importante para cookies HttpOnly
    headers: {
      'Content-Type': 'application/json',
      ...options?.headers,
    },
  });

  if (!response.ok) {
    throw new ApiError(response.status, await response.text());
  }

  return response.json();
}
```

#### 4. Server Components vs Client Components

```tsx
// app/orders/page.tsx - Server Component (padrao)
export default async function OrdersPage() {
  const orders = await fetchOrders(); // Fetch no servidor
  
  return (
    <div>
      <OrderList orders={orders} />
    </div>
  );
}

// components/orders/OrderList.tsx - Client Component
'use client'; // Marcar explicitamente

import { useState } from 'react';

export function OrderList({ orders }: { orders: Order[] }) {
  const [filter, setFilter] = useState('');
  // ...
}
```

### ESLint e Prettier

```json
// .eslintrc.json
{
  "extends": [
    "next/core-web-vitals",
    "plugin:@typescript-eslint/recommended"
  ],
  "rules": {
    "@typescript-eslint/no-explicit-any": "error",
    "@typescript-eslint/no-unused-vars": "error",
    "react-hooks/rules-of-hooks": "error",
    "react-hooks/exhaustive-deps": "warn",
    "no-console": "warn"
  }
}
```

```json
// .prettierrc
{
  "semi": true,
  "singleQuote": true,
  "tabWidth": 2,
  "trailingComma": "es5",
  "printWidth": 100
}
```

### Comandos de Lint

```bash
# Rodar antes de cada commit
npm run lint        # ESLint
npm run format      # Prettier

# Corrigir automaticamente
npm run lint:fix
npm run format:write
```

---

## 5. Testes

### Referencia Principal

Todas as regras de testes estao documentadas em:

**[backend/tests/TESTING_GUIDELINES.md](../backend/tests/TESTING_GUIDELINES.md)**

### Resumo das Regras Obrigatorias

Todo modulo DEVE ter testes que cobrem:

1. **CRUD Completo** - Create, Read, Update, Delete
2. **Isolamento Multi-Tenant** - Tenant A nao acessa dados do Tenant B
3. **Permissoes por Role** - Cada role so faz o que pode
4. **Autenticacao** - Rotas protegidas exigem token valido
5. **Validacao de Input** - Campos invalidos retornam erro
6. **Tratamento de Erros** - 404, 409, etc

### Estrutura de Arquivo de Teste

```rust
//! Testes para [Nome do Recurso]

mod common;
use common::{TestApp, fixtures};

mod crud_tests { /* ... */ }
mod tenant_isolation_tests { /* ... */ }
mod permission_tests { /* ... */ }
mod auth_tests { /* ... */ }
mod validation_tests { /* ... */ }
mod error_tests { /* ... */ }
mod business_rules_tests { /* ... */ }
```

### Comandos de Teste

```bash
# Backend
cargo test                          # Todos os testes
cargo test qr_code_http_tests       # Teste especifico
cargo test -- --nocapture           # Com output

# Frontend
npm test                            # Jest
npm run test:coverage               # Com cobertura
```

---

## 6. Banco de Dados

### Migrations

```bash
# Criar nova migration
sqlx migrate add create_qr_codes

# Rodar migrations
sqlx migrate run

# Reverter ultima migration
sqlx migrate revert
```

### Nomenclatura de Tabelas

| Elemento | Convencao | Exemplo |
|----------|-----------|---------|
| Tabelas | snake_case plural | `qr_codes` |
| Colunas | snake_case | `customer_name` |
| PKs | `id` | `id UUID PRIMARY KEY` |
| FKs | `<tabela>_id` | `tenant_id`, `tab_id` |
| Timestamps | `_at` | `created_at`, `updated_at` |
| Booleans | `is_` ou `has_` | `is_active`, `has_paid` |

### Estrutura de Migration

```sql
-- migrations/YYYYMMDDHHMMSS_create_qr_codes.sql

-- Criar tipo ENUM
CREATE TYPE qr_code_type AS ENUM ('fixed', 'session', 'dynamic');
CREATE TYPE qr_code_status AS ENUM ('inactive', 'ready', 'in_use', 'lost', 'damaged', 'retired');

-- Criar tabela
CREATE TABLE qr_codes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    unit_id UUID NOT NULL REFERENCES units(id),
    code VARCHAR(50) NOT NULL,
    qr_hash VARCHAR(64) NOT NULL,
    type qr_code_type NOT NULL,
    status qr_code_status NOT NULL DEFAULT 'inactive',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    -- Constraints
    CONSTRAINT qr_codes_code_unit_unique UNIQUE (unit_id, code),
    CONSTRAINT qr_codes_qr_hash_unique UNIQUE (qr_hash)
);

-- Indices
CREATE INDEX idx_qr_codes_tenant ON qr_codes(tenant_id);
CREATE INDEX idx_qr_codes_unit ON qr_codes(unit_id);
CREATE INDEX idx_qr_codes_status ON qr_codes(status);

-- Trigger de updated_at
CREATE TRIGGER set_updated_at
    BEFORE UPDATE ON qr_codes
    FOR EACH ROW
    EXECUTE FUNCTION trigger_set_updated_at();
```

---

## 7. Documentacao

### O que Documentar

| Tipo | Onde | Quando |
|------|------|--------|
| API Endpoints | `docs/api/<modulo>.md` | Ao criar/modificar endpoints |
| Fluxos de Negocio | `docs/flows/` | Ao implementar features complexas |
| Arquitetura | `docs/PRD.md` | Ao mudar arquitetura |
| Status | `docs/STATUS.md` | Ao completar modulos |

### Formato de Documentacao de API

```markdown
# API de [Modulo]

## Visao Geral
Descricao breve

## Endpoints

### Criar [Recurso]
\`\`\`
POST /api/v1/[recurso]
\`\`\`

**Permissoes:** `admin`, `manager`

**Request Body:**
\`\`\`json
{
  "campo": "valor"
}
\`\`\`

**Response (201 Created):**
\`\`\`json
{
  "id": "...",
  "campo": "valor"
}
\`\`\`

**Erros:**
- `400 Bad Request`: Dados invalidos
- `409 Conflict`: Ja existe
```

---

## 8. Code Review

### Checklist de Review

#### Backend (Rust)
- [ ] Codigo compila sem warnings (`cargo clippy`)
- [ ] Formatacao correta (`cargo fmt`)
- [ ] Testes passam e cobrem o necessario
- [ ] Sem `unwrap()` ou `panic!()` em producao
- [ ] Queries SQL usam parametros (sem interpolacao)
- [ ] Todas as rotas filtram por `tenant_id`
- [ ] Validacao de input presente
- [ ] Tratamento de erros adequado
- [ ] Documentacao atualizada

#### Frontend (Next.js)
- [ ] Sem erros de lint (`npm run lint`)
- [ ] Formatacao correta (`npm run format`)
- [ ] Sem uso de `any`
- [ ] Componentes tipados corretamente
- [ ] Hooks seguem as regras do React
- [ ] Tratamento de loading/error states
- [ ] Acessibilidade basica (alt, aria)

### Regras de Merge

1. **Aprovacao obrigatoria** - Pelo menos 1 aprovacao
2. **CI deve passar** - Build, lint, testes
3. **Sem conflitos** - Resolver antes do merge
4. **Squash commits** - 1 commit por feature

---

## Resumo dos Comandos

### Backend (Rust)

```bash
# Desenvolvimento
cargo build                 # Compilar
cargo run                   # Rodar
cargo watch -x run          # Rodar com hot reload

# Qualidade
cargo fmt                   # Formatar
cargo clippy                # Lint
cargo test                  # Testes

# Banco de dados
sqlx migrate add <nome>     # Nova migration
sqlx migrate run            # Rodar migrations
```

### Frontend (Next.js)

```bash
# Desenvolvimento
npm run dev                 # Rodar dev server

# Qualidade
npm run lint                # ESLint
npm run format              # Prettier
npm test                    # Jest

# Build
npm run build               # Build producao
```

### Git

```bash
# Novo modulo
git checkout -b feat/<modulo>
# ... desenvolve ...
cargo fmt && cargo clippy && cargo test
git add .
git commit -m "feat(<modulo>): <descricao>"
git push origin feat/<modulo>
```

---

## 9. MCP (Model Context Protocol)

O projeto utiliza MCP servers para auxiliar no desenvolvimento com Claude Code.

### Configuracao

O arquivo `.mcp.json` na raiz do projeto configura os servidores MCP disponiveis:

```json
{
  "mcpServers": {
    "shadcn": {
      "command": "npx",
      "args": ["shadcn@latest", "mcp"]
    },
    "next-devtools": {
      "command": "npx",
      "args": ["-y", "next-devtools-mcp@latest"]
    },
    "postgres": {
      "command": "uvx",
      "args": ["postgres-mcp", "--access-mode=unrestricted"],
      "env": {
        "DATABASE_URI": "postgresql://menudigital:menudigital@localhost:5432/menudigital_dev"
      }
    },
    "rust-docs": {
      "command": "npx",
      "args": ["-y", "docs-rs-mcp"]
    }
  }
}
```

### Servidores Disponiveis

| Servidor | Uso | Exemplos |
|----------|-----|----------|
| **shadcn** | Componentes UI para Next.js | Buscar, instalar e usar componentes shadcn/ui |
| **next-devtools** | Ferramentas Next.js | Docs, erros, diagnosticos do dev server |
| **postgres** | Acesso ao banco de dados | Queries, schema, dados de desenvolvimento |
| **rust-docs** | Documentacao de crates Rust | Buscar docs de axum, sqlx, tokio, etc |

### Uso no Claude Code

O Claude Code pode usar esses MCPs automaticamente para:

1. **Buscar documentacao** - Consultar docs de crates Rust ou Next.js
2. **Verificar schema do banco** - Consultar estrutura de tabelas
3. **Instalar componentes** - Adicionar componentes shadcn/ui
4. **Diagnosticar erros** - Verificar erros do Next.js dev server

### Requisitos

- **Node.js 18+** para shadcn, next-devtools e rust-docs
- **Python + uvx** para postgres-mcp
- **Docker** para o banco PostgreSQL

---

## Links Uteis

- [PRD - Product Requirements Document](./PRD.md)
- [Fluxos de Sessoes e Comandas](./flows/sessions-tabs-orders.md)
- [Regras de Testes](../backend/tests/TESTING_GUIDELINES.md)
- [Status do Projeto](./STATUS.md)
