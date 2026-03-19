# Arquitetura do Sistema Caixa (Cashier)

**Versão:** 1.0  
**Data:** 08/01/2026  
**Status:** Fase 2 Completa (Modo Conferência + Modo Completo)

---

## 1. Visão Geral

O módulo Caixa é responsável pelo fechamento de comandas e processamento de pagamentos no Menu Digital. Ele suporta dois modos de operação configuráveis por unidade.

```
┌─────────────────────────────────────────────────────────────────────┐
│                         MÓDULO CAIXA                                 │
├─────────────────────────────────────────────────────────────────────┤
│                                                                      │
│   ┌─────────────────────┐    ┌─────────────────────┐                │
│   │  MODO CONFERÊNCIA   │    │   MODO COMPLETO     │                │
│   │  (confirmation)     │    │   (full)            │                │
│   │                     │    │                     │                │
│   │  • PDV externo      │    │  • Processa interno │                │
│   │  • 1 clique fechar  │    │  • Múltiplos métodos│                │
│   │  • Sem detalhes     │    │  • Cálculo troco    │                │
│   │  • Reabrir 30min    │    │  • Parcelamento     │                │
│   └─────────────────────┘    └─────────────────────┘                │
│                                                                      │
│   ┌───────────────────────────────────────────────────────────┐     │
│   │                     FUNCIONALIDADES                        │     │
│   │  • Listar comandas por status                              │     │
│   │  • Visualizar detalhes/itens                               │     │
│   │  • Ajustar taxas e descontos                               │     │
│   │  • Processar pagamentos                                    │     │
│   │  • Cancelar/estornar pagamentos                            │     │
│   │  • Fechar sem pagamento (cortesia)                         │     │
│   │  • Fechamento automático de sessão/mesa                    │     │
│   └───────────────────────────────────────────────────────────┘     │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
```

---

## 2. Modos de Operação

### 2.1 Modo Conferência (`confirmation`)

**Uso:** Estabelecimentos que já possuem PDV/maquininha externa.

```
┌─────────────────────────────────────────────────────────────────┐
│                    FLUXO MODO CONFERÊNCIA                        │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  1. Operador seleciona comanda                                  │
│  2. Revisa itens e total (CONFERÊNCIA)                          │
│  3. Cliente paga NO SISTEMA EXTERNO                             │
│  4. Operador clica "Confirmar Pagamento Externo"                │
│  5. Opcionalmente informa método (para estatística)             │
│  6. Sistema marca tab como paga                                 │
│  7. Fecha sessão e libera mesa automaticamente                  │
│                                                                  │
│  📊 Relatórios: quantidade de fechamentos, tempo permanência    │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

**Características:**
- Pagamento processado externamente
- Apenas confirmação no sistema
- Permite reabrir comanda até 30 minutos após fechamento
- Registro simplificado (sem detalhes de pagamento)

### 2.2 Modo Completo (`full`)

**Uso:** Estabelecimentos que usam o sistema como PDV principal.

```
┌─────────────────────────────────────────────────────────────────┐
│                      FLUXO MODO COMPLETO                         │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  1. Operador seleciona comanda                                  │
│  2. Ajusta taxas/descontos se necessário                        │
│  3. Seleciona forma de pagamento                                │
│  4. Informa valor recebido (dinheiro: calcula troco)            │
│  5. Sistema registra pagamento detalhado                        │
│  6. Se total pago: fecha comanda                                │
│  7. Fecha sessão e libera mesa automaticamente                  │
│                                                                  │
│  📊 Relatórios: vendas por método, ticket médio, etc.           │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

**Características:**
- Múltiplas formas de pagamento (PIX, Crédito, Débito, Dinheiro, Voucher)
- Suporte a parcelamento (1-12x)
- Cálculo automático de troco
- Pagamentos parciais (split)
- Registro completo com auditoria

---

## 3. Arquitetura de Alto Nível

