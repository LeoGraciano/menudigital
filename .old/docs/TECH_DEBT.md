# Débitos Técnicos - Menu Digital

**Atualizado em:** 14/01/2026

---

## Resumo

| Categoria | Quantidade | Status |
|-----------|------------|--------|
| Warnings Clippy | 21 | 🟡 Em andamento |
| TODOs no código | 3 | ⏳ Pendente |
| `#[allow(dead_code)]` em módulos | 13 | ⏳ Pendente |

### Progresso

- ✅ **Corrigidos:** 10 warnings (type_complexity, field_reassign_with_default, wrong_self_convention)
- ✅ **TODOs resolvidos:** Sistema de eventos, CIDR matching, customer_count
- 🟡 **Restantes:** 21 warnings (2 dead_code + 19 too_many_arguments)

---

## 1. Warnings do Clippy

### 1.1 Funções Não Utilizadas (2) - ⏳ Aguardando Implementação

| Arquivo | Função | Status |
|---------|--------|--------|
| `src/server/functions/auth.rs:77` | `extract_refresh_token_from_cookies` | Aguardando migração para HTTP-only cookies |
| `src/server/functions/auth.rs:94` | `extract_csrf_from_header` | Aguardando implementação CSRF |

**Contexto:** Funções criadas para futura migração de JWT para HTTP-only cookies (prioridade alta no STATUS.md). Não devem ser removidas.

### 1.2 Tipo Muito Complexo (1) - ✅ CORRIGIDO

| Arquivo | Problema | Status |
|---------|----------|--------|
| `src/server/functions/kds.rs:96` | Type complexity | ✅ Criado type alias `KdsChannelMap` |

### 1.3 Field Reassign with Default (2) - ✅ CORRIGIDO

| Arquivo | Status |
|---------|--------|
| `src/server/middleware/security_headers.rs` | ✅ Usando struct initialization syntax |

### 1.4 Wrong Self Convention (7) - ✅ CORRIGIDO

| Arquivo | Método | Status |
|---------|--------|--------|
| `src/server/models/active_session.rs` | `into_response` | ✅ Renomeado |
| `src/server/models/customer_session.rs` | `into_response` | ✅ Renomeado |
| `src/server/models/order_item.rs` | `into_response` | ✅ Renomeado |
| `src/server/models/unit_security_settings.rs` | `into_response` | ✅ Renomeado |
| `src/server/models/user.rs` | `into_response` | ✅ Renomeado |
| `src/server/models/user.rs` | `into_detail_response` | ✅ Renomeado |
| `src/stores/cart.rs` | `to_order_request` | ✅ Allow adicionado (falso positivo) |

### 1.5 Funções com Muitos Argumentos (19) - 🟡 Débito Técnico

Funções com mais de 7 argumentos. Refatoração planejada para usar structs de request.

**Repositories afetados:**
| Arquivo | Função | Args |
|---------|--------|------|
| `area_repository.rs` | `create`, `update` | 10 |
| `order_repository.rs` | `create` | 12 |
| `order_item_repository.rs` | `create` | 8 |
| `qr_code_repository.rs` | `create` | 8 |
| `session_repository.rs` | `create_active_session`, `create_customer_session`, `update_security_settings` | 9-12 |
| `tab_repository.rs` | `create` | 12 |
| `table_repository.rs` | `create` | 8 |
| `tenant_repository.rs` | `create`, `update` | 8 |
| `unit_repository.rs` | `create`, `update` | 9-11 |
| `user_invite_repository.rs` | `create` | 9 |
| `user_repository.rs` | `create_from_invite` | 10 |

**Services afetados:**
| Arquivo | Função | Args |
|---------|--------|------|
| `tenant_service.rs` | `update_tenant` | 8 |
| `unit_service.rs` | `create_unit`, `update_unit` | 9-11 |

**Solução planejada:** Criar structs de request para cada função. Exemplo:
```rust
pub struct CreateOrderRequest {
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    pub tab_id: Uuid,
    // ... demais campos
}

pub async fn create(pool: &PgPool, request: CreateOrderRequest) -> AppResult<Order>
```

---

## 2. TODOs no Código (8)

### 2.1 Funcionalidades Pendentes - Prioridade Alta

| Arquivo | Linha | TODO | Impacto |
|---------|-------|------|---------|
| `src/pages/orders/mod.rs:495` | Add cart and send order functionality | **Core feature** - Essencial para fluxo de pedidos |

### 2.2 Funcionalidades Pendentes - Prioridade Média

| Arquivo | Linha | TODO | Impacto | Status |
|---------|-------|------|---------|--------|
| `src/pages/public/menu.rs:144` | Navigate to item detail or open modal | UX - Detalhes do item | ⏳ Pendente |
| `src/server/functions/cashier.rs:148` | `customer_count: 1` - get from session | Dados - Contagem de clientes | ✅ RESOLVIDO |
| `src/server/models/unit_security_settings.rs:94` | Implement proper CIDR matching | Segurança - Validação de IP | ✅ RESOLVIDO |

