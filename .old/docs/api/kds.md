# API de KDS (Kitchen Display System)

## Visao Geral

O KDS gerencia o painel de exibicao para cozinha e bar, mostrando pedidos via Server Functions com polling.

**Autenticacao:** JWT via HttpOnly Cookie (obrigatorio)

**Atualizado:** 07/01/2026

---

## Conceitos

### Destinos

| Destino | Descricao |
|---------|-----------|
| **kitchen** | Painel da cozinha |
| **bar** | Painel do bar |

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

## Server Functions

### get_kds_orders

Lista pedidos ativos para o painel KDS.

```rust
#[server]
pub async fn get_kds_orders(
    destination: Option<String>,
) -> Result<KdsOrdersResponse, ServerFnError>
```

**Parametros:**
| Parametro | Tipo | Descricao |
|-----------|------|-----------|
| destination | Option<String> | "kitchen", "bar" ou None (todos) |

**Response:**
```rust
pub struct KdsOrdersResponse {
    pub orders: Vec<KdsOrderResponse>,
    pub summary: KdsSummary,
}

pub struct KdsOrderResponse {
    pub id: Uuid,
    pub order_number: i32,
    pub status: OrderStatus,
    pub customer_reference: String,
    pub elapsed_minutes: i64,
    pub time_status: TimeStatus,
    pub notes: Option<String>,
    pub items: Vec<KdsOrderItemGroup>,
    pub created_at: DateTime<Utc>,
}

pub struct KdsOrderItemGroup {
    pub menu_item_id: Uuid,
    pub menu_item_name: String,
    pub total_quantity: i32,
    pub color_index: u32,
    pub destination: ItemDestination,
    pub items: Vec<KdsOrderItem>,
}

pub struct KdsOrderItem {
    pub id: Uuid,
    pub quantity: i32,
    pub notes: Option<String>,
    pub status: OrderItemStatus,
}

pub struct KdsSummary {
    pub total_confirmed: i32,
    pub total_preparing: i32,
    pub oldest_minutes: i64,
}
```

**Exemplo de uso:**
```rust
let kds_data = get_kds_orders(Some("kitchen".to_string())).await?;
for order in kds_data.orders {
    println!("{}: {}", order.order_number, order.customer_reference);
}
```

---

### get_expedition_orders

Lista pedidos prontos agrupados por mesa/cliente (para cumim/garcom).

```rust
#[server]
pub async fn get_expedition_orders() -> Result<ExpeditionResponse, ServerFnError>
```

**Response:**
```rust
pub struct ExpeditionResponse {
    pub groups: Vec<ExpeditionGroup>,
    pub total_ready: i32,
}

pub struct ExpeditionGroup {
    pub table_number: Option<i32>,
    pub table_name: Option<String>,
    pub customer_reference: String,
    pub oldest_ready_minutes: i64,
    pub orders: Vec<ExpeditionOrder>,
    pub total_items: i32,
}

pub struct ExpeditionOrder {
    pub id: Uuid,
    pub order_number: i32,
    pub ready_since_minutes: i64,
    pub items_summary: String,
    pub ready_at: DateTime<Utc>,
}
```

---

### update_order_status

Atualiza status de um pedido (suporta reversao).

```rust
#[server]
pub async fn update_order_status(
    order_id: String,
    new_status: String,
    reason: Option<String>,
) -> Result<(), ServerFnError>
```

**Parametros:**
| Parametro | Tipo | Descricao |
|-----------|------|-----------|
| order_id | String | UUID do pedido |
| new_status | String | Novo status |
| reason | Option<String> | Motivo (para reversao) |

**Transicoes Permitidas:**
- `confirmed` -> `preparing` (iniciar preparo)
- `preparing` -> `ready` (marcar pronto)
- `ready` -> `preparing` (reversao - erro acidental)
- `ready` -> `delivered` (marcar entregue)

---

### update_item_status

Atualiza status de um item especifico.

```rust
#[server]
pub async fn update_item_status(
    item_id: String,
    new_status: String,
) -> Result<ItemStatusResponse, ServerFnError>
```

**Response:**
```rust
pub struct ItemStatusResponse {
    pub id: Uuid,
    pub status: OrderItemStatus,
    pub order_id: Uuid,
    pub all_items_ready: bool,
    pub ready_count: i32,
    pub total_count: i32,
}
```

---

### get_kds_config

Retorna configuracao de tempo com fonte (unit ou tenant).

```rust
#[server]
pub async fn get_kds_config() -> Result<KdsConfigResponse, ServerFnError>
```

**Response:**
```rust
pub struct KdsConfigResponse {
    pub warning_minutes: i32,
    pub critical_minutes: i32,
    pub source: ConfigSource,  // Unit ou Tenant
}
```

---

## Polling Pattern

O KDS usa polling (requisicoes periodicas) para manter os dados atualizados:

```rust
#[component]
pub fn KdsKitchenPanel() -> Element {
    let orders = use_signal(Vec::new);
    
    use_effect(move || {
        spawn(async move {
            loop {
                if let Ok(data) = get_kds_orders(Some("kitchen".to_string())).await {
                    orders.set(data.orders);
                }
                // Polling a cada 3 segundos
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        });
    });
    
    rsx! {
        div { class: "grid grid-cols-3 gap-4",
            for order in orders() {
                KdsOrderCard { order }
            }
        }
    }
}
```

### Por que Polling?

