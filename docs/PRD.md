# Product Requirements Document (PRD)
# Menu Digital - Sistema Multi-Tenant para Restaurantes e Bares

**Versao:** 3.3
**Data:** 21/03/2026
**Status:** Completo — Backend, Frontend Web, REST API e App Mobile 100% implementados

---

## 1. Visao Geral do Produto

### 1.1 Descricao

O Menu Digital e uma plataforma SaaS multi-tenant para gestao de restaurantes, bares e pubs. O sistema oferece:

- **Cardapio Digital**: Visualizacao e pedidos via QR Code
- **Gestao de Comandas**: Controle de consumo por mesa ou cliente
- **KDS (Kitchen Display System)**: Painel para cozinha e bar
- **Gestao de Mesas**: Mapa interativo e controle de ocupacao
- **Multi-Unidade**: Suporte a redes com varias filiais

### 1.2 Publico-Alvo

| Segmento | Caracteristicas |
|----------|-----------------|
| **Restaurantes** | Mesas fixas, comandas por sessao, conta unica ou dividida |
| **Bares/Pubs** | Comandas individuais por CPF, consumo minimo, cliente movel |
| **Hibridos** | Combinacao de ambos modelos |

### 1.3 Stakeholders

- **Tenant Admin**: Dono/Gestor do estabelecimento
- **Gerente**: Gestao operacional da unidade
- **Garcom**: Atendimento e lancamento de pedidos
- **Cozinha/Bar**: Preparo dos pedidos (KDS)
- **Caixa**: Fechamento e pagamento
- **Cliente**: Visualizacao do cardapio e (opcional) pedidos

---

## 2. Arquitetura do Sistema

### 2.1 Stack Tecnologico

| Camada | Tecnologia | Versao |
|--------|------------|--------|
| **Servidor Fullstack** | Dioxus Fullstack (Rust) | 0.7 |
| **Frontend Web** | Dioxus Web (WASM + SSR) | 0.7 |
| **Frontend Mobile** | Dioxus Mobile | 0.7 (Planejado) |
| **Banco de Dados** | PostgreSQL | 18 |
| **Autenticacao** | JWT via HttpOnly Cookies | - |
| **Real-time** | Server Functions + Polling | - |
| **Infraestrutura** | Docker, Docker Compose | - |

### 2.2 Arquitetura 100% Rust

O sistema utiliza **Rust** em todas as camadas, permitindo:
- Compartilhamento de tipos entre backend e frontend
- Performance maxima em todas as plataformas
- Seguranca de memoria garantida pelo compilador
- Um unico binario para deploy do fullstack

```
┌─────────────────────────────────────────────────────────────────┐
│                        CLIENTES                                  │
├─────────────────┬───────────────────────────────────────────────┤
│  Web Browser    │  App Android / iOS (PLANEJADO)                │
│  (WASM + SSR)   │  (Dioxus Mobile)                              │
└────────┬────────┴───────────────────────────────────────────────┘
         │
         │ Server Functions (type-safe RPC)
         ▼
┌─────────────────────────────────────────────────────────────────┐
│                   DIOXUS FULLSTACK SERVER                        │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    Server Functions                       │   │
│  │              (auth, menu, tables, orders, kds,           │   │
│  │               cashier, admin, health)                    │   │
│  └──────────────────────────────────────────────────────────┘   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                  KDS Real-time                            │   │
│  │           (Broadcast interno + Polling por unit_id)      │   │
│  └──────────────────────────────────────────────────────────┘   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │               Middleware Layer                            │   │
│  │    (Auth, RBAC, Tenant, RateLimit, SecurityHeaders)      │   │
│  └──────────────────────────────────────────────────────────┘   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │           API REST (PLANEJADO para Mobile)               │   │
│  │              (Para apps mobile e integracoes)            │   │
│  └──────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                        PostgreSQL 18                             │
└─────────────────────────────────────────────────────────────────┘
```

### 2.3 Aplicacoes e Renderizacao

