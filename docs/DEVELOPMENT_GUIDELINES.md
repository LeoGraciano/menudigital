# Regras de Desenvolvimento - Menu Digital

Este documento define as regras, convencoes e boas praticas para o desenvolvimento do projeto.

---

## IMPORTANTE: Versoes das Tecnologias

**SEMPRE consulte a documentacao das versoes EXATAS listadas abaixo. NAO use informacoes de versoes anteriores.**

### Backend e Frontend (100% Rust)

| Tecnologia | Versao | Documentacao |
|------------|--------|--------------|
| **Rust** | Edition 2024 (Docker: `rust:1.92-alpine` ou mais recente) | https://doc.rust-lang.org/edition-guide/rust-2024/ |
| **Dioxus** | 0.7 | https://dioxuslabs.com/learn/0.7/ |
| **Axum** | 0.8 | https://docs.rs/axum/0.8 |
| **SQLx** | 0.8 | https://docs.rs/sqlx/0.8 |
| **Tokio** | 1.48 | https://docs.rs/tokio/1.48 |
| **Serde** | 1.0 | https://docs.rs/serde/1.0 |
| **jsonwebtoken** | 10 | https://docs.rs/jsonwebtoken/10 |
| **validator** | 0.20 | https://docs.rs/validator/0.20 |
| **chrono** | 0.4 | https://docs.rs/chrono/0.4 |
| **uuid** | 1.x | https://docs.rs/uuid/1 |
| **thiserror** | 2.x | https://docs.rs/thiserror/2 |

### Styling

| Tecnologia | Versao | Documentacao |
|------------|--------|--------------|
| **Tailwind CSS** | 4.x | https://tailwindcss.com/docs |

---

## Arquitetura do Sistema

O sistema utiliza **Dioxus 0.7 Fullstack** com backend integrado:

```
┌─────────────────────────────────────────────────────────────────┐
│                        CLIENTES                                  │
├─────────────────┬─────────────────┬─────────────────────────────┤
│  Web Browser    │  App Android    │  App iOS                    │
│  (WASM + SSR)   │  (Dioxus)       │  (Dioxus)                   │
└────────┬────────┴────────┬────────┴────────┬────────────────────┘
         │                 │                 │
         │ Server          │ API REST        │ API REST
         │ Functions       │                 │
         ▼                 ▼                 ▼
┌─────────────────────────────────────────────────────────────────┐
│                   DIOXUS FULLSTACK                               │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    Server Functions                       │   │
│  │              (RPC type-safe para Web)                    │   │
│  └──────────────────────────────────────────────────────────┘   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                      API REST                             │   │
│  │              (Para apps mobile e integracoes)            │   │
│  └──────────────────────────────────────────────────────────┘   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                     WebSocket                             │   │
│  │              (KDS real-time por unit_id)                 │   │
│  └──────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                        PostgreSQL                                │
└─────────────────────────────────────────────────────────────────┘
```

### Camadas e Responsabilidades

| Camada | Localizacao | Responsabilidade |
|--------|-------------|------------------|
| **Pages** | `frontend/src/pages/` | Paginas e views |
| **Components** | `frontend/src/components/` | Componentes reutilizaveis |
| **Server Functions** | `frontend/src/server/functions/` | RPC type-safe para web |
| **API REST** | `frontend/src/server/api/` | Endpoints para mobile |
| **Stores** | `frontend/src/stores/` | State management (signals) |
| **Shared** | `shared/src/` | Tipos compartilhados |

