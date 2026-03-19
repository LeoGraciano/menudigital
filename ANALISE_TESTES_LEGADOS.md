# 🔍 Análise: Testes Legados vs Testes Atuais

**Data:** 2026-01-XX  
**Status:** ⚠️ **CASOS DE USO PERDIDOS IDENTIFICADOS**

---

## 📊 Resumo

### Testes Legados (Backend Antigo - Axum REST API)

**Localização:** `backend/tests/tab_order_integration_tests.rs`  
**Status:** ⚠️ **NÃO EXECUTADOS** (marcado como legado)  
**Quantidade:** 10 testes de integração

### Casos de Uso Cobertos nos Testes Legados

1. **Transfer Items entre Tabs** (4 testes)
   - ✅ Transfer na mesma sessão (sucesso)
   - ✅ Transfer entre sessões diferentes (deve falhar)
   - ✅ Transfer entre standalone tabs (sucesso)
   - ✅ Transfer de session tab para standalone (deve falhar)

2. **Split Item** (3 testes)
   - ✅ Split item com sucesso
   - ✅ Split quantidade maior que disponível (deve falhar)
   - ✅ Split entre sessões diferentes (deve falhar)

3. **Tab Operations com Orders** (3 testes)
   - ✅ Não pode deletar tab com pedidos
   - ✅ Pode deletar tab sem pedidos
   - ✅ Recalcular totais da tab após mudanças em pedidos

---

## ⚠️ PROBLEMA IDENTIFICADO

### Casos de Uso NÃO Cobertos nos Testes Atuais

**Status:** ❌ **PERDIDOS NA MIGRAÇÃO**

Os seguintes casos de uso dos testes legados **NÃO estão cobertos** nos testes atuais:

1. ❌ **Transfer Items entre Tabs**
   - Não há testes para transferência de itens
   - Regra de negócio: só pode transferir entre tabs da mesma sessão
   - Casos especiais: standalone tabs, session vs standalone

2. ❌ **Split Item (Dividir Item)**
   - Não há testes para divisão de itens entre tabs
   - Regra de negócio: dividir quantidade de um item entre tabs
   - Validação: quantidade não pode exceder disponível

3. ❌ **Validação: Tab com Pedidos não pode ser Deletada**
   - Não há testes validando que tab com pedidos não pode ser deletada
   - Regra de negócio crítica para integridade de dados

4. ❌ **Recalcular Totais da Tab**
   - Não há testes validando recálculo automático de totais
   - Regra de negócio importante para contabilidade

---

## 📋 Comparação: Antes vs Depois

| Caso de Uso | Testes Legados | Testes Atuais | Status |
|-------------|----------------|---------------|--------|
| Transfer items (mesma sessão) | ✅ 1 teste | ❌ 0 testes | **PERDIDO** |
| Transfer items (sessões diferentes) | ✅ 1 teste | ❌ 0 testes | **PERDIDO** |
| Transfer items (standalone) | ✅ 1 teste | ❌ 0 testes | **PERDIDO** |
| Transfer items (session→standalone) | ✅ 1 teste | ❌ 0 testes | **PERDIDO** |
| Split item (sucesso) | ✅ 1 teste | ❌ 0 testes | **PERDIDO** |
| Split item (quantidade inválida) | ✅ 1 teste | ❌ 0 testes | **PERDIDO** |
| Split item (sessões diferentes) | ✅ 1 teste | ❌ 0 testes | **PERDIDO** |
| Deletar tab com pedidos | ✅ 1 teste | ❌ 0 testes | **PERDIDO** |
| Deletar tab sem pedidos | ✅ 1 teste | ❌ 0 testes | **PERDIDO** |
| Recalcular totais da tab | ✅ 1 teste | ❌ 0 testes | **PERDIDO** |

**Total de Casos de Uso Perdidos:** 10 casos de uso críticos

---

## 🎯 Ação Necessária

### Opção 1: Migrar Testes Legados (Recomendado)

Migrar os 10 testes do arquivo legado para a estrutura atual de testes Dioxus:

1. **Criar:** `tests/integration/tab_order_integration_tests.rs`
2. **Adaptar:** Converter de API REST (Axum) para Server Functions (Dioxus)
3. **Manter:** Todos os casos de uso e regras de negócio
4. **Adicionar:** Feature flags `#[cfg(feature = "server")]`

### Opção 2: Implementar Funcionalidades Primeiro

Se as funcionalidades (transfer, split) ainda não foram implementadas:

1. **Verificar:** Se `TabService` tem métodos `transfer_items` e `split_item`
2. **Implementar:** Se não existirem
3. **Testar:** Depois de implementar

---

## 📝 Detalhamento dos Casos de Uso Perdidos

### 1. Transfer Items entre Tabs

**Regra de Negócio (PRD 4.2 Cenário 7):**
- Transfer items só é permitido entre tabs da mesma sessão
- Tabs de sessões diferentes não podem compartilhar itens
- Standalone tabs podem transferir entre si (ambas sem sessão)
- Não pode transferir entre session tab e standalone tab

**Testes Necessários:**
- ✅ Transfer na mesma sessão (sucesso)
- ✅ Transfer entre sessões diferentes (falha 422)
- ✅ Transfer entre standalone tabs (sucesso)
- ✅ Transfer session→standalone (falha 422)

### 2. Split Item (Dividir Item)

**Regra de Negócio (PRD 4.2 Cenário 6):**
- Um item pode ser dividido entre tabs
- Cria novos order_items na tab de destino
- Quantidade do item original é reduzida
- Quantidade não pode exceder disponível
- Mesma regra de sessão: só entre tabs da mesma sessão

**Testes Necessários:**
- ✅ Split item com sucesso
- ✅ Split quantidade maior que disponível (falha)
- ✅ Split entre sessões diferentes (falha 422)

### 3. Tab Operations com Orders

**Regra de Negócio:**
- Tab com pedidos não pode ser deletada sem motivo
- Tab sem pedidos pode ser deletada
- Totais da tab devem ser recalculados automaticamente

**Testes Necessários:**
- ✅ Não pode deletar tab com pedidos (falha 409/422)
- ✅ Pode deletar tab sem pedidos (sucesso)
- ✅ Recalcular totais após mudanças em pedidos

---

## 🚨 Impacto

### Risco: ALTO

Esses casos de uso são **regras de negócio críticas** que:

1. **Protegem integridade de dados:**
   - Previnem transferências inválidas entre sessões
   - Previnem perda de dados (deletar tab com pedidos)

2. **Garantem contabilidade correta:**
   - Recalcular totais automaticamente
   - Validar quantidades em splits

3. **Implementam requisitos do PRD:**
   - PRD 4.2 Cenário 6: Split item
   - PRD 4.2 Cenário 7: Transfer items

---

## ✅ Recomendação

**AÇÃO IMEDIATA:** Migrar os 10 testes legados para a estrutura atual.

**Prioridade:** ALTA - São regras de negócio críticas que não estão sendo validadas.

**Estimativa:** 2-4 horas para migrar e adaptar os testes.

---

## 📚 Referências

- Testes Legados: `backend/tests/tab_order_integration_tests.rs`
- PRD: Regras de negócio para tabs e orders
- Testes Atuais: `tests/integration/`