### 2.3 Funcionalidades Pendentes - Prioridade Baixa

| Arquivo | Linha | TODO | Impacto |
|---------|-------|------|---------|
| `src/components/layout/sidebar.rs:109` | Check if current route matches | UX - Highlight do menu ativo |

### 2.4 Sistema de Eventos - ✅ IMPLEMENTADO

| Arquivo | Linha | TODO | Status |
|---------|-------|------|--------|
| `src/server/services/table_service.rs:78` | Disparar evento TableCreated | ✅ RESOLVIDO |
| `src/server/services/table_service.rs:176` | Disparar evento TableStatusChanged | ✅ RESOLVIDO |
| `src/server/services/table_service.rs:219` | Disparar evento QrCodeRegenerated | ✅ RESOLVIDO |

**Nota:** Sistema de eventos implementado em `src/server/events.rs`. Ver [EVENTS_SYSTEM.md](./EVENTS_SYSTEM.md).

---

## 3. `#[allow(dead_code)]` em Módulos (13)

### Módulos com Allow

| Módulo | Arquivo | Justificativa |
|--------|---------|---------------|
| stores | `src/stores/mod.rs:14` | Signals em desenvolvimento |
| shared/models | `src/shared/models/mod.rs:18` | Modelos compartilhados |
| session | `src/server/session.rs:10` | Session types futuro |
| hooks | `src/hooks/mod.rs:12` | Hooks customizados |
| middleware | `src/server/middleware/mod.rs:6` | Middlewares opcionais |
| server/models | `src/server/models/mod.rs:12` | DTOs parcialmente usados |
| services | `src/server/services/mod.rs:27` | Services parcialmente expostos |
| repositories | `src/server/repositories/mod.rs:23` | Repositórios parcialmente usados |
| components/ui | `src/components/ui/mod.rs:15` | Design system em desenvolvimento |

### Funções Específicas

| Arquivo | Linhas | Descrição |
|---------|--------|-----------|
| `src/server/functions/auth.rs` | 1029, 1038, 1147, 1176 | Helpers internos para testes |

---

## 4. Plano de Correção

### ✅ Fase 1: Correções Rápidas - CONCLUÍDA

1. ~~Corrigir field_reassign_with_default~~ ✅
2. ~~Renomear `to_*` para `into_*`~~ ✅
3. ~~Criar type alias para KDS channels~~ ✅

### 🟡 Fase 2: Refatoração de Argumentos (4-6 horas) - PLANEJADA

1. Criar structs de request para funções com muitos argumentos
2. Priorizar repositories mais usados:
   - `order_repository` (12 args)
   - `tab_repository` (12 args)
   - `session_repository` (9-12 args)

### ⏳ Fase 3: TODOs Funcionais - PARCIALMENTE CONCLUÍDA

1. **Carrinho de pedidos** - Implementar funcionalidade completa - ⏳ Pendente
2. **Modal de item** - Abrir detalhes do item no menu público - ⏳ Pendente
3. ~~**CIDR matching** - Implementar validação correta de IP ranges~~ ✅ RESOLVIDO
4. ~~**customer_count** - Buscar da sessão quando disponível~~ ✅ RESOLVIDO
5. **Route matching** - Highlight do menu ativo no sidebar - ⏳ Pendente

### ⏳ Fase 4: Limpeza - CONTÍNUA

1. Revisar e remover `#[allow(dead_code)]` conforme código for utilizado
2. Implementar HTTP-only cookies e usar funções preparadas
3. Documentar código que precisa permanecer "morto" temporariamente

---

## 5. Métricas de Qualidade

### Atual (14/01/2026)

```
cargo clippy: 21 warnings (reduzido de 31)
cargo test --lib: ~234 testes unitários
./scripts/test.sh: Testes em container isolado
#[allow(dead_code)]: 13 módulos + 4 funções
TODOs: 3 (reduzido de 8 - eventos, CIDR e customer_count resolvidos)
```

### Meta

```
cargo clippy: 0 warnings (ou apenas too_many_arguments aceitos)
cargo test: 250+ testes
#[allow(dead_code)]: 0 (ou justificados)
TODOs: 0 (ou com issues linkadas)
```

---

## 6. Comandos Úteis

```bash
# Ver todos os warnings
cargo clippy 2>&1 | grep "warning:"

# Contar warnings
cargo clippy 2>&1 | grep -c "warning:"

# Encontrar TODOs
grep -rn "TODO\|FIXME\|HACK\|XXX" src/

# Encontrar allow(dead_code)
grep -rn "allow(dead_code)" src/

# Verificar código não utilizado (mais rigoroso)
cargo clippy -- -W dead_code
```

---

## Referências

- [STATUS.md](./STATUS.md) - Status geral do projeto
- [DEVELOPMENT_GUIDELINES.md](./DEVELOPMENT_GUIDELINES.md) - Padrões de código
- [TEST_GAPS.md](./TEST_GAPS.md) - Lacunas de teste identificadas
- [ANALISE_HONESTA_TESTES.md](./ANALISE_HONESTA_TESTES.md) - Análise de cobertura
