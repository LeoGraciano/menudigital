# Análise de Cobertura de Testes vs PRD - Menu Digital

**Data:** 2026-01-13  
**Versão:** 3.1 (Atualizado com testes de integração Tab-Orders)

---

## 1. Resumo Executivo

Esta análise compara os testes existentes com as regras de negócio definidas no PRD e documentação de API para identificar gaps de cobertura.

### Estatísticas Gerais

| Métrica | Valor |
|---------|-------|
| Módulos implementados | 14 |
| Arquivos de teste HTTP | 13 |
| Arquivos totalmente conformes com TESTING_GUIDELINES | 9 (69%) |
| Arquivos com gaps estruturais | 2 (15%) |
| Arquivos com inactive_state_tests | 11 (100%) |

### Progresso desde v2.0

- ✅ Todos os arquivos agora têm `inactive_state_tests` implementados
- ✅ `tab_http_tests.rs` tem `auth_tests`, `permission_tests`, `error_tests` e `tenant_isolation_tests`
- ✅ `table_session_http_tests.rs` tem estrutura completa conforme guidelines
- ⚠️ Gaps remanescentes são principalmente regras de negócio avançadas

### Progresso v3.1 (2026-01-13)

- ✅ **Novo arquivo:** `tab_order_integration_tests.rs` (10 testes)
- ✅ **DT-001 RESOLVIDO:** Transfer items entre tabs (mesma sessão) ✅
- ✅ **DT-001 RESOLVIDO:** Transfer items entre sessões diferentes (deve falhar) ✅
- ✅ **DT-001 RESOLVIDO:** Transfer entre standalone tabs (ambos sem sessão) ✅
- ✅ **DT-001 RESOLVIDO:** Transfer session→standalone bloqueado ✅
- ✅ **DT-002 RESOLVIDO:** Split item (dividir quantidade) ✅
- ✅ **DT-002 RESOLVIDO:** Split item exceeding quantity (deve falhar) ✅
- ✅ **DT-002 RESOLVIDO:** Split item entre sessões diferentes (deve falhar) ✅
- ✅ **Regra adicional:** Tab com pedidos não pode ser deletada ✅
- ✅ **Regra adicional:** Tab sem pedidos pode ser deletada ✅
- ✅ **Regra adicional:** Recalcular totais ao modificar pedidos ✅

---

## 2. Análise por Módulo

### 2.1 Tabs (Comandas) - `tab_http_tests.rs`

**Status:** ✅ ESTRUTURA CONFORME - Gaps em regras de negócio avançadas

#### Estrutura Atual

| Módulo | Existe? | Testes |
|--------|---------|--------|
| `session_tab_tests` | ✅ | 4 testes |
| `standalone_tab_tests` | ✅ | 4 testes |
| `hybrid_tenant_tests` | ✅ | 3 testes |
| `tab_get_status_tests` | ✅ | 4 testes |
| `tenant_isolation_tests` | ✅ | 4 testes |
| `auth_tests` | ✅ | 3 testes |
| `tab_fees_tests` | ✅ | 2 testes |
| `tab_location_tests` | ✅ | 2 testes |
| `tab_split_merge_tests` | ✅ | 3 testes |
| `validation_tests` | ✅ | 3 testes |
| `close_unpaid_tests` | ✅ | 2 testes |
| `permission_tests` | ✅ | 8 testes |
| `error_tests` | ✅ | 6 testes |
| `inactive_state_tests` | ✅ | 8 testes |
| `business_rules_tests` | ✅ | 4 testes |

**Total: ~56 testes**

#### Regras de Negócio do PRD - Cobertura