| Aplicacao | Plataforma | Renderizacao | Status |
|-----------|------------|--------------|--------|
| Cardapio Publico | Web | **SSR** | OK - SEO, performance |
| Backoffice | Web | Server Functions | OK - Garcom, caixa, admin |
| App Funcionarios | Android/iOS | Dioxus Mobile | PLANEJADO |
| Integracoes | Externo | API REST | PLANEJADO |

### 2.4 Estrutura do Projeto

```
menudigital/
├── Cargo.toml                    # Workspace Rust (5 packages)
├── packages/
│   ├── api/                      # Backend: toda logica server-side
│   │   └── src/
│   │       ├── functions/        # Server Functions RPC (13 modulos, ~300 KB)
│   │       ├── services/         # Business logic (19 servicos)
│   │       ├── repositories/     # Data access (18 repositorios)
│   │       ├── models/           # Entidades de dominio (22 arquivos)
│   │       ├── shared/           # DTOs compartilhados client/server
│   │       └── middleware/       # Auth, RBAC, Tenant, RateLimit
│   ├── ui/                       # Frontend: componentes e paginas
│   │   └── src/
│   │       ├── pages/            # 10 paginas (admin, caixa, kds, garcom…)
│   │       ├── components/       # Componentes reutilizaveis
│   │       ├── stores/           # State management (Dioxus Signals)
│   │       └── hooks/            # Custom hooks
│   ├── web/                      # Entry point web (main.rs + router)
│   ├── mobile/                   # App mobile — PLACEHOLDER (stubs)
│   └── desktop/                  # App desktop — PLACEHOLDER (stubs)
├── migrations/                   # 31 migracoes PostgreSQL (SQLx)
├── fixtures/                     # 14 arquivos SQL de dados de teste
├── scripts/                      # Automacao dev/test/deploy
└── docs/                         # Documentacao (PRD, PLANNING)
```

### 2.5 Hierarquia Multi-Tenant

```
Platform (Staff Admin)
    |
    +-- Tenant (Estabelecimento)
            |
            +-- Unit (Filial/Unidade)
                    |
                    +-- Areas (Salao, Varanda, Balcao)
                    |       |
                    |       +-- Tables (Mesas)
                    |
                    +-- Users (Funcionarios)
                    |
                    +-- Categories (Categorias do Cardapio)
                    |       |
                    |       +-- Menu Items (Itens)
                    |               |
                    |               +-- Tags
                    |               +-- Customizations
                    |
                    +-- QR Codes (Pulseiras/Cartoes/Mesas)
                    |
                    +-- Table Sessions (Sessoes de Mesa)
                    |       |
                    |       +-- Tabs (Comandas)
                    |               |
                    |               +-- Orders (Pedidos)
                    |                       |
                    |                       +-- Order Items
                    |
                    +-- Standalone Tabs (Comandas Avulsas - Bar/Pub)
```

### 2.6 Infraestrutura e Seguranca

O sistema inclui varios componentes de infraestrutura para seguranca, observabilidade e performance:

#### Seguranca

| Componente | Descricao | Status |
|------------|-----------|--------|
| **HTTP-only Cookies** | JWTs em cookies seguros (SameSite, HttpOnly, Secure) | OK |
| **Rate Limiting** | Protecao contra brute-force em login e endpoints criticos | OK |
| **Security Headers** | CSP, X-Frame-Options, HSTS, etc. | OK |
| **Session Tracking** | Revogacao instantanea de sessoes, multi-device logout | OK |
| **RBAC** | Controle de acesso baseado em roles e personas | OK |
| **Tenant Isolation** | Isolamento completo entre tenants no banco | OK |

#### Observabilidade

| Componente | Descricao | Status |
|------------|-----------|--------|
| **Request ID** | UUID v7 em todas as requisicoes para rastreamento | OK |
| **Metricas Prometheus** | Metricas de performance e uso | OK |
| **Logging Estruturado** | Logs em formato estruturado (tracing) | OK |

