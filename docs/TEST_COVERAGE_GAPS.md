# Análise de Cobertura de Testes vs PRD - Menu Digital

**Data:** 2025-12-29  
**Versão:** 2.0

---

## 1. Resumo Executivo

Esta análise compara os testes existentes com as regras de negócio definidas no PRD e documentação de API para identificar gaps de cobertura.

### Estatísticas Gerais

| Métrica | Valor |
|---------|-------|
| Módulos implementados | 14 |
| Arquivos de teste HTTP | 13 |
| Arquivos totalmente conformes com TESTING_GUIDELINES | 4 (31%) |
| Arquivos com gaps estruturais | 2 (15%) |
| Arquivos faltando apenas inactive_state_tests | 5 (38%) |

---

## 2. Análise por Módulo

### 2.1 Tabs (Comandas) - `tab_http_tests.rs`

**Status:** ⚠️ ESTRUTURA NÃO CONFORME - Funcionalidade OK

O arquivo tem boa cobertura funcional mas **não segue a estrutura padrão** do TESTING_GUIDELINES.md.

#### Estrutura Atual vs Esperada

| Módulo Esperado | Existe? | Observação |
|-----------------|---------|------------|
| `mod crud_tests` | ❌ | Testes espalhados em outros módulos |
| `mod tenant_isolation_tests` | ❌ | Existe `multi_tenant_tests` (nome diferente) |
| `mod permission_tests` | ❌ | Não existe |
| `mod auth_tests` | ❌ | Existe `authentication_tests` (nome diferente) |
| `mod validation_tests` | ✅ | OK |
| `mod error_tests` | ❌ | Não existe |
| `mod inactive_state_tests` | ❌ | Não existe |

#### Regras de Negócio do PRD - Cobertura de Testes

| Regra de Negócio (PRD) | Teste Existe? | Observação |
|------------------------|---------------|------------|
| Tab type: session (restaurante) | ✅ | `session_tab_tests` |
| Tab type: standalone (bar/pub) | ✅ | `standalone_tab_tests` |
| Tenant híbrido (ambos modos) | ✅ | `hybrid_tenant_tests` |
| Status: open → awaiting_payment | ✅ | `tab_get_status_tests` |
| Status: awaiting_payment → paid | ✅ | `test_close_tab_paid` |
| Status: open → paid (BLOQUEADO) | ✅ | `test_invalid_status_transition` |
| Close unpaid (requer senha gerente) | ✅ | `close_unpaid_tests` |
| Split de tab | ✅ | `tab_split_merge_tests` |
| Merge de tabs (mesma sessão) | ✅ | `test_merge_tabs` |
| Merge de tabs (sessões diferentes - BLOQUEADO) | ✅ | `test_merge_tabs_different_sessions_fails` |
| Update fees (service_fee, discount) | ✅ | `tab_fees_tests` |
| Update location (table/area) | ✅ | `tab_location_tests` |
| Multi-tenant isolation | ✅ | `multi_tenant_tests` |
| **Pagamento parcial NÃO permitido** | ❌ | **FALTA TESTE** |
| **Tab em sessão fechada não aceita pedidos** | ⚠️ | Teste parcial |
| **Consumo mínimo** | ❌ | **FALTA TESTE** |
| **Transfer items entre tabs** | ❌ | **FALTA TESTE** |
| **Split item (dividir pizza)** | ❌ | **FALTA TESTE** |
| **Inactive state tests** | ❌ | **FALTA MÓDULO** |
| **Permission tests (employee vs manager)** | ❌ | **FALTA MÓDULO** |

#### Ações Necessárias

1. **Renomear módulos** para seguir padrão:
   - `multi_tenant_tests` → `tenant_isolation_tests`
   - `authentication_tests` → `auth_tests`

2. **Criar módulos faltantes**:
   - `mod crud_tests` - Consolidar testes de CRUD
   - `mod permission_tests` - Testar roles
   - `mod error_tests` - Testar erros
   - `mod inactive_state_tests` - Testar estados inativos

