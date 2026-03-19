# Próximos Passos - Menu Digital

**Data:** 14/01/2026  
**Status:** Projeto em desenvolvimento avançado

---

## ✅ Concluído Recentemente

### Sistema de Eventos de Domínio
- ✅ Módulo `src/server/events.rs` implementado
- ✅ Eventos: TableCreated, TableStatusChanged, QrCodeRegenerated
- ✅ Integrado ao `table_service.rs`

### Validação CIDR
- ✅ Função `match_cidr()` implementada
- ✅ Testes unitários adicionados

### Correções de Código
- ✅ `unwrap()` substituídos por `expect()` em código de produção
- ✅ `customer_count` agora obtido da sessão ativa

### Consolidação de Documentação
- ✅ PRD.md atualizado (versão 3.1, PostgreSQL 18)
- ✅ TECH_DEBT.md atualizado com itens resolvidos
- ✅ Documentos obsoletos identificados para arquivamento

---

## 🎯 Prioridades Atuais

### Prioridade Alta

#### 1. Testes E2E com Playwright
**Status:** Planejado  
**Local:** `e2e/`

**Ação:**
- Configurar Playwright (estrutura já existe)
- Criar testes para fluxos críticos:
  - Login → Dashboard
  - Criar pedido → KDS
  - Fechar comanda → Caixa
- Integrar no CI/CD

**Impacto:** Garantia de qualidade end-to-end

#### 2. HTTP-only Cookies
**Status:** Planejado  
**Arquivo:** `src/server/functions/auth.rs`

**Ação:**
- Migrar JWT de localStorage para cookies HTTP-only
- Implementar CSRF protection
- Usar funções preparadas (`extract_refresh_token_from_cookies`, `extract_csrf_from_header`)

**Impacto:** Segurança melhorada

---

### Prioridade Média

#### 3. Carrinho de Pedidos Funcional
**Status:** TODO em `src/pages/orders/mod.rs:495`

**Ação:**
- Implementar funcionalidade completa do carrinho
- Conectar ao store `cart.rs`
- Integrar com `create_order` Server Function

**Impacto:** Core feature para operação

#### 4. Modal de Detalhes do Item
**Status:** TODO em `src/pages/public/menu.rs:144`

**Ação:**
- Implementar modal/navegação para detalhes do item
- Mostrar customizações disponíveis
- Adicionar ao carrinho a partir do modal

**Impacto:** UX melhorada no cardápio público

#### 5. Split de Conta
**Status:** Planejado  
**Documento:** `docs/cashier-architecture.md`

**Ação:**
- Divisão de comanda por pessoas (partes iguais)
- Divisão por item (arrastar itens)
- Adicionar UI no cashier

**Impacto:** Funcionalidade operacional importante

---

### Prioridade Baixa (Futuro)

#### 6. KDS Streaming SSE
**Status:** Aguardando API Dioxus 0.7  
**Arquivo:** `src/server/functions/kds.rs`

**Nota:** Sistema de broadcast já funciona via polling. Streaming SSE será implementado quando a API do Dioxus 0.7 estiver disponível.

#### 7. Relatórios e Dashboard
**Ação:**
- Métricas de vendas
- Pedidos por período
- Itens populares
- Dashboard visual com gráficos

#### 8. App Mobile
**Status:** Planejado  
**Tecnologia:** Dioxus Mobile

**Ação:**
- Build Android/iOS
- Testes em dispositivos reais

#### 9. Integrações
- Integração Fiscal (NFC-e)
- Gateway de Pagamento (PIX, cartões)
- Webhooks para eventos de domínio

---

## 📊 Métricas do Projeto

| Métrica | Valor |
|---------|-------|
| Testes passando | 224 |
| Warnings Clippy | 21 |
| TODOs pendentes | 3 |
| Cobertura frontend | ~90% |
| Cobertura backend | 100% |

---

## 📁 Documentos Relacionados

- [STATUS.md](./STATUS.md) - Status geral do projeto
- [TECH_DEBT.md](./TECH_DEBT.md) - Débitos técnicos
- [IMPLEMENTATION_PLAN.md](./IMPLEMENTATION_PLAN.md) - Plano de implementação detalhado
- [PRD.md](./PRD.md) - Requisitos do produto

---

**Última atualização:** 14/01/2026