#### Arquitetura de Eventos

| Componente | Descricao | Status |
|------------|-----------|--------|
| **Domain Events** | Sistema de eventos internos para desacoplamento | OK |
| **KDS Broadcast** | Broadcast interno para atualizacao real-time do KDS | OK |

---

## 3. Modulos do Sistema

### 3.1 Modulos Backend (Implementados)

| Modulo | Descricao | Arquivo principal | Status |
|--------|-----------|-------------------|--------|
| **Tenants** | Gestao de estabelecimentos | `services/tenant_service.rs` | OK |
| **Units** | Gestao de unidades/filiais | `services/unit_service.rs` | OK |
| **Users** | Gestao de usuarios e roles | `services/user_service.rs` | OK |
| **Auth** | Autenticacao JWT via HTTP-only cookies | `services/auth_service.rs` | OK |
| **Areas** | Areas do estabelecimento | `services/area_service.rs` | OK |
| **Tables** | Mesas | `services/table_service.rs` | OK |
| **Categories** | Categorias do cardapio | `services/category_service.rs` | OK |
| **Menu Items** | Itens do cardapio com customizacoes | `services/menu_item_service.rs` | OK |
| **Tags** | Tags para itens | `services/tag_service.rs` | OK |
| **Invites** | Convites para usuarios | `services/invite_service.rs` | OK |
| **Personas** | Customizacao de roles por unidade | `services/persona_service.rs` | OK |
| **QR Codes** | Pulseiras/cartoes/QR (fixed/session/dynamic) | `services/qr_code_service.rs` | OK |
| **Table Sessions** | Sessoes de ocupacao de mesa | `services/table_session_service.rs` | OK |
| **Tabs** | Comandas com merge/split/transfer | `services/tab_service.rs` | OK |
| **Orders** | Pedidos com carrinho | `services/order_service.rs` | OK |
| **KDS** | Kitchen Display System | `functions/kds.rs` | OK |
| **KDS Real-time** | Broadcast SSE por unit_id | `services/kds_service.rs` | OK |
| **Reports** | Relatorios e analytics operacionais | `functions/reports.rs` | OK |
| **Dashboard** | Metricas e estatisticas da unidade | `functions/dashboard.rs` | OK |
| **Print Service** | Geracao de recibos para impressao termica | `services/print_service.rs` | OK |
| **Domain Events** | Sistema de eventos de dominio interno | `events.rs` | OK |

### 3.2 Modulos Frontend (Dioxus)

| Modulo | Descricao | Pagina | Status |
|--------|-----------|--------|--------|
| **Cardapio Publico** | SSR, SEO, modal de detalhes | `pages/public/menu.rs` | OK |
| **Landing Page** | Pagina inicial publica | `pages/public/landing.rs` | OK |
| **Autenticacao** | Login, guards por role | `pages/auth/login.rs` | OK |
| **Painel Garcom** | Mesas, pedidos com carrinho | `pages/tables/mod.rs` | OK |
| **Painel KDS** | Cozinha, bar, expedicao | `pages/kds/mod.rs` | OK |
| **Painel Caixa** | Fechamento, pagamento (2 modos), impressao | `pages/cashier/mod.rs` | OK |
| **Painel Admin** | CRUD categorias, menu, usuarios, settings | `pages/admin/mod.rs` | OK |
| **Dashboard** | Metricas da unidade | `pages/dashboard/mod.rs` | OK |
| **Relatorios** | Analytics operacionais | `pages/reports/mod.rs` | OK |
| **Plataforma** | Admin da plataforma multi-tenant | `pages/platform/mod.rs` | OK |
| **Sistema de UI** | Toast, modal, skeleton, componentes | `components/ui/` | OK |
| **App Mobile** | Android/iOS (Dioxus Mobile) | `packages/mobile/` | PLANEJADO |

---

## 4. Sistema de Comandas e Pedidos

### 4.1 Conceitos Fundamentais

