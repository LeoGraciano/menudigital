# Arquitetura do Sistema KDS (Kitchen Display System)

Este documento descreve a arquitetura, fluxo de dados e decisões de design do sistema KDS para o Menu Digital.

**Atualizado:** 07/01/2026

---

## Visão Geral

O KDS é um sistema de exibição para gerenciamento de pedidos na cozinha e expedição. Ele consiste em:

1. **Painel Cozinha** - Lista de pedidos ativos para preparo
2. **Painel Expedição (Cumim/Garçom)** - Pedidos prontos para entrega
3. **Polling com Server Functions** - Atualizações periódicas
4. **Configuração de Tempo** - Limites configuráveis por unidade/tenant

---

## Arquitetura de Alto Nível

```
┌─────────────────────────────────────────────────────────────────────┐
│                      FRONTEND (Dioxus WASM)                          │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────────┐   │
│  │Painel Cozinha│  │Painel Cumim  │  │   Configurações KDS      │   │
│  └──────────────┘  └──────────────┘  └──────────────────────────┘   │
│         │                 │                      │                   │
│         └────────────────┼──────────────────────┘                   │
│                          │                                           │
│                   Server Functions                                   │
│                   (Polling 3s)                                       │
└─────────────────────────────────────────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────────────┐
│                    BACKEND (Dioxus Fullstack)                        │
│                                                                      │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │                   Server Functions                           │    │
│  │  - get_kds_orders()       - update_item_status()            │    │
│  │  - get_expedition_orders() - get_kds_config()               │    │
│  │  - update_order_status()                                     │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                          │                                           │
│  ┌───────────────────────┼──────────────────────────────────────┐   │
│  │               Order Service / Repository                     │   │
│  │  - find_orders_for_kds()   - get_time_config()               │   │
│  │  - find_expedition_orders() - find_order_items()             │   │
│  └───────────────────────────────────────────────────────────────┘   │
│                          │                                           │
└─────────────────────────────────────────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────────────┐
│                         PostgreSQL 18                                │
│  ┌──────────┐ ┌──────────┐ ┌─────────────┐ ┌─────────────────────┐  │
│  │  orders  │ │order_items│ │    units    │ │      tenants        │  │
│  └──────────┘ └──────────┘ └─────────────┘ └─────────────────────┘  │
└─────────────────────────────────────────────────────────────────────┘
```

---

## Fluxo de Dados

### 1. Carga Inicial + Polling

Quando o painel KDS é aberto, o frontend carrega dados via Server Function e continua fazendo polling:

```rust
#[component]
pub fn KdsPanel() -> Element {
    let orders = use_signal(Vec::new);
    
    // Polling a cada 3 segundos
    use_effect(move || {
        spawn(async move {
            loop {
                if let Ok(data) = get_kds_orders().await {
                    orders.set(data);
                }
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        });
    });
    
    // ... render orders
}
```

### 2. Fluxo de Novo Pedido

```
1. Garçom cria pedido → create_order() Server Function
2. OrderService salva no banco com status "confirmed"
3. Na próxima atualização (polling), painel KDS recebe novo pedido
4. Frontend renderiza o novo pedido na lista
```

### 3. Fluxo de Mudança de Status

```
1. Cozinheiro clica "Pronto" no pedido
2. Frontend chama update_order_status() Server Function
3. Backend atualiza no banco
4. Na próxima atualização (polling), todos os painéis refletem a mudança
```

---

## Server Functions para KDS

### get_kds_orders

Retorna pedidos ativos para um destino (kitchen/bar/expedition):

```rust
#[server]
pub async fn get_kds_orders(
    destination: Option<String>,
) -> Result<Vec<KdsOrderResponse>, ServerFnError> {
    let user = extract_authenticated_user().await?;
    let pool = get_pool();
    
    let orders = OrderRepository::find_for_kds(
        &pool,
        user.tenant_id,
        user.unit_id,
        destination,
    ).await?;
    
    Ok(orders)
}
```

### update_order_status

Atualiza status de um pedido:

```rust
#[server]
pub async fn update_order_status(
    order_id: String,
    new_status: String,
) -> Result<(), ServerFnError> {
    let user = extract_authenticated_user().await?;
    let pool = get_pool();
    
    OrderService::update_status(
        &pool,
        user.tenant_id,
        order_id,
        new_status,
        user.id,
    ).await?;
    
    Ok(())
}
```

### update_item_status

Atualiza status de um item específico:

```rust
#[server]
pub async fn update_item_status(
    item_id: String,
    new_status: String,
) -> Result<(), ServerFnError> {
    let user = extract_authenticated_user().await?;
    let pool = get_pool();
    
    OrderService::update_item_status(
        &pool,
        user.tenant_id,
        item_id,
        new_status,
        user.id,
    ).await?;
    
    Ok(())
}
```