3. **Adicionar testes faltantes**:
   - Pagamento parcial não permitido
   - Consumo mínimo
   - Transfer items
   - Split item

---

### 2.2 Table Sessions - `table_session_http_tests.rs`

**Status:** ⚠️ GAPS SIGNIFICATIVOS

#### Estrutura Atual vs Esperada

| Módulo Esperado | Existe? | Observação |
|-----------------|---------|------------|
| `mod crud_tests` | ✅ | OK |
| `mod tenant_isolation_tests` | ❌ | Existe `multi_tenant_tests` |
| `mod permission_tests` | ✅ | OK |
| `mod auth_tests` | ✅ | OK |
| `mod validation_tests` | ❌ | **FALTA** |
| `mod error_tests` | ❌ | Parcial em outros módulos |
| `mod inactive_state_tests` | ❌ | **FALTA** |

#### Regras de Negócio do PRD - Cobertura

| Regra de Negócio | Teste Existe? | Observação |
|------------------|---------------|------------|
| Criar sessão em mesa | ✅ | OK |
| Mesa já ocupada (bloqueio) | ✅ | `conflict_tests` |
| Transfer de mesa | ✅ | `transfer_tests` |
| Status: active → awaiting_payment → closed | ✅ | `status_tests` |
| Fechamento automático (todas tabs pagas) | ❌ | **FALTA TESTE** |
| Sessão em mesa inativa | ❌ | **FALTA TESTE** |
| Sessão em unidade inativa | ❌ | **FALTA TESTE** |
| Histórico de transferências | ✅ | `test_get_transfer_history` |
| Isolamento multi-tenant | ✅ | `multi_tenant_tests` |

---

### 2.3 QR Codes - `qr_code_http_tests.rs`

**Status:** ✅ BOM, falta apenas inactive_state_tests

#### Regras de Negócio do PRD - Cobertura

| Regra de Negócio | Teste Existe? | Observação |
|------------------|---------------|------------|
| Criar QR individual | ✅ | OK |
| Criar lote (batch) | ✅ | OK |
| Ativar QR codes | ✅ | OK |
| Desativar QR codes | ✅ | OK |
| Bind (vincular cliente) | ✅ | OK |
| Unbind (desvincular) | ✅ | OK |
| Lookup por hash | ✅ | OK |
| Status: inactive → ready → in_use | ✅ | OK |
| Status: lost/damaged/retired | ✅ | OK |
| **QR code em unidade inativa** | ❌ | **FALTA TESTE** |
| **QR code em mesa inativa** | ❌ | **FALTA TESTE** |

---

### 2.4 Areas - `area_http_tests.rs`

**Status:** ✅ BOM, falta apenas inactive_state_tests

| Regra de Negócio | Teste Existe? |
|------------------|---------------|
| CRUD completo | ✅ |
| Multi-tenant isolation | ✅ |
| Permissões por role | ✅ |
| **Área inativa não aceita tabs** | ❌ |
| **Employee não vê áreas inativas** | ❌ |

---

### 2.5 Users - `user_http_tests.rs`

**Status:** ✅ BOM, falta apenas inactive_state_tests

| Regra de Negócio | Teste Existe? |
|------------------|---------------|
| CRUD completo | ✅ |
| Multi-tenant isolation | ✅ |
| Permissões por role | ✅ |
| **Usuário inativo não pode logar** | ✅ (em auth_tests) |
| **Admin pode ver usuários inativos** | ❌ |
| **Sessões de usuário desativado** | ❌ |

---

## 3. Gaps Críticos por Prioridade

### 🔴 Prioridade 1 - Segurança/Isolamento

| Gap | Arquivo | Impacto |
|-----|---------|---------|
| Tenant isolation tests (renomear) | table_session_http_tests.rs | Médio |
| Validação de unidade inativa | Múltiplos | Alto |