#### Comanda (Tab)

A **comanda** e o registro de consumo de um cliente. Pode ser:

| Tipo | Descricao | Uso |
|------|-----------|-----|
| **session** | Vinculada a uma sessao de mesa | Restaurantes |
| **standalone** | Vinculada a um cliente (CPF) | Bares/Pubs |

#### Sessao de Mesa (Table Session)

A **sessao** representa a ocupacao de uma mesa. Uma sessao pode ter multiplas comandas (quando clientes querem contas separadas).

#### QR Code

O **QR Code** e o identificador fisico que vincula cliente a comanda:

| Tipo | Descricao | Exemplo |
|------|-----------|---------|
| **fixed** | Pulseira/cartao reutilizavel | Pub com pulseiras numeradas |
| **session** | QR fixo da mesa | Restaurante tradicional |
| **dynamic** | Gerado na hora | Pedido online |

### 4.2 Cenarios de Uso

#### Cenario 1: Restaurante com Contas Separadas

```
Mesa 05 - 3 pessoas, cada um paga sua conta

1. Garcom abre TableSession na Mesa 05
2. Cria 3 Tabs (type: session) - Joao, Maria, Pedro
3. Cada pedido vai para a Tab correspondente
4. No fechamento, cada Tab e paga separadamente
5. Quando todas pagas -> TableSession fecha -> Mesa liberada
```

#### Cenario 2: Restaurante com Conta Unica

```
Mesa 08 - Familia com conta unica

1. Garcom abre TableSession na Mesa 08
2. Cria 1 Tab unica
3. Todos pedidos vao para mesma Tab
4. Pedidos registram customer_name (quem pediu)
5. No fechamento, paga Tab unica
```

#### Cenario 3: Bar/Pub com Pulseira

```
Cliente entra no bar e recebe pulseira

1. Recepcao escaneia pulseira #1037 (QR Code pre-cadastrado)
2. Sistema pede CPF do cliente
3. Vincula QR -> Cliente -> Cria Tab standalone
4. Cliente anda pelo bar, pede em qualquer lugar
5. Garcom escaneia pulseira -> lanca pedido na Tab
6. Cliente vai ao caixa -> escaneia pulseira -> paga -> sai
7. Pulseira volta para "ready" (reutilizavel)
```

#### Cenario 4: Hibrido (Pub com Mesas)

```
Grupo em mesa, cada um com sua comanda

1. Grupo senta na Mesa 03
2. Cada pessoa abre Tab standalone com CPF
3. current_table_id = Mesa 03 (localizacao)
4. Se alguem levanta e vai pro balcao:
   - Atualiza current_table_id = NULL
   - Atualiza current_area_id = Balcao
5. Comanda segue o CLIENTE, nao a mesa
```

#### Cenario 5: Cliente Muda de Mesa (Restaurante)

```
Cliente quer trocar de mesa

1. Cliente na Mesa 05 pede para trocar
2. Garcom usa POST /sessions/:id/transfer-table
3. Sistema:
   - Verifica se Mesa 08 esta disponivel
   - Move TableSession para Mesa 08
   - Todas Tabs da sessao acompanham
   - Mesa 05 fica disponivel
   - Registra historico da transferencia
```

#### Cenario 6: Split de Comanda

```
Amigo chega depois e quer conta separada

1. Joao ja tem Tab com pedidos (R$47)
2. Maria chega e quer conta separada
3. POST /tabs/:joao_id/split
   - Cria nova Tab para Maria
4. Opcionalmente, dividir itens ja pedidos:
   POST /tabs/:joao_id/split-item
   - Porcao R$35 -> R$17,50 cada
```

#### Cenario 7: Merge de Comandas

```
Joao quer pagar conta da namorada e filha

1. Mesa com 5 comandas: Joao, Maria, Ana, Pedro, Carlos
2. Joao quer pagar so dele + Maria + Ana
3. POST /tabs/:joao_id/merge
   Body: { source_tab_ids: [maria_id, ana_id] }
4. Sistema:
   - Move itens de Maria e Ana para Tab do Joao
   - Tabs Maria e Ana -> status: merged
   - Pedro e Carlos pagam separado
```