### Principios REST (API para Mobile)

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
4. [Dioxus - Frontend](#4-dioxus---frontend)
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
2. **Model** - Entities, DTOs, Filters (em `shared/`)
3. **Repository** - Acesso ao banco
4. **Service** - Logica de negocio
5. **Server Function** - RPC para web
6. **API REST** - Endpoint para mobile
7. **Components** - UI components
8. **Page** - View/pagina
9. **Testes** - Seguindo TESTING_GUIDELINES.md
10. **Documentacao** - Atualizar docs/api/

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

### Estrutura de Arquivos (Backend Legado)

```
backend/src/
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
```

### Clippy e Formatacao

```bash
# Rodar antes de cada commit
cargo fmt           # Formata codigo
cargo clippy        # Verifica lint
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

## 4. Dioxus - Frontend

### Estrutura de Arquivos

```
frontend/
├── Cargo.toml
├── Dioxus.toml
├── assets/
│   ├── tailwind.css
│   └── images/
└── src/
    ├── main.rs               # Entry point
    ├── app.rs                # App component
    ├── router.rs             # Rotas tipadas
    ├── server/               # Server-side
    │   ├── mod.rs
    │   ├── functions/        # Server Functions (RPC)
    │   │   ├── mod.rs
    │   │   ├── auth.rs
    │   │   ├── menu.rs
    │   │   ├── orders.rs
    │   │   └── kds.rs
    │   └── api/              # Endpoints REST
    │       ├── mod.rs
    │       └── routes.rs
    ├── stores/               # State management
    │   ├── mod.rs
    │   ├── auth.rs
    │   ├── menu.rs
    │   └── kds.rs
    ├── hooks/                # Custom hooks
    │   ├── mod.rs
    │   └── use_auth.rs
    ├── components/           # Componentes UI
    │   ├── mod.rs
    │   ├── layout/
    │   ├── ui/
    │   ├── menu/
    │   └── kds/
    └── pages/                # Paginas
        ├── mod.rs
        ├── public/           # SSR
        ├── auth/
        ├── dashboard/
        └── admin/
```

### Convencoes de Nomenclatura

| Elemento | Convencao | Exemplo |
|----------|-----------|---------|
| Components | snake_case | `order_card.rs` |
| Pages | snake_case | `public_menu.rs` |
| Hooks | snake_case com "use_" | `use_auth.rs` |
| Stores | snake_case | `auth_store.rs` |
| Server Functions | PascalCase | `#[server(GetMenuItems)]` |

### RSX (Sintaxe de UI)

```rust
// Componente basico
#[component]
pub fn OrderCard(order: OrderResponse) -> Element {
    rsx! {
        div { class: "p-4 rounded-lg border",
            h3 { class: "font-bold", "#{order.order_number}" }
            p { "{order.customer_name}" }
        }
    }
}
```

### Server Functions

```rust
// Server Function com acesso ao banco
#[server(GetMenuItems)]
pub async fn get_menu_items(unit_id: String) -> Result<Vec<MenuItemResponse>, ServerFnError> {
    let pool = get_pool().await?;
    let items = sqlx::query_as!(
        MenuItemResponse,
        "SELECT * FROM menu_items WHERE unit_id = $1 AND is_available = true",
        Uuid::parse_str(&unit_id)?
    )
    .fetch_all(&pool)
    .await?;
    
    Ok(items)
}

// Uso no componente
#[component]
pub fn MenuPage(unit_id: String) -> Element {
    let menu = use_server_future(move || {
        let id = unit_id.clone();
        async move { get_menu_items(id).await }
    })?;
    
    match menu.value().read().as_ref() {
        Some(Ok(items)) => rsx! {
            for item in items {
                MenuItemCard { item: item.clone() }
            }
        },
        Some(Err(e)) => rsx! { p { "Erro: {e}" } },
        None => rsx! { LoadingSkeleton {} },
    }
}
```

### State Management (Signals)

```rust
// Store com signals
#[derive(Clone, Default)]
pub struct AuthState {
    pub user: Option<UserResponse>,
    pub is_loading: bool,
}

// Provider
pub fn use_auth_provider() {
    use_context_provider(|| Signal::new(AuthState::default()));
}

// Consumer
pub fn use_auth() -> Signal<AuthState> {
    use_context::<Signal<AuthState>>()
}

// Uso
#[component]
pub fn Header() -> Element {
    let auth = use_auth();
    
    rsx! {
        if let Some(user) = &auth.read().user {
            span { "Ola, {user.name}" }
        }
    }
}
```

### Router Tipado

```rust
#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    // Publico (SSR)
    #[route("/menu/:tenant_slug")]
    PublicMenu { tenant_slug: String },
    
    // Auth
    #[route("/login")]
    Login {},
    
    // Dashboard (autenticado)
    #[layout(AuthenticatedLayout)]
        #[route("/")]
        Dashboard {},
        
        #[route("/tables")]
        Tables {},
        
        #[route("/kds")]
        KdsPanel {},
        
        #[nest("/admin")]
            #[route("/menu")]
            AdminMenu {},
        #[end_nest]
    #[end_layout]
    
    #[route("/:..route")]
    NotFound { route: Vec<String> },
}
```

### Componentes Mobile-First

```rust
// Touch targets minimo 44px
#[component]
pub fn Button(
    label: String,
    onclick: EventHandler<MouseEvent>,
    #[props(default = "primary")] variant: &'static str,
) -> Element {
    let class = match variant {
        "primary" => "bg-blue-500 text-white",
        "secondary" => "bg-gray-200 text-gray-800",
        _ => "bg-gray-100",
    };
    
    rsx! {
        button {
            class: "min-h-[44px] min-w-[44px] px-4 py-2 rounded-lg {class}",
            onclick: move |e| onclick.call(e),
            "{label}"
        }
    }
}
```

### Comandos Dioxus CLI

```bash
# Desenvolvimento
dx serve                        # Web fullstack
dx serve --platform android     # Android
dx serve --platform ios         # iOS

# Build
dx build --release              # Web
dx bundle --platform android    # APK
dx bundle --platform ios        # IPA

# Formatacao
cargo fmt                       # Formata codigo
cargo clippy                    # Lint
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
# Todos os testes
cargo test

# Teste especifico
cargo test qr_code_http_tests

# Com output
cargo test -- --nocapture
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
| Arquitetura | `docs/ARCHITECTURE.md` | Ao mudar arquitetura |
| Status | `docs/STATUS.md` | Ao completar modulos |

### Formato de Documentacao de API

```markdown
# API de [Modulo]

## Visao Geral
Descricao breve

## Server Functions (Web)
\`\`\`rust
#[server(GetItems)]
pub async fn get_items(unit_id: String) -> Result<Vec<Item>, ServerFnError>;
\`\`\`

## Endpoints REST (Mobile)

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

#### Rust (Backend e Frontend)
- [ ] Codigo compila sem warnings (`cargo clippy`)
- [ ] Formatacao correta (`cargo fmt`)
- [ ] Testes passam e cobrem o necessario
- [ ] Sem `unwrap()` ou `panic!()` em producao
- [ ] Queries SQL usam parametros (sem interpolacao)
- [ ] Todas as rotas filtram por `tenant_id`
- [ ] Validacao de input presente
- [ ] Tratamento de erros adequado
- [ ] Documentacao atualizada

#### Dioxus (Frontend)
- [ ] Componentes usam props tipados
- [ ] Server Functions tratam erros
- [ ] Signals usados corretamente
- [ ] Touch targets >= 44px
- [ ] Loading states implementados
- [ ] SSR funcionando para paginas publicas

### Regras de Merge

1. **Aprovacao obrigatoria** - Pelo menos 1 aprovacao
2. **CI deve passar** - Build, lint, testes
3. **Sem conflitos** - Resolver antes do merge
4. **Squash commits** - 1 commit por feature

---

## Resumo dos Comandos

### Desenvolvimento

```bash
# Frontend Dioxus
dx serve                        # Web fullstack
dx serve --platform android     # Android
dx serve --platform ios         # iOS

# Build
dx build --release              # Web
dx bundle --platform android    # APK
dx bundle --platform ios        # IPA
```

### Qualidade

```bash
cargo fmt                       # Formatar
cargo clippy                    # Lint
cargo test                      # Testes
```

### Banco de Dados

```bash
sqlx migrate add <nome>         # Nova migration
sqlx migrate run                # Rodar migrations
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
| **postgres** | Acesso ao banco de dados | Queries, schema, dados de desenvolvimento |
| **rust-docs** | Documentacao de crates Rust | Buscar docs de dioxus, axum, sqlx, etc |

### Uso no Claude Code

O Claude Code pode usar esses MCPs automaticamente para:

1. **Buscar documentacao** - Consultar docs de crates Rust
2. **Verificar schema do banco** - Consultar estrutura de tabelas
3. **Testar queries** - Executar queries no banco de desenvolvimento

### Requisitos

- **Node.js 18+** para rust-docs
- **Python + uvx** para postgres-mcp
- **Docker** para o banco PostgreSQL

---

## Links Uteis

- [PRD - Product Requirements Document](./PRD.md)
- [Arquitetura do Sistema](./ARCHITECTURE.md)
- [Fluxos de Sessoes e Comandas](./flows/sessions-tabs-orders.md)
- [Regras de Testes](../backend/tests/TESTING_GUIDELINES.md)
- [Status do Projeto](./STATUS.md)
- [Dioxus Documentation](https://dioxuslabs.com/learn/0.7/)
