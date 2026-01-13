# Análise de Débitos Técnicos - Dioxus Fullstack

**Data:** 2026-01-13  
**Código Analisado:** `src/server/` (Dioxus Fullstack)  
**Branch:** `refactor/dioxuslabs`

---

## ⚠️ Situação Identificada

A análise anterior foi feita no código **antigo** (`backend/` - API REST), mas o projeto real está em **Dioxus Fullstack** (`src/server/`).

Este documento analisa os débitos técnicos no **código atual** (Dioxus).

---

## 🔍 Análise do Código Dioxus

### Estrutura Atual

- ✅ **82 arquivos Rust** em `src/server/`
- ✅ **21 repositories**
- ✅ **19 services**
- ✅ **12 server functions**
- ✅ **18 models**

### Status Geral

Segundo `docs/STATUS.md`:
- ✅ Módulos principais implementados
- ✅ Segurança implementada
- ✅ Middleware completo
- ✅ Testes de integração existentes

---

## 📋 Débitos Técnicos Identificados

### 1. TODOs Encontrados

#### `src/server/services/table_service.rs`
- **Linha 78:** `TODO: Disparar evento TableCreated quando sistema de eventos for implementado`
- **Linha 176:** `TODO: Disparar evento TableStatusChanged quando sistema de eventos for implementado`
- **Linha 219:** `TODO: Disparar evento QrCodeRegenerated quando sistema de eventos for implementado`

**Impacto:** Sistema de eventos de domínio não implementado.

#### `src/server/models/unit_security_settings.rs`
- **Linha 94:** `TODO: Implement proper CIDR matching`

**Impacto:** Validação de IP por CIDR não implementada corretamente.

### 2. Implementações Incompletas

#### `src/server/functions/kds.rs`
- **Função `subscribe_kds`:** Placeholder - streaming não implementado
- **Comentário:** "Note: Dioxus 0.7 Streaming requires specific setup. For now, we return a placeholder."

**Impacto:** KDS real-time não funciona completamente.

#### `src/server/session.rs`
- **Módulo desabilitado:** "Currently disabled while we evaluate Dioxus 0.7 session integration options"
- **Fallback:** JWT-based authentication

**Impacto:** Sistema de sessões server-side não implementado.

### 3. Uso de `unwrap()` em Código de Produção

Encontrados **66 usos de `unwrap()`** em:
- `src/server/services/auth_service.rs` - Testes (OK)
- `src/server/services/jwt_service.rs` - Testes (OK)
- `src/server/middleware/idempotency.rs` - Testes (OK)
- `src/server/middleware/rate_limit.rs` - Testes (OK)
- `src/server/functions/health.rs` - Testes (OK)
- `src/server/functions/cashier.rs` - Testes (OK)

**Status:** A maioria está em testes, mas precisa verificar se há em código de produção.

### 4. Arquivos com `allow(dead_code)`

Vários módulos têm `#![allow(dead_code)]`:
- `src/server/models/mod.rs`
- `src/server/repositories/mod.rs`
- `src/server/services/mod.rs`
- `src/server/session.rs`

**Impacto:** Código não utilizado pode indicar features não implementadas.

---

## 📊 Gaps Identificados

### 1. Sistema de Eventos de Domínio

**Status:** Não implementado

**TODOs relacionados:**
- TableCreated event
- TableStatusChanged event
- QrCodeRegenerated event

**Impacto:** Dificulta integração com sistemas externos e auditoria.

### 2. KDS Real-time Streaming

**Status:** Placeholder

**Arquivo:** `src/server/functions/kds.rs`

**Impacto:** KDS não funciona em tempo real.

### 3. Server-side Sessions

**Status:** Desabilitado

**Arquivo:** `src/server/session.rs`

**Impacto:** Dependência de JWT apenas.

### 4. Validação CIDR

**Status:** Incompleto

**Arquivo:** `src/server/models/unit_security_settings.rs`

**Impacto:** Validação de IP por CIDR não funciona corretamente.

---

## 🎯 Recomendações

### Prioridade Alta

1. **Implementar sistema de eventos de domínio**
   - Criar estrutura de eventos
   - Disparar eventos em table_service
   - Integrar com KDS real-time

2. **Completar KDS streaming**
   - Implementar streaming em Dioxus 0.7
   - Testar com clientes reais

### Prioridade Média

3. **Implementar validação CIDR**
   - Completar lógica de matching
   - Adicionar testes

4. **Revisar código não utilizado**
   - Remover ou implementar código marcado como `dead_code`
   - Documentar features planejadas

### Prioridade Baixa

5. **Avaliar server-side sessions**
   - Decidir se implementar ou manter JWT apenas
   - Documentar decisão

---

## 📝 Próximos Passos

1. ✅ Criar plano de implementação para eventos de domínio
2. ✅ Pesquisar API de streaming do Dioxus 0.7
3. ✅ Implementar validação CIDR
4. ✅ Revisar e limpar código não utilizado

---

**Última atualização:** 2026-01-13