---

## Configuração de Tempo (Cascata)

### Prioridade

```
1. Unit (prioridade máxima) - se definido
2. Tenant (fallback) - padrão
```

### Colunas no Banco

```sql
-- units
kds_warning_minutes INT DEFAULT NULL  -- NULL = herda do tenant
kds_critical_minutes INT DEFAULT NULL

-- tenants  
kds_warning_minutes INT DEFAULT 15   -- Padrão: 15 minutos
kds_critical_minutes INT DEFAULT 25  -- Padrão: 25 minutos
```

### Indicadores de Tempo

| Status | Cor | Condição |
|--------|-----|----------|
| `ok` | Verde | elapsed < warning_minutes |
| `warning` | Amarelo | warning_minutes <= elapsed < critical_minutes |
| `critical` | Vermelho | elapsed >= critical_minutes |

---

## Cores de Itens para Preparo em Lote

### Problema

A cozinha precisa identificar rapidamente itens iguais em diferentes pedidos para preparar em lote (ex: 5 picanhas de 3 pedidos diferentes).

### Solução

Cada `menu_item_id` recebe um `color_index` consistente baseado em hash:

```rust
pub fn calculate_color_index(menu_item_id: Uuid, palette_size: u32) -> u32 {
    let bytes = menu_item_id.as_bytes();
    let hash: u32 = bytes.iter().fold(0u32, |acc, &b| acc.wrapping_add(b as u32));
    hash % palette_size
}
```

### Paleta de Cores

```rust
const COLOR_PALETTE: [&str; 8] = [
    "#FF6B6B", // 0 - Vermelho
    "#4ECDC4", // 1 - Teal
    "#45B7D1", // 2 - Azul
    "#96CEB4", // 3 - Verde
    "#FFEAA7", // 4 - Amarelo
    "#DDA0DD", // 5 - Lilás
    "#98D8C8", // 6 - Menta
    "#F7DC6F", // 7 - Dourado
];
```

---

## Referência do Cliente

### Formato

```
{table_name} ({table_number}) - {customer_name}
ou
Mesa {table_number} - {customer_name}
ou
Mesa {table_number}
ou
Sem mesa - {customer_name}
```

### Implementação

```rust
pub fn format_customer_reference(
    table_number: Option<i32>,
    table_name: Option<&str>,
    customer_name: Option<&str>,
) -> String {
    let table_part = match (table_number, table_name) {
        (Some(num), Some(name)) if !name.is_empty() => format!("{} ({})", name, num),
        (Some(num), _) => format!("Mesa {}", num),
        (None, Some(name)) if !name.is_empty() => name.to_string(),
        _ => "Sem mesa".to_string(),
    };

    match customer_name {
        Some(name) if !name.is_empty() => format!("{} - {}", table_part, name),
        _ => table_part,
    }
}
```

---

## Reversão de Status (Ready → Preparing)

### Justificativa

Cozinheiros podem acidentalmente marcar um pedido como pronto. A reversão permite corrigir sem cancelar e recriar o pedido.

### Regras

1. Qualquer staff pode reverter `ready` → `preparing`
2. A ação é registrada com motivo opcional
3. Timestamp de `ready_at` é limpo ao reverter

### Transições Permitidas

```
pending → confirmed → preparing → ready → delivered
                           ↑         │
                           └─────────┘ (reversão)
```

---

## Estrutura de Response Principal

