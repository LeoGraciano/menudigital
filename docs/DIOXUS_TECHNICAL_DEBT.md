# Análise de Débitos Técnicos - Dioxus Fullstack

**Data:** 2026-01-14  
**Código Analisado:** `src/server/` (Dioxus Fullstack)  
**Branch:** `refactor/dioxuslabs`  
**Status:** Consolidado com TECH_DEBT.md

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
- ✅ **RESOLVIDO:** Sistema de eventos de domínio implementado
- ✅ **RESOLVIDO:** Eventos TableCreated, TableStatusChanged, QrCodeRegenerated implementados

**Status:** Sistema de eventos de domínio criado em `src/server/events.rs` e integrado ao `table_service.rs`.

#### `src/server/models/unit_security_settings.rs`
- ✅ **RESOLVIDO:** Validação CIDR implementada corretamente

**Status:** Função `match_cidr()` implementada com suporte completo a notação CIDR (IPv4).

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

✅ **RESOLVIDO:** Todos os `unwrap()` em código de produção foram substituídos por `expect()` com mensagens descritivas.

**Correções realizadas:**
- `src/server/middleware/rate_limit.rs` - Locks agora usam `expect("Rate limit lock poisoned")`
- `src/server/middleware/idempotency.rs` - `duration_since(UNIX_EPOCH)` agora usa `expect("System time is before UNIX_EPOCH")`

**Status:** Todos os `unwrap()` restantes estão apenas em testes, o que é aceitável.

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

✅ **RESOLVIDO:** Sistema implementado

**Implementação:**
- Módulo `src/server/events.rs` criado
- Eventos: TableCreated, TableStatusChanged, QrCodeRegenerated
- EventDispatcher centralizado com logging
- Integrado ao `table_service.rs`

**Próximos passos:** Integração com webhooks, auditoria, notificações push (futuro).

### 2. KDS Real-time Streaming

**Status:** Placeholder (pendente)

**Arquivo:** `src/server/functions/kds.rs`

**Impacto:** KDS não funciona em tempo real via streaming.

**Nota:** Sistema de broadcast já existe e funciona. Streaming SSE precisa ser implementado quando Dioxus 0.7 API estiver disponível.

### 3. Server-side Sessions

**Status:** Desabilitado (intencional)

**Arquivo:** `src/server/session.rs`

**Impacto:** Dependência de JWT apenas.

**Decisão:** Manter JWT por enquanto. Sessions podem ser implementadas no futuro se necessário.

### 4. Validação CIDR

✅ **RESOLVIDO:** Implementação completa

**Arquivo:** `src/server/models/unit_security_settings.rs`

**Implementação:**
- Função `match_cidr()` implementada
- Suporte completo a notação CIDR IPv4
- Testes unitários adicionados
- Função `ip_to_u32()` helper criada

---

## 🎯 Recomendações

### Prioridade Alta

1. ✅ **Implementar sistema de eventos de domínio** - **CONCLUÍDO**
   - ✅ Estrutura de eventos criada
   - ✅ Eventos disparados em table_service
   - ⏳ Integração com KDS real-time (futuro)

2. **Completar KDS streaming**
   - Implementar streaming em Dioxus 0.7
   - Testar com clientes reais
   - **Nota:** Broadcast já funciona, streaming SSE é o próximo passo

### Prioridade Média

3. ✅ **Implementar validação CIDR** - **CONCLUÍDO**
   - ✅ Lógica de matching implementada
   - ✅ Testes adicionados

4. **Revisar código não utilizado**
   - Código marcado como `dead_code` é intencional (features futuras)
   - Documentar features planejadas
   - **Status:** Aceitável manter para uso futuro

### Prioridade Baixa

5. **Avaliar server-side sessions**
   - ✅ Decisão: Manter JWT apenas por enquanto
   - Sessions podem ser implementadas no futuro se necessário

---

## 📝 Progresso

1. ✅ Sistema de eventos de domínio implementado (2026-01-13)
2. ✅ Validação CIDR implementada (2026-01-13)
3. ✅ `unwrap()` em código de produção corrigidos (2026-01-13)
4. ⏳ KDS streaming SSE (pendente - aguardando Dioxus 0.7 API)

---

## ✅ Resumo das Correções (2026-01-13)

### Implementado
- ✅ Sistema de eventos de domínio (`src/server/events.rs`)
  - Eventos: TableCreated, TableStatusChanged, QrCodeRegenerated
  - EventDispatcher com logging estruturado
  - Testes unitários adicionados
- ✅ Integração de eventos no `table_service.rs`
  - Removidos 3 TODOs
  - Eventos disparados em todas as operações de mesa
- ✅ Validação CIDR completa com testes
  - Função `match_cidr()` implementada
  - Suporte completo a notação CIDR IPv4
  - Testes unitários adicionados
- ✅ Substituição de `unwrap()` por `expect()` em código de produção
  - `rate_limit.rs`: Locks com mensagens descritivas
  - `idempotency.rs`: `duration_since(UNIX_EPOCH)` com mensagens descritivas
- ✅ Correção do TODO em `cashier.rs`
  - `customer_count` agora obtido da sessão ativa da mesa
  - Fallback para sessão ativa da mesa se não houver session_id na tab

### Pendente
- ⏳ KDS streaming SSE (requer Dioxus 0.7 API)
  - Sistema de broadcast já funciona
  - Streaming SSE aguardando API do Dioxus 0.7
- ⏳ Integração de eventos com webhooks/auditoria (futuro)
  - Estrutura preparada para extensões futuras

### Melhorias Adicionais
- ✅ Testes unitários para sistema de eventos
- ✅ Documentação completa do sistema de eventos (`docs/EVENTS_SYSTEM.md`)
- ✅ Integração KDS: broadcast de `OrderNew` quando pedido é criado
- ✅ Código compilando sem erros

---

**Última atualização:** 2026-01-14
