# Próximos Passos - Menu Digital

**Data:** 2026-01-13  
**Status Atual:** ✅ Scripts padronizados, testes passando, código estável

---

## ✅ O Que Foi Concluído

### Scripts e Infraestrutura
- ✅ Scripts padronizados (`start-dev.sh`, `start-prod.sh`)
- ✅ Suporte a fixtures apenas em desenvolvimento
- ✅ Documentação atualizada
- ✅ Testes: 29 passed, 0 failed
- ✅ Compilação: OK

---

## 🎯 Próximos Passos Recomendados

### Prioridade Alta

#### 1. Sistema de Eventos de Domínio
**Status:** Não implementado  
**TODOs:** 3 em `table_service.rs`

**Ação:**
- Criar estrutura de eventos de domínio
- Implementar dispatcher de eventos
- Disparar eventos: TableCreated, TableStatusChanged, QrCodeRegenerated
- Integrar com KDS real-time

**Impacto:** Melhora integração e auditoria

#### 2. KDS Real-time Streaming
**Status:** Placeholder  
**Arquivo:** `src/server/functions/kds.rs`

**Ação:**
- Pesquisar API de streaming do Dioxus 0.7
- Implementar streaming SSE para KDS
- Testar com clientes reais

**Impacto:** KDS funcional em tempo real

#### 3. Testes E2E com Playwright
**Status:** Planejado  
**Documento:** `docs/STATUS.md`

**Ação:**
- Configurar Playwright (já existe em `e2e/`)
- Criar testes para fluxos críticos:
  - Login → Dashboard
  - Criar pedido → KDS
  - Fechar comanda → Caixa
- Integrar no CI/CD

**Impacto:** Garantia de qualidade end-to-end

#### 4. HTTP-only Cookies
**Status:** Planejado  
**Documento:** `docs/STATUS.md`

**Ação:**
- Migrar JWT de localStorage para cookies HTTP-only
- Implementar CSRF protection
- Atualizar `cookie_service.rs`

**Impacto:** Segurança melhorada

---

### Prioridade Média

#### 5. Validação CIDR
**Status:** Incompleto  
**Arquivo:** `src/server/models/unit_security_settings.rs`

**Ação:**
- Implementar matching de CIDR corretamente
- Adicionar testes
- Documentar uso

**Impacto:** Validação de IP por CIDR funcional

#### 6. Split de Conta
**Status:** Planejado  
**Documento:** `docs/STATUS.md`

**Ação:**
- Implementar divisão de comanda por pessoas
- Implementar divisão por itens
- Adicionar UI no cashier

**Impacto:** Funcionalidade operacional importante

#### 7. Relatórios/Dashboard
**Status:** Planejado  
**Documento:** `docs/STATUS.md`

**Ação:**
- Métricas de vendas
- Pedidos por período
- Itens populares
- Dashboard visual

**Impacto:** Gestão e análise de negócio

---

### Prioridade Baixa

#### 8. Server-side Sessions
**Status:** Desabilitado  
**Arquivo:** `src/server/session.rs`

**Ação:**
- Avaliar necessidade vs JWT
- Decidir implementar ou manter JWT apenas
- Documentar decisão

**Impacto:** Melhor controle de sessões (se necessário)

#### 9. Revisar Código Não Utilizado
**Status:** Identificado  
**Arquivos:** Vários com `#![allow(dead_code)]`

**Ação:**
- Revisar código marcado como `dead_code`
- Remover ou implementar features
- Documentar features planejadas

**Impacto:** Código mais limpo

---

## 📋 TODOs no Código

### ✅ Resolvidos
- ✅ `src/server/services/table_service.rs` - Eventos implementados
- ✅ `src/server/functions/cashier.rs` - `customer_count` obtido da sessão
- ✅ `src/server/models/unit_security_settings.rs` - Validação CIDR implementada

### Pendentes
### `src/server/functions/auth.rs`
- [ ] Melhorar suporte a response headers quando Dioxus permitir
  - **Nota:** Aguardando melhorias na API do Dioxus 0.7 para suporte a cookies HTTP-only

---

## 🚀 Recomendação Imediata

**Começar por:** Sistema de Eventos de Domínio

**Motivos:**
1. Resolve 3 TODOs críticos
2. Base para KDS real-time
3. Melhora arquitetura geral
4. Facilita integrações futuras

**Próximo passo:** Criar estrutura de eventos e dispatcher

---

**Última atualização:** 2026-01-13