| Regra de Negócio (PRD) | Teste Existe? | Observação |
|------------------------|---------------|------------|
| Tab type: session (restaurante) | ✅ | `session_tab_tests` |
| Tab type: standalone (bar/pub) | ✅ | `standalone_tab_tests` |
| Tenant híbrido (ambos modos) | ✅ | `hybrid_tenant_tests` |
| Status: open → awaiting_payment | ✅ | `test_update_tab_status_to_awaiting` |
| Status: awaiting_payment → paid | ✅ | `test_close_tab_paid` |
| Status: open → paid (BLOQUEADO) | ✅ | `test_invalid_status_transition` |
| Close unpaid (requer senha gerente) | ✅ | `close_unpaid_tests` |
| Split de tab | ✅ | `test_split_tab` |
| Merge de tabs (mesma sessão) | ✅ | `test_merge_tabs` |
| Merge de tabs (sessões diferentes - BLOQUEADO) | ✅ | `test_merge_tabs_different_sessions_fails` |
| Update fees (service_fee, discount) | ✅ | `tab_fees_tests` |
| Update location (table/area) | ✅ | `tab_location_tests` |
| Multi-tenant isolation | ✅ | `tenant_isolation_tests` |
| Tab em sessão fechada não aceita tabs | ✅ | `test_cannot_create_tab_in_closed_session` |
| Tab em unit inativa não criada | ✅ | `test_cannot_create_tab_in_inactive_unit` |
| Tab paga não pode ser modificada | ✅ | `test_paid_tab_cannot_be_modified` |
| **Pagamento parcial NÃO permitido** | ❌ | **FALTA TESTE** - Depende do módulo Payments |
| **Consumo mínimo** | ❌ | **FALTA TESTE** - Depende do módulo Payments |
| **Transfer items entre tabs** | ✅ | `tab_order_integration_tests.rs` - DT-001 ✅ |
| **Transfer items entre sessões diferentes** | ✅ | `tab_order_integration_tests.rs` - DT-001 ✅ |
| **Split item (dividir pizza)** | ✅ | `tab_order_integration_tests.rs` - DT-002 ✅ |
| **Tab com pedidos não pode ser deletada** | ✅ | `tab_order_integration_tests.rs` ✅ |
| **Recalcular totais ao modificar pedidos** | ✅ | `tab_order_integration_tests.rs` ✅ |

#### Ações Necessárias

**✅ RESOLVIDO (v3.1):**
1. ✅ **Transfer items** → `tab_order_integration_tests.rs` (10 testes)
2. ✅ **Split item** → `tab_order_integration_tests.rs` (3 testes)

**⚠️ PENDENTE (Depende de Payments):**
3. ❌ **Pagamento parcial** → Requer módulo Payments
4. ❌ **Consumo mínimo** → Requer módulo Payments

---

### 2.2 Table Sessions - `table_session_http_tests.rs`

**Status:** ✅ ESTRUTURA CONFORME

#### Estrutura Atual

| Módulo | Existe? | Testes |
|--------|---------|--------|
| `crud_tests` | ✅ | 6 testes |
| `tenant_isolation_tests` | ✅ | 6 testes |
| `permission_tests` | ✅ | 7 testes |
| `auth_tests` | ✅ | 5 testes |
| `validation_tests` | ✅ | 4 testes |
| `error_tests` | ✅ | 6 testes |
| `inactive_state_tests` | ✅ | 8 testes |
| `response_structure_tests` | ✅ | 2 testes |
| `business_rules_tests` | ✅ | 9 testes |

**Total: ~53 testes**

#### Regras de Negócio do PRD - Cobertura

| Regra de Negócio | Teste Existe? | Observação |
|------------------|---------------|------------|
| Criar sessão em mesa | ✅ | `test_create_session_via_qr_access` |
| Mesa já ocupada (bloqueio) | ✅ | `test_one_active_session_per_table` |
| Transfer de mesa | ✅ | `test_transfer_session_to_another_table` |
| Status transitions | ✅ | `test_session_status_transitions` |
| Sessão em mesa inativa | ✅ | `test_cannot_create_session_on_inactive_table` |
| Sessão em unidade inativa | ✅ | `test_cannot_create_session_in_inactive_unit` |
| Transfer para mesa inativa | ✅ | `test_cannot_transfer_to_inactive_table` |
| Histórico de transferências | ✅ | `test_transfer_history_tracked` |
| Isolamento multi-tenant | ✅ | `tenant_isolation_tests` |
| Token único por sessão | ✅ | `test_session_token_unique` |
| Não pode reabrir sessão fechada | ✅ | `test_cannot_update_closed_session` |
| **Fechamento automático (todas tabs pagas)** | ❌ | **FALTA TESTE** - Depende de Orders/Payments |

---

### 2.3 QR Codes - `qr_code_http_tests.rs`

**Status:** ✅ COMPLETO

| Regra de Negócio | Teste Existe? |
|------------------|---------------|
| CRUD completo | ✅ |
| Criar lote (batch) | ✅ |
| Ativar/Desativar | ✅ |
| Bind/Unbind | ✅ |
| Lookup por hash | ✅ |
| Status transitions | ✅ |
| QR code em unidade inativa | ✅ |
| Multi-tenant isolation | ✅ |

---

### 2.4 Areas - `area_http_tests.rs`

**Status:** ✅ COMPLETO

| Regra de Negócio | Teste Existe? |
|------------------|---------------|
| CRUD completo | ✅ |
| Multi-tenant isolation | ✅ |
| Permissões por role | ✅ |
| Área inativa não aparece na lista ativa | ✅ |

---

### 2.5 Users - `user_http_tests.rs`

**Status:** ✅ COMPLETO

