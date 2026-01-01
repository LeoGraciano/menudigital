# Product Requirements Document (PRD)
# Menu Digital - Sistema Multi-Tenant para Restaurantes e Bares

**Versao:** 3.0
**Data:** 31/12/2024
**Status:** Em Desenvolvimento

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
| **Backend API** | Rust + Axum | 0.8 |
| **Frontend Web** | Dioxus Fullstack | 0.7 |
| **Frontend Mobile** | Dioxus Mobile | 0.7 |
| **Banco de Dados** | PostgreSQL | 16 |
| **Autenticacao** | JWT via HttpOnly Cookies | - |
| **Real-time** | WebSocket | - |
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

### 2.3 Aplicacoes e Renderizacao

| Aplicacao | Plataforma | Renderizacao | Uso |
|-----------|------------|--------------|-----|
| Cardapio Publico | Web | **SSR** | SEO, performance, clientes |
| Backoffice | Web | Server Functions | Funcionarios (garcom, caixa, admin) |
| App Funcionarios | Android/iOS | API REST | Offline-first, mobilidade |
| Integracoes | Externo | API REST | Sistemas terceiros |

### 2.4 Estrutura do Projeto

```
menudigital/
├── Cargo.toml                    # Workspace Rust
├── backend/                      # API REST legada (referencia)
├── shared/                       # Tipos compartilhados
│   └── src/
│       ├── models/               # Enums, DTOs
│       └── websocket/            # Eventos KDS
├── frontend/                     # Dioxus Fullstack
│   └── src/
│       ├── server/               # Server Functions + API REST
│       ├── pages/                # Paginas/Views
│       ├── components/           # Componentes UI
│       └── stores/               # State management
├── _archive/                     # Codigo antigo (consulta)
│   └── frontend-nextjs/
└── docs/
```

### 2.5 Hierarquia Multi-Tenant

```
Platform (Super Admin)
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

---

## 3. Modulos do Sistema

### 3.1 Modulos Backend (Implementados)

| Modulo | Descricao | Status |
|--------|-----------|--------|
| **Tenants** | Gestao de estabelecimentos | OK |
| **Units** | Gestao de unidades/filiais | OK |
| **Users** | Gestao de usuarios e roles | OK |
| **Auth** | Autenticacao JWT | OK |
| **Areas** | Areas do estabelecimento | OK |
| **Tables** | Mesas | OK |
| **Categories** | Categorias do cardapio | OK |
| **Menu Items** | Itens do cardapio | OK |
| **Tags** | Tags para itens | OK |
| **Invites** | Convites para usuarios | OK |
| **Personas** | Customizacao de roles | OK |
| **QR Codes** | Pulseiras/cartoes/QR | OK |
| **Table Sessions** | Sessoes de mesa | OK |
| **Tabs** | Comandas | OK |
| **Orders** | Pedidos | OK |
| **Order Items** | Itens do pedido | OK |
| **KDS** | Kitchen Display System | OK |
| **WebSocket** | Real-time KDS | OK |

### 3.2 Modulos Frontend (A Implementar)

| Modulo | Descricao | Prioridade |
|--------|-----------|------------|
| **Cardapio Publico** | SSR, SEO, cliente | Alta |
| **Painel Garcom** | Mesas, pedidos | Alta |
| **Painel KDS** | Cozinha, bar, expedicao | Alta |
| **Painel Caixa** | Fechamento, pagamento | Alta |
| **Painel Admin** | CRUD, configuracoes | Media |
| **App Mobile** | Android/iOS | Media |
| **Relatorios** | Analytics | Baixa |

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

### 8.2 API REST (Mobile e Integracoes)

#### Auth
| Metodo | Endpoint | Descricao |
|--------|----------|-----------|
| POST | `/api/auth/login` | Login |
| POST | `/api/auth/refresh` | Refresh token |
| POST | `/api/auth/logout` | Logout |

#### QR Codes
| Metodo | Endpoint | Descricao |
|--------|----------|-----------|
| POST | `/api/units/:id/qr-codes` | Criar QR individual |
| POST | `/api/units/:id/qr-codes/batch` | Criar lote de QRs |
| GET | `/api/units/:id/qr-codes` | Listar QR codes |
| POST | `/api/qr-codes/:id/bind` | Vincular a cliente |
| GET | `/api/qr-codes/:hash/lookup` | Buscar por hash |

#### Table Sessions
| Metodo | Endpoint | Descricao |
|--------|----------|-----------|
| POST | `/api/units/:id/tables/:id/sessions` | Abrir sessao |
| GET | `/api/units/:id/tables/:id/sessions/active` | Sessao ativa |
| PATCH | `/api/sessions/:id/status` | Mudar status |
| POST | `/api/sessions/:id/transfer-table` | Transferir mesa |

#### Tabs (Comandas)
| Metodo | Endpoint | Descricao |
|--------|----------|-----------|
| POST | `/api/sessions/:id/tabs` | Criar tab na sessao |
| POST | `/api/units/:id/tabs` | Criar tab standalone |
| GET | `/api/tabs/:id` | Detalhes da tab |
| PATCH | `/api/tabs/:id/status` | Mudar status |
| POST | `/api/tabs/:id/merge` | Absorver outras tabs |

#### Orders
| Metodo | Endpoint | Descricao |
|--------|----------|-----------|
| POST | `/api/tabs/:id/orders` | Criar pedido |
| GET | `/api/orders/:id` | Detalhes do pedido |
| PATCH | `/api/orders/:id/status` | Mudar status |

#### KDS
| Metodo | Endpoint | Descricao |
|--------|----------|-----------|
| GET | `/api/kds/stations/:id/orders` | Pedidos da estacao |
| PATCH | `/api/kds/orders/:id/status` | Atualizar status |
| WS | `/ws/kds?unit_id=X` | Real-time updates |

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

### Backend (CONCLUIDO)
- [x] Fase 1: QR Codes
- [x] Fase 2: Sessions e Tabs
- [x] Fase 3: Orders
- [x] Fase 4: Operacoes Avancadas
- [x] Fase 5: KDS e WebSocket

### Frontend Dioxus (EM ANDAMENTO)
- [ ] Fase 0: Documentacao
- [ ] Fase 1: Reorganizacao do projeto
- [ ] Fase 2: Crate Shared
- [ ] Fase 3: Setup Dioxus Fullstack
- [ ] Fase 4: Autenticacao
- [ ] Fase 5: Cardapio Publico (SSR)
- [ ] Fase 6: Painel Garcom
- [ ] Fase 7: Painel KDS
- [ ] Fase 8: Painel Caixa
- [ ] Fase 9: Painel Admin
- [ ] Fase 10: App Mobile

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

## 12. Veja Tambem

- [Arquitetura do Sistema](./ARCHITECTURE.md)
- [Fluxos de Sessoes, Comandas e Pedidos](./flows/sessions-tabs-orders.md)
- [Arquitetura KDS](./kds-architecture.md)
- [Regras de Desenvolvimento](./DEVELOPMENT_GUIDELINES.md)
- [Status do Projeto](./STATUS.md)
- [API de QR Codes](./api/qr-codes.md)
- [API de Sessions](./api/sessions.md)
- [API de Tabs](./api/tabs.md)
- [API de Orders](./api/orders.md)
- [API de KDS](./api/kds.md)