```
┌─────────────────────────────────────────────────────────────────────┐
│                            FRONTEND                                  │
│                                                                      │
│   ┌──────────────────┐  ┌──────────────────┐  ┌──────────────────┐  │
│   │   CashierPage    │  │  PaymentModal    │  │ ConfirmationModal│  │
│   │   (Lista tabs)   │  │  (Modo Completo) │  │ (Modo Conferência│  │
│   └────────┬─────────┘  └────────┬─────────┘  └────────┬─────────┘  │
│            │                     │                     │            │
└────────────┼─────────────────────┼─────────────────────┼────────────┘
             │                     │                     │
             ▼                     ▼                     ▼
┌─────────────────────────────────────────────────────────────────────┐
│                        SERVER FUNCTIONS                              │
│                                                                      │
│   ┌─────────────────────────────────────────────────────────────┐   │
│   │                    cashier.rs                                │   │
│   │                                                              │   │
│   │  get_cashier_tabs()          - Lista comandas por status    │   │
│   │  get_cashier_tab_details()   - Detalhes com itens           │   │
│   │  confirm_external_payment()  - Confirma pagamento externo   │   │
│   │  reopen_tab()                - Reabre comanda (30 min)      │   │
│   │  request_payment()           - Solicita conta               │   │
│   │  update_tab_fees()           - Ajusta taxas/descontos       │   │
│   │  process_payment()           - Processa pagamento interno   │   │
│   │  get_tab_payments()          - Lista pagamentos da tab      │   │
│   │  cancel_payment()            - Cancela pagamento            │   │
│   │  close_tab_unpaid()          - Fecha sem pagamento          │   │
│   │                                                              │   │
│   └─────────────────────────────────────────────────────────────┘   │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
             │
             ▼
┌─────────────────────────────────────────────────────────────────────┐
│                          DATABASE                                    │
│                                                                      │
│   ┌──────────────┐  ┌──────────────┐  ┌──────────────┐              │
│   │     tabs     │  │   payments   │  │    units     │              │
│   │              │  │              │  │              │              │
│   │  status      │  │  amount      │  │ cashier_mode │              │
│   │  subtotal    │  │  method      │  │ settings     │              │
│   │  total       │  │  status      │  │              │              │
│   │  paid_at     │  │  installments│  │              │              │
│   └──────────────┘  └──────────────┘  └──────────────┘              │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
```

---

## 4. Modelos de Dados

### 4.1 PaymentMethod (Enum)

```rust
pub enum PaymentMethod {
    Cash,      // Dinheiro
    Pix,       // PIX
    Credit,    // Cartão de Crédito
    Debit,     // Cartão de Débito
    Voucher,   // Vale Refeição/Alimentação
    Courtesy,  // Cortesia
    Other,     // Outro
}
```

### 4.2 PaymentStatus (Enum)

```rust
pub enum PaymentStatus {
    Pending,    // Aguardando confirmação
    Approved,   // Aprovado
    Rejected,   // Rejeitado
    Refunded,   // Estornado
    Cancelled,  // Cancelado
}
```

### 4.3 Payment (Tabela)

| Campo | Tipo | Descrição |
|-------|------|-----------|
| id | UUID | Identificador único |
| tenant_id | UUID | Isolamento multi-tenant |
| unit_id | UUID | Unidade do estabelecimento |
| tab_id | UUID | Comanda associada |
| amount | DECIMAL(10,2) | Valor do pagamento |
| method | VARCHAR | Método de pagamento |
| status | VARCHAR | Status do pagamento |
| change_amount | DECIMAL(10,2) | Troco (para dinheiro) |
| installments | INT | Parcelas (para crédito) |
| card_brand | VARCHAR | Bandeira do cartão |
| operator_id | UUID | Operador que processou |
| is_external_confirmation | BOOL | Flag modo conferência |
| notes | TEXT | Observações |
| created_at | TIMESTAMP | Data de criação |
| updated_at | TIMESTAMP | Data de atualização |

---

## 5. Server Functions

### 5.1 Funções de Consulta

| Função | Descrição | Modo |
|--------|-----------|------|
| `get_cashier_tabs` | Lista comandas por status com contagem | Ambos |
| `get_cashier_tab_details` | Detalhes da comanda com itens | Ambos |
| `get_tab_payments` | Lista pagamentos de uma comanda | Completo |

### 5.2 Funções de Ação (Modo Conferência)

| Função | Descrição |
|--------|-----------|
| `confirm_external_payment` | Confirma pagamento feito externamente |
| `reopen_tab` | Reabre comanda (até 30 min após fechamento) |
| `request_payment` | Muda status para awaiting_payment |

### 5.3 Funções de Ação (Modo Completo)