### 4.3 Estados das Entidades

#### Tab Status

| Status | Descricao |
|--------|-----------|
| **open** | Comanda aberta, aceitando pedidos |
| **awaiting_payment** | Fechada, aguardando pagamento |
| **paid** | Paga |
| **cancelled** | Cancelada |
| **merged** | Absorvida por outra comanda |
| **closed_unpaid** | Fechada sem pagamento (gerente) |

#### Order Status

| Status | Descricao |
|--------|-----------|
| **pending** | Pedido criado, aguardando confirmacao |
| **confirmed** | Confirmado, na fila do KDS |
| **preparing** | Em preparo |
| **ready** | Pronto para entrega |
| **delivered** | Entregue ao cliente |
| **cancelled** | Cancelado |

#### QR Code Status

| Status | Descricao |
|--------|-----------|
| **inactive** | Cadastrado mas nao ativado |
| **ready** | Ativado, pronto para vincular |
| **in_use** | Vinculado a uma Tab ativa |
| **lost** | Perdido/extraviado |
| **damaged** | Danificado |
| **retired** | Aposentado/descartado |

---

## 5. Regras de Negocio

### 5.1 Pagamento e Fechamento

| Regra | Descricao |
|-------|-----------|
| Pagamento parcial | NAO permitido - comanda fecha inteira |
| Fechamento sem pagamento | Apenas gerente+, requer senha e motivo |
| Fechamento automatico de sessao | Quando todas comandas forem fechadas |
| Gestao de valores | Feita pelo caixa manualmente |

### 5.2 Permissoes de Transferencia

| Acao | Quem pode |
|------|-----------|
| Transferir itens entre comandas | Admin, Staff, Gerente, Garcom, Caixa |
| Cliente transferir itens | Configuravel por tenant/unit |
| Identificacao para transferencia | QR Code ou CPF |

### 5.3 Taxas e Consumo

| Item | Comportamento |
|------|---------------|
| Taxa de servico | Opcional, por comanda individual |
| Taxa de reserva | Opcional, por comanda individual |
| Consumo minimo | Configuravel por estabelecimento |
| Visualizacao na mesa | Totais agregados SEM detalhes de taxas |

### 5.4 Self-service

| Opcao | Descricao |
|-------|-----------|
| Apenas visualizar | Cliente ve cardapio pelo QR |
| Visualizar + pedir | Cliente faz pedido pelo celular |
| Configuracao | Por tenant E por unit (cada unidade pode ser diferente) |
| Impacto na cobranca | Pedidos pelo cliente podem ter cobranca diferente |

---

## 6. KDS (Kitchen Display System)

### 6.1 Visao Geral

O KDS e o painel de exibicao para cozinha e bar, mostrando pedidos em tempo real.

### 6.2 Configuracoes

| Item | Valor |
|------|-------|
| Agrupamento principal | Por MESA |
| Informacao secundaria | Numero da comanda (para cumim) |
| Prioridade | Por tempo de espera (FIFO) |

### 6.3 Fluxo

1. **Cozinha ve**: "Mesa 05 - 3 pratos" (agrupa por mesa)
2. **Cumim ve**: "Mesa 05, Comanda Joao - File" (sabe pra quem entregar)

### 6.4 Destinos

| Destino | Descricao |
|---------|-----------|
| **kitchen** | Itens para cozinha |
| **bar** | Itens para bar (drinks) |
| **both** | Itens que vao para ambos |

### 6.5 Indicadores de Tempo

| Status | Cor | Descricao |
|--------|-----|-----------|
| **ok** | Verde | Dentro do prazo |
| **warning** | Amarelo | Proximo do limite |
| **critical** | Vermelho | Excedeu o limite |

---

## 7. Impressao

### 7.1 Configuracoes