### 🟡 Prioridade 2 - Regras de Negócio Core

| Gap | Arquivo | PRD Section |
|-----|---------|-------------|
| Transfer items entre tabs | tab_http_tests.rs | PRD 4.2 Cenário 7 |
| Split item (dividir pizza) | tab_http_tests.rs | PRD 4.2 Cenário 6 |
| Pagamento parcial bloqueado | tab_http_tests.rs | PRD 5.1 |
| Consumo mínimo | tab_http_tests.rs | PRD 5.3 |
| Fechamento automático de sessão | table_session_http_tests.rs | PRD 4.3 |

### 🟢 Prioridade 3 - Conformidade com Guidelines

| Gap | Arquivo |
|-----|---------|
| Renomear módulos para padrão | tab_http_tests.rs |
| Adicionar mod permission_tests | tab_http_tests.rs |
| Adicionar mod error_tests | tab_http_tests.rs |
| Adicionar inactive_state_tests | 5 arquivos |

---

## 4. Matriz de Conformidade - TESTING_GUIDELINES.md

### Requisitos Obrigatórios por Arquivo

| Arquivo | CRUD | Tenant | Permission | Auth | Validation | Error | Inactive |
|---------|:----:|:------:|:----------:|:----:|:----------:|:-----:|:--------:|
| area_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ❌ |
| category_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| menu_item_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| qr_code_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ❌ |
| **tab_http_tests.rs** | ⚠️ | ⚠️ | ❌ | ⚠️ | ✅ | ❌ | ❌ |
| table_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| **table_session_http_tests.rs** | ✅ | ⚠️ | ✅ | ✅ | ❌ | ⚠️ | ❌ |
| unit_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| user_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ❌ |
| invite_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ❌ |
| persona_http_tests.rs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ❌ |

**Legenda:**
- ✅ Conforme
- ⚠️ Existe mas com nome/estrutura diferente
- ❌ Não existe

---

## 5. Plano de Ação Recomendado

### Fase 1: Conformidade Estrutural (1-2 dias)

1. **tab_http_tests.rs**
   - [ ] Renomear `multi_tenant_tests` → `tenant_isolation_tests`
   - [ ] Renomear `authentication_tests` → `auth_tests`
   - [ ] Criar `mod crud_tests` consolidando testes existentes
   - [ ] Criar `mod permission_tests`
   - [ ] Criar `mod error_tests`

2. **table_session_http_tests.rs**
   - [ ] Renomear `multi_tenant_tests` → `tenant_isolation_tests`
   - [ ] Criar `mod validation_tests`
   - [ ] Criar `mod error_tests`

### Fase 2: Inactive State Tests (1 dia)

- [ ] area_http_tests.rs
- [ ] qr_code_http_tests.rs
- [ ] user_http_tests.rs
- [ ] invite_http_tests.rs
- [ ] persona_http_tests.rs
- [ ] tab_http_tests.rs
- [ ] table_session_http_tests.rs

### Fase 3: Regras de Negócio Faltantes (2-3 dias)

1. **Tabs**
   - [ ] Transfer items entre tabs
   - [ ] Split item (dividir quantidade)
   - [ ] Validar consumo mínimo
   - [ ] Bloquear pagamento parcial

2. **Sessions**
   - [ ] Fechamento automático quando todas tabs pagas
   - [ ] Bloqueio de operações em unidade/mesa inativa

---

## 6. Referências

- [PRD.md](./PRD.md) - Product Requirements Document
- [TESTING_GUIDELINES.md](../backend/tests/TESTING_GUIDELINES.md) - Diretrizes de Testes
- [API Tabs](./api/tabs.md) - Documentação da API de Tabs
- [API Sessions](./api/sessions.md) - Documentação da API de Sessions
- [Fluxos](./flows/sessions-tabs-orders.md) - Fluxos Operacionais