| Função | Descrição |
|--------|-----------|
| `update_tab_fees` | Ajusta taxa de serviço e desconto |
| `process_payment` | Processa pagamento interno |
| `cancel_payment` | Cancela um pagamento aprovado |
| `close_tab_unpaid` | Fecha comanda sem pagamento (cortesia) |

---

## 6. Regras de Negócio

### 6.1 Validações de Segurança

```
✅ Multi-tenant: Todas operações filtram por tenant_id
✅ Transações atômicas: Operações financeiras usam BEGIN...COMMIT
✅ Locks pessimistas: SELECT FOR UPDATE previne race conditions
✅ Auditoria: Todas operações são logadas com tracing
```

### 6.2 Validações de Pagamento

| Regra | Validação |
|-------|-----------|
| Valor positivo | `amount > 0` |
| Valor não excede | `amount <= remaining` |
| Parcelas | `1 <= installments <= 12` |
| Taxa serviço | `0% <= service_fee_pct <= 30%` |
| Desconto | `discount < subtotal` |
| Troco obrigatório | Cash requer `received_amount` |
| Troco suficiente | `received_amount >= amount` |

### 6.3 Arredondamento

Todos os cálculos monetários usam **Banker's Rounding** (MidpointNearestEven):

```rust
value.round_dp_with_strategy(2, RoundingStrategy::MidpointNearestEven)
```

### 6.4 Fluxo de Status da Tab

```
┌──────────┐     request_payment()     ┌────────────────────┐
│   open   │ ────────────────────────► │  awaiting_payment  │
└──────────┘                           └────────────────────┘
                                                │
                                                │ process_payment() ou
                                                │ confirm_external_payment()
                                                ▼
                                       ┌────────────────────┐
                                       │       paid         │
                                       └────────────────────┘
                                                │
                                                │ reopen_tab() (30 min)
                                                ▼
                                       ┌────────────────────┐
                                       │  awaiting_payment  │
                                       └────────────────────┘
```

---

## 7. Segurança

### 7.1 Isolamento Multi-Tenant

Todas as queries incluem filtro por `tenant_id`:

```sql
SELECT * FROM tabs WHERE id = $1 AND tenant_id = $2
```

### 7.2 Transações Atômicas

Operações financeiras usam transações PostgreSQL:

```rust
let mut tx = pool.begin().await?;
// ... operações ...
tx.commit().await?;
```

### 7.3 Locks Pessimistas

Previne race conditions em operações concorrentes:

```sql
SELECT * FROM tabs WHERE id = $1 FOR UPDATE
```

### 7.4 Logging de Auditoria

```rust
tracing::info!(
    "Payment processed: tab={}, amount=R${:.2}, method={}",
    tab_id, amount, method
);

tracing::warn!(
    "Tab {} closed without payment. Reason: {}. Total: R$ {:.2}",
    tab_id, reason, total
);
```

---

## 8. Arquivos do Sistema

| Arquivo | Descrição |
|---------|-----------|
| `src/server/functions/cashier.rs` | Server Functions do caixa |
| `src/server/models/payment.rs` | Modelos Payment, PaymentMethod, PaymentStatus |
| `src/pages/cashier/mod.rs` | Página e componentes do caixa |
| `src/shared/models/cashier.rs` | DTOs compartilhados |
| `fixtures/014_payments.sql` | Dados de teste para pagamentos |
| `migrations/20260107000001_add_cashier_mode.sql` | Migration do modo caixa |

---

## 9. Testes e Fixtures

### 9.1 Fixture `014_payments.sql`

Contém cenários de teste:
- Pagamentos aprovados (cash, pix, credit, debit, voucher)
- Pagamentos pendentes
- Pagamentos rejeitados
- Pagamentos cancelados/estornados
- Pagamentos parciais (split payment)
- Confirmações externas (modo conferência)

### 9.2 Cenários de Teste

| Cenário | Descrição |
|---------|-----------|
| T1-T8 | Cálculos de taxa de serviço e arredondamento |
| V1-V10 | Validações de entrada (valores, parcelas, etc.) |
| M1-M4 | Isolamento multi-tenant |
| R1-R3 | Race conditions e concorrência |

---

## 10. Próximos Passos (Fase 3+)

- [ ] Split de conta (partes iguais)
- [ ] Split por item (arrastar itens)
- [ ] Relatórios financeiros
- [ ] Fechamento de turno/caixa
- [ ] Integração com gateway de pagamento
- [ ] Cupom/recibo digital