### KdsOrderResponse

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KdsOrderResponse {
    pub id: Uuid,
    pub order_number: i32,
    pub status: OrderStatus,
    pub customer_reference: String,
    pub elapsed_minutes: i64,
    pub time_status: TimeStatus,  // ok, warning, critical
    pub notes: Option<String>,
    pub items: Vec<KdsOrderItemGroup>,
    pub created_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KdsOrderItemGroup {
    pub menu_item_id: Uuid,
    pub menu_item_name: String,
    pub total_quantity: i32,
    pub color_index: u32,
    pub destination: ItemDestination,
    pub items: Vec<KdsOrderItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KdsOrderItem {
    pub id: Uuid,
    pub quantity: i32,
    pub notes: Option<String>,
    pub status: OrderItemStatus,
}
```

### KdsExpeditionGroup

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KdsExpeditionGroup {
    pub table_number: Option<i32>,
    pub table_name: Option<String>,
    pub customer_reference: String,
    pub orders: Vec<KdsExpeditionOrder>,
    pub oldest_ready_minutes: i64,
    pub total_items: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KdsExpeditionOrder {
    pub id: Uuid,
    pub order_number: i32,
    pub ready_since_minutes: i64,
    pub items_summary: String,
    pub ready_at: DateTime<Utc>,
}
```

---

## Segurança

### Autenticação

Todas as Server Functions requerem usuário autenticado:

```rust
let user = extract_authenticated_user().await?;
```

### Autorização

- Usuários só veem dados da sua `tenant_id`
- Usuários só veem dados da sua `unit_id`
- Roles permitidos: `admin`, `manager`, `staff`

### Multi-Tenant

Todas as queries incluem filtro por `tenant_id`:

```sql
SELECT * FROM orders 
WHERE unit_id = $1 
  AND tenant_id = $2  -- SEMPRE incluir
  AND status IN ('confirmed', 'preparing');
```

---

## Considerações de Performance

### Polling vs WebSocket

O sistema usa **polling** (requisições periódicas) em vez de WebSocket por:

1. **Simplicidade** - Menos código, menos bugs
2. **Robustez** - Não precisa gerenciar reconexões
3. **Stateless** - Cada requisição é independente
4. **Suficiente** - Intervalo de 3s é adequado para KDS

### Queries Otimizadas

1. **Índices**: 
   - `idx_orders_unit_status` em `(unit_id, status)`
   - `idx_order_items_order_id` em `order_id`

2. **Limite**: Máximo de 50 pedidos por requisição

3. **Agregação no Backend**: Agrupamento de itens é feito no Rust, não no SQL

---

## Guia de Integração Frontend

### 1. Componente KDS com Polling

```rust
#[component]
pub fn KdsKitchenPanel() -> Element {
    let orders = use_signal(Vec::new);
    let loading = use_signal(|| true);
    let error = use_signal(|| None::<String>);
    
    // Carga inicial + polling
    use_effect(move || {
        spawn(async move {
            loop {
                match get_kds_orders(Some("kitchen".to_string())).await {
                    Ok(data) => {
                        orders.set(data);
                        error.set(None);
                    }
                    Err(e) => {
                        error.set(Some(e.to_string()));
                    }
                }
                loading.set(false);
                
                // Aguardar 3 segundos antes da próxima requisição
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        });
    });
    
    rsx! {
        div { class: "kds-panel",
            if loading() {
                LoadingSkeleton {}
            } else if let Some(err) = error() {
                ErrorMessage { message: err }
            } else {
                div { class: "grid grid-cols-3 gap-4",
                    for order in orders() {
                        KdsOrderCard { order }
                    }
                }
            }
        }
    }
}
```

### 2. Ações de Status

```rust
async fn handle_mark_ready(order_id: Uuid) {
    if let Err(e) = update_order_status(
        order_id.to_string(),
        "ready".to_string(),
    ).await {
        show_toast_error(e.to_string());
    }
    // A próxima atualização do polling refletirá a mudança
}
```

### 3. Indicador de Tempo

```rust
#[component]
fn TimeIndicator(elapsed: i64, status: TimeStatus) -> Element {
    let (bg_class, text) = match status {
        TimeStatus::Ok => ("bg-green-100 text-green-800", "ok"),
        TimeStatus::Warning => ("bg-yellow-100 text-yellow-800", "atenção"),
        TimeStatus::Critical => ("bg-red-100 text-red-800 animate-pulse", "crítico"),
    };
    
    rsx! {
        span { class: "px-2 py-1 rounded-full text-sm {bg_class}",
            "{elapsed}min"
        }
    }
}
```

---

## Arquivos do Sistema

### Backend

| Arquivo | Descrição |
|---------|-----------|
| `src/server/models/kds.rs` | DTOs de response (KdsOrderResponse, etc.) |
| `src/server/models/order.rs` | Tipos de pedido e status |
| `src/server/repositories/order_repository.rs` | Queries de pedidos |
| `src/server/services/order_service.rs` | Lógica de negócio |
| `src/server/functions/orders.rs` | Server Functions |

### Frontend

| Arquivo | Descrição |
|---------|-----------|
| `src/pages/kds/mod.rs` | Página principal KDS |
| `src/components/kds/order_card.rs` | Card de pedido |
| `src/components/kds/item_list.rs` | Lista de itens |
| `src/stores/kds.rs` | Estado do KDS |

### Documentação

| Arquivo | Descrição |
|---------|-----------|
| `docs/kds-architecture.md` | Este documento |

---

## Próximos Passos (Futuro)

1. **Som/Alertas no Navegador** - Notificações sonoras para novos pedidos
2. **Impressão Automática** - Integração com impressoras térmicas
3. **App Mobile** - Versão mobile do painel KDS
4. **Métricas e Analytics** - Dashboard com tempo médio de preparo
5. **Streaming (SSE)** - Substituir polling por Dioxus Streaming quando necessário