| Item | Status |
|------|--------|
| Comanda para cliente | Opcional (configuravel) |
| Conta detalhada | Duas visoes (detalhada e simplificada) |
| Cupom fiscal | NAO para MVP (integracao futura) |

### 7.2 Formato

- **Papel**: Termico 80mm (padrao de mercado)
- **Layout**: Cabecalho, itens, totais, rodape
- **Espaco para anotacoes**: Sim

---

## 8. API Endpoints

### 8.1 Comunicacao Web (Server Functions)

O frontend web utiliza **Server Functions** do Dioxus para comunicacao type-safe:

```rust
#[server(GetMenuItems)]
pub async fn get_menu_items(unit_id: String) -> Result<Vec<MenuItem>, ServerFnError>;

#[server(CreateOrder)]
pub async fn create_order(tab_id: String, items: Vec<OrderItem>) -> Result<Order, ServerFnError>;
```

**Modulos de Server Functions implementados:**

| Modulo | Arquivo | Tamanho |
|--------|---------|---------|
| Admin (areas, mesas, menu, usuarios) | `functions/admin.rs` | 83.8 KB |
| Caixa (fechamento, pagamento, merge/split) | `functions/cashier.rs` | 65.3 KB |
| Pedidos | `functions/orders.rs` | 27.5 KB |
| Mesas (garcom) | `functions/tables.rs` | 23.5 KB |
| KDS | `functions/kds.rs` | 17.1 KB |
| Auth | `functions/auth.rs` | 15.3 KB |
| QR Codes | `functions/qr_codes.rs` | 13.2 KB |
| Menu publico | `functions/menu.rs` | 11.6 KB |
| Relatorios | `functions/reports.rs` | 10.3 KB |
| Health | `functions/health.rs` | 9.9 KB |
| Plataforma | `functions/platform.rs` | 6.6 KB |
| Dashboard | `functions/dashboard.rs` | 3.6 KB |

### 8.2 API REST (IMPLEMENTADO - Fase 3)

> **STATUS:** Implementado em `packages/api/src/rest/`. Endpoints autenticados via Bearer token JWT.

**Endpoints implementados:**

| Prefixo | Endpoints | Dependencia |
|---------|-----------|-------------|
| `POST /api/auth/login` | Login mobile, retorna JWT | Fase 2 |
| `POST /api/auth/refresh` | Renovar access token | Fase 2 |
| `POST /api/auth/logout` | Encerrar sessao | Fase 2 |
| `GET  /api/auth/me` | Dados do usuario autenticado | Fase 2 |
| `GET  /api/menu/:unit_slug` | Cardapio publico | — |
| `GET  /api/tables` | Listagem de mesas | — |
| `POST /api/tables/:id/sessions` | Abrir sessao de mesa | — |
| `GET  /api/orders` | Pedidos da sessao/comanda | — |
| `POST /api/orders` | Criar pedido | — |
| `PATCH /api/orders/:id/status` | Atualizar status do pedido | — |
| `GET  /api/kds/orders` | Fila do KDS | Fase 1 |
| `GET  /api/kds/subscribe` | SSE — atualizacoes em tempo real | Fase 1 |
| `GET  /api/dashboard/stats` | Metricas da unidade | — |

**Padrao de autenticacao REST:** `Authorization: Bearer <access_token>` (JWT no header, sem cookies).

---

## 9. Modelo de Dados

### 9.1 Entidades Principais