| Regra de Negócio | Teste Existe? |
|------------------|---------------|
| CRUD completo | ✅ |
| Multi-tenant isolation | ✅ |
| Permissões por role | ✅ |
| Usuário inativo não pode logar | ✅ |

---

### 2.6 Categories - `category_http_tests.rs`

**Status:** ✅ COMPLETO

---

### 2.7 Menu Items - `menu_item_http_tests.rs`

**Status:** ✅ COMPLETO

---

### 2.8 Tables - `table_http_tests.rs`

**Status:** ✅ COMPLETO

---

### 2.9 Units - `unit_http_tests.rs`

**Status:** ✅ COMPLETO

---

### 2.10 Invites - `invite_http_tests.rs`

**Status:** ✅ COMPLETO

---

### 2.11 Personas - `persona_http_tests.rs`

**Status:** ✅ COMPLETO

---

## 3. Gaps Críticos por Prioridade

### 🔴 Prioridade 1 - Bloqueados por Módulos Não Implementados

| Gap | Depende de | PRD Section | Status |
|-----|------------|-------------|--------|
| ~~Transfer items entre tabs~~ | ~~Orders~~ | ~~PRD 4.2 Cenário 7~~ | ✅ **RESOLVIDO v3.1** |
| ~~Split item (dividir pizza)~~ | ~~Orders~~ | ~~PRD 4.2 Cenário 6~~ | ✅ **RESOLVIDO v3.1** |
| Pagamento parcial bloqueado | Payments | PRD 5.1 | ⚠️ Pendente |
| Consumo mínimo | Payments | PRD 5.3 | ⚠️ Pendente |
| Fechamento automático de sessão | Orders + Payments | PRD 4.3 | ⚠️ Pendente |

### 🟡 Prioridade 2 - Melhorias de Robustez

| Gap | Arquivo | Descrição |
|-----|---------|-----------|
| Testes de concorrência | tab_http_tests.rs | Race conditions em merge/split |
| Testes de idempotência | Múltiplos | Operações repetidas |
| Testes de rollback | tab_http_tests.rs | Falha parcial em merge |

### 🟢 Prioridade 3 - Implementados na v3.0

| Item | Status |
|------|--------|
| inactive_state_tests em todos arquivos | ✅ |
| tenant_isolation_tests padronizado | ✅ |
| permission_tests em tabs | ✅ |
| error_tests em tabs | ✅ |
| auth_tests em tabs | ✅ |

---

## 4. Matriz de Conformidade - TESTING_GUIDELINES.md

### Requisitos Obrigatórios por Arquivo

| Arquivo | CRUD | Tenant | Permission | Auth | Validation | Error | Inactive |
|---------|:----:|:------:|:----------:|:----:|:----------:|:-----:|:--------:|
| area_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| category_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| menu_item_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| qr_code_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| tab_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| table_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| table_session_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| unit_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| user_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| invite_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| persona_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |

**Conformidade: 100% (11/11 arquivos)**

---

## 5. Plano de Ação - Próximas Fases

### Fase Atual: Módulos Implementados ✅

Todos os 14 módulos implementados têm cobertura de testes adequada seguindo TESTING_GUIDELINES.md.

### Próxima Fase: Módulo Orders

Quando o módulo Orders for implementado, adicionar:

1. **Testes de Orders**
   - [ ] CRUD de pedidos
   - [ ] Isolamento multi-tenant
   - [ ] Permissões (waiter, manager, admin)
   - [ ] Status transitions (pending → preparing → ready → delivered)
   - [ ] Inactive state tests

2. **Testes de Integração Tab-Orders**
   - [ ] Transfer items entre tabs
   - [ ] Split item (dividir quantidade)
   - [ ] Tab com pedidos não pode ser cancelada sem motivo

### Fase Futura: Módulo Payments

Quando o módulo Payments for implementado, adicionar:

1. **Testes de Payments**
   - [ ] CRUD de pagamentos
   - [ ] Isolamento multi-tenant
   - [ ] Validação de valores
   - [ ] Múltiplos métodos de pagamento

2. **Testes de Integração**
   - [ ] Pagamento parcial bloqueado
   - [ ] Consumo mínimo
   - [ ] Fechamento automático de sessão

---

## 6. Referências

- [PRD.md](./PRD.md) - Product Requirements Document
- [TESTING_GUIDELINES.md](../backend/tests/TESTING_GUIDELINES.md) - Diretrizes de Testes
- [API Tabs](./api/tabs.md) - Documentação da API de Tabs
- [API Sessions](./api/sessions.md) - Documentação da API de Sessions
- [API Orders](./api/orders.md) - Documentação da API de Orders (planejado)
- [Fluxos](./flows/sessions-tabs-orders.md) - Fluxos Operacionais