| Aspecto | Polling | WebSocket |
|---------|---------|-----------|
| Simplicidade | ✅ Simples | ❌ Complexo |
| Robustez | ✅ Stateless | ❌ Reconexoes |
| Recursos | ⚠️ Mais requests | ✅ Menos requests |
| Latencia | 0-3s | < 100ms |
| Para KDS | ✅ Adequado | Desnecessario |

Para KDS, um intervalo de 3 segundos e mais que suficiente.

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

```rust
const COLOR_PALETTE: [&str; 8] = [
    "#FF6B6B", // 0 - Vermelho
    "#4ECDC4", // 1 - Teal
    "#45B7D1", // 2 - Azul
    "#96CEB4", // 3 - Verde
    "#FFEAA7", // 4 - Amarelo
    "#DDA0DD", // 5 - Lilas
    "#98D8C8", // 6 - Menta
    "#F7DC6F", // 7 - Dourado
];
```

---

## Exemplos de Uso

### Componente KDS Completo

```rust
#[component]
pub fn KdsKitchenPanel() -> Element {
    let orders = use_signal(Vec::new);
    let summary = use_signal(KdsSummary::default);
    let loading = use_signal(|| true);
    let error = use_signal(|| None::<String>);
    
    // Polling
    use_effect(move || {
        spawn(async move {
            loop {
                match get_kds_orders(Some("kitchen".to_string())).await {
                    Ok(data) => {
                        orders.set(data.orders);
                        summary.set(data.summary);
                        error.set(None);
                    }
                    Err(e) => {
                        error.set(Some(e.to_string()));
                    }
                }
                loading.set(false);
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        });
    });
    
    rsx! {
        div { class: "h-screen flex flex-col",
            // Header
            header { class: "bg-gray-800 text-white p-4",
                h1 { "KDS Cozinha" }
                div { class: "flex gap-4 text-sm",
                    span { "Confirmados: {summary().total_confirmed}" }
                    span { "Preparando: {summary().total_preparing}" }
                    span { "Mais antigo: {summary().oldest_minutes}min" }
                }
            }
            
            // Content
            main { class: "flex-1 p-4 overflow-auto",
                if loading() {
                    LoadingSkeleton {}
                } else if let Some(err) = error() {
                    ErrorMessage { message: err }
                } else {
                    div { class: "grid grid-cols-3 gap-4",
                        for order in orders() {
                            KdsOrderCard { 
                                order,
                                on_start_prep: move |id| {
                                    spawn(async move {
                                        let _ = update_order_status(
                                            id, 
                                            "preparing".to_string(),
                                            None
                                        ).await;
                                    });
                                },
                                on_mark_ready: move |id| {
                                    spawn(async move {
                                        let _ = update_order_status(
                                            id, 
                                            "ready".to_string(),
                                            None
                                        ).await;
                                    });
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}
```

### Card de Pedido

```rust
#[component]
fn KdsOrderCard(
    order: KdsOrderResponse,
    on_start_prep: EventHandler<String>,
    on_mark_ready: EventHandler<String>,
) -> Element {
    let time_class = match order.time_status {
        TimeStatus::Ok => "bg-green-100 border-green-500",
        TimeStatus::Warning => "bg-yellow-100 border-yellow-500",
        TimeStatus::Critical => "bg-red-100 border-red-500 animate-pulse",
    };
    
    rsx! {
        div { class: "border-2 rounded-lg p-4 {time_class}",
            // Header
            div { class: "flex justify-between items-center mb-2",
                h3 { class: "font-bold", "#{order.order_number}" }
                span { class: "text-sm", "{order.elapsed_minutes}min" }
            }
            
            // Customer reference
            p { class: "text-gray-600 mb-2", "{order.customer_reference}" }
            
            // Items
            for group in &order.items {
                div { class: "mb-2 pl-2 border-l-4",
                    style: "border-color: {get_color(group.color_index)}",
                    span { class: "font-medium",
                        "{group.total_quantity}x {group.menu_item_name}"
                    }
                    for item in &group.items {
                        if let Some(notes) = &item.notes {
                            p { class: "text-sm text-gray-500 ml-2", "{notes}" }
                        }
                    }
                }
            }
            
            // Actions
            div { class: "mt-4",
                match order.status {
                    OrderStatus::Confirmed => rsx! {
                        button {
                            class: "w-full bg-blue-500 text-white py-2 rounded",
                            onclick: move |_| on_start_prep.call(order.id.to_string()),
                            "INICIAR"
                        }
                    },
                    OrderStatus::Preparing => rsx! {
                        button {
                            class: "w-full bg-green-500 text-white py-2 rounded",
                            onclick: move |_| on_mark_ready.call(order.id.to_string()),
                            "PRONTO"
                        }
                    },
                    _ => rsx! { div {} }
                }
            }
        }
    }
}

fn get_color(index: u32) -> &'static str {
    const COLORS: [&str; 8] = [
        "#FF6B6B", "#4ECDC4", "#45B7D1", "#96CEB4",
        "#FFEAA7", "#DDA0DD", "#98D8C8", "#F7DC6F",
    ];
    COLORS[(index as usize) % COLORS.len()]
}
```

---

## Veja Tambem

- [Arquitetura KDS](../kds-architecture.md) - Documentacao tecnica detalhada
- [PRD - Product Requirements Document](../PRD.md)
- [Fluxos de Sessoes, Comandas e Pedidos](../flows/sessions-tabs-orders.md)