```
QR_CODE
  - id, tenant_id, unit_id
  - code, qr_hash, type (fixed/session/dynamic)
  - category, batch, status
  - current_tab_id, table_id
  - activated_at, deactivated_at

TABLE_SESSION
  - id, tenant_id, unit_id, table_id
  - original_table_id, session_token
  - status, guests_count
  - started_at, ended_at

TAB
  - id, tenant_id, unit_id
  - session_id (nullable), current_table_id, current_area_id
  - tab_number, qr_code_hash, type (session/standalone)
  - customer_name, customer_phone, customer_document
  - status, merged_into_tab_id
  - closed_unpaid_by, closed_unpaid_reason
  - minimum_consumption, subtotal, discount
  - service_fee, service_fee_pct
  - reservation_fee, include_service_fee, include_reservation_fee
  - total, opened_at, closed_at

ORDER
  - id, tenant_id, unit_id, tab_id
  - order_number, status, destination (kitchen/bar/both)
  - customer_name, attendant_id
  - created_at, confirmed_at, prep_started_at
  - ready_at, delivered_at, cancelled_at
  - cancellation_reason

ORDER_ITEM
  - id, order_id, menu_item_id
  - quantity, unit_price, total_price
  - notes, status, destination
```

### 9.2 Tabelas de Historico

```
SESSION_TABLE_TRANSFER
  - session_id, from_table_id, to_table_id
  - transferred_at, transferred_by, reason

TAB_LOCATION_HISTORY
  - tab_id, table_id, area_id
  - moved_at, moved_by

TAB_ITEM_TRANSFER
  - order_item_id, from_tab_id, to_tab_id
  - quantity, transferred_at, transferred_by, reason

TAB_MERGE_HISTORY
  - source_tab_id, target_tab_id
  - merged_at, merged_by, reason
```

---

## 10. Ordem de Implementacao

### Backend/Server (CONCLUIDO)
- [x] Fase 1: QR Codes
- [x] Fase 2: Sessions e Tabs
- [x] Fase 3: Orders
- [x] Fase 4: Operacoes Avancadas (merge/split/transfer)
- [x] Fase 5: KDS Real-time (polling)
- [x] Fase 6: Caixa (Modo Conferencia + Completo)
- [x] Fase 7: Sistema de Eventos de Dominio
- [x] Fase 8: Relatorios e Dashboard
- [x] Fase 9: Impressao termica (print_service)

### Frontend Dioxus (CONCLUIDO)
- [x] Fase 0-2: Setup, Estrutura, Shared DTOs
- [x] Fase 3: Autenticacao (JWT, Guards por role)
- [x] Fase 4: Cardapio Publico (SSR + SEO)
- [x] Fase 5: Painel Garcom
- [x] Fase 6: Unificacao Backend/Frontend (workspace packages/)
- [x] Fase 7: Painel KDS
- [x] Fase 8: Painel Caixa (2 modos de pagamento)
- [x] Fase 9: Painel Admin (areas, mesas, menu, usuarios)
- [x] Fase 10: Relatorios e Dashboard

### Concluido (ver ROADMAP.md para detalhes)
- [x] Cobertura de testes (order_service, menu_item_service, tab_service, table_session_service, repositorios criticos e secundarios)
- [x] KDS SSE Streaming (broadcast por unit_id)
- [x] Mobile Auth JWT (header Bearer)
- [x] REST API (Axum router — auth, tables, orders, menu, kds, dashboard, notifications, qr)
- [x] App Mobile Android/iOS (Dioxus Mobile — login, mesas, menu, carrinho, pedidos, QR scan)
- [x] Push Notifications FCM (T5.1)
- [x] Offline Cache (T5.2)
- [x] QR Scanner (T5.3)
- [x] Impressao Bluetooth ESC/POS (T5.4)

### Futuro
- [ ] Integracao Fiscal (NFCe/SAT)

---

## 11. Glossario

| Termo | Definicao |
|-------|-----------|
| **Tenant** | Estabelecimento (restaurante, bar, pub) |
| **Unit** | Unidade/filial de um tenant |
| **Tab** | Comanda de consumo |
| **Table Session** | Sessao de ocupacao de uma mesa |
| **KDS** | Kitchen Display System |
| **Cumim** | Funcionario que leva pratos da cozinha as mesas |
| **QR Code** | Identificador fisico (pulseira, cartao, mesa) |
| **SSR** | Server-Side Rendering |
| **Server Function** | RPC type-safe do Dioxus |

---
