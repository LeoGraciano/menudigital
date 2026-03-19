# Próximas Ações - Menu Digital
**Data:** 13/01/2026  
**Baseado em:** VALIDATION_REPORT.md

---

## 🎯 Prioridade ALTA (P0) - Implementar Imediatamente

### 1. Criar Server Functions Faltantes

**Gap Identificado:** Services implementados mas sem Server Functions correspondentes

#### 1.1 Split Tab
```rust
// Arquivo: src/server/functions/tabs.rs (criar novo ou adicionar em cashier.rs)

#[server]
pub async fn split_tab(
    access_token: String,
    tab_id: String,
    customer_name: String,
    customer_document: Option<String>,
) -> Result<SplitTabResponse, ServerFnError> {
    use crate::server::{
        db::get_pool,
        functions::auth::validate_auth,
        services::tab_service,
        models::tab::SplitTabRequest,
    };
    use uuid::Uuid;

    let auth = validate_auth(&access_token).await?;
    let tab_uuid = Uuid::parse_str(&tab_id)
        .map_err(|_| ServerFnError::new("ID de tab inválido"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let req = SplitTabRequest {
        customer_name,
        customer_document,
    };

    let (original, new_tab) = tab_service::TabService::split(pool, tab_uuid, auth.tenant_id, req)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(SplitTabResponse {
        message: "Tab split successfully".to_string(),
        original_tab: original.into(),
        new_tab: new_tab.into(),
    })
}
```

#### 1.2 Merge Tabs
```rust
#[server]
pub async fn merge_tabs(
    access_token: String,
    target_tab_id: String,
    source_tab_ids: Vec<String>,
    reason: Option<String>,
) -> Result<MergeTabsResponse, ServerFnError> {
    // Similar ao split_tab
    // Usar tab_service::TabService::merge()
}
```

#### 1.3 Split Item
```rust
#[server]
pub async fn split_item(
    access_token: String,
    source_tab_id: String,
    order_item_id: String,
    splits: Vec<ItemSplit>,
) -> Result<SplitItemResponse, ServerFnError> {
    // Usar tab_service::TabService::split_item()
}
```

#### 1.4 Transfer Items
```rust
#[server]
pub async fn transfer_items(
    access_token: String,
    source_tab_id: String,
    target_tab_id: String,
    items: Vec<TransferItemInput>,
    reason: Option<String>,
) -> Result<TransferItemsResponse, ServerFnError> {
    // Usar tab_service::TabService::transfer_items()
}
```

#### 1.5 Transfer Table Session
```rust
#[server]
pub async fn transfer_table_session(
    access_token: String,
    session_id: String,
    to_table_id: String,
    reason: Option<String>,
) -> Result<TransferSessionResponse, ServerFnError> {
    // Usar table_session_service::transfer_session()
}
```

#### 1.6 Get Transfer History
```rust
#[server]
pub async fn get_transfer_history(
    access_token: String,
    tab_id: String,
) -> Result<Vec<TransferHistoryItem>, ServerFnError> {
    // Usar tab_service::TabService::get_transfer_history()
}
```

**Estimativa:** 4-6 horas de desenvolvimento  
**Impacto:** Alto - Funcionalidades críticas do PRD

---

## 🔧 Prioridade MÉDIA (P1) - Implementar em Seguida

### 2. Ativar HttpOnly Cookies

**Gap Identificado:** Código preparado mas não ativo

**Arquivos a modificar:**
1. `src/server/functions/auth.rs` - Remover TODO e ativar cookies
2. `src/stores/auth.rs` - Adaptar para não usar localStorage
3. Testar em todos os fluxos de autenticação

**Estimativa:** 2-3 horas  
**Impacto:** Alto - Segurança

### 3. Investigar Self-Service

**Gap Identificado:** PRD menciona mas não está claro se implementado

**Tarefas:**
1. Verificar se `allow_customer_orders` existe em `unit_settings`
2. Verificar se há rota pública para pedidos
3. Decidir: implementar ou remover do PRD

**Estimativa:** 2 horas investigação + 8-12 horas implementação (se necessário)

### 4. Implementar ou Remover Impressão

**Gap Identificado:** Tabela existe mas funcionalidade não implementada

**Opção A - Implementar:**
1. Criar Server Functions para print_jobs
2. Implementar integração com impressoras térmicas (ESC/POS)
3. Criar templates de impressão (80mm)
4. Adicionar UI para gerenciar impressoras

**Estimativa:** 20-30 horas

**Opção B - Remover do PRD:**
1. Marcar como "Futuro" no PRD
2. Manter tabela para uso futuro

**Recomendação:** Opção B (remover do MVP)

---

## 📝 Prioridade BAIXA (P2) - Documentação

### 5. Atualizar PRD.md

**Inconsistências identificadas:**

#### 5.1 Seção 2.1 - Stack Tecnológico
```markdown
ANTES:
|| **Backend API** | Rust + Axum | 0.8 |

DEPOIS:
|| **Backend API** | Dioxus Fullstack (Axum interno) | 0.7/0.8 |
```

#### 5.2 Seção 3.2 - Módulos Frontend
```markdown
ANTES:
|| **Cardápio Público** | SSR, SEO, cliente | Alta |
|| **Painel Garçom** | Mesas, pedidos | Alta |
|| **Painel KDS** | Cozinha, bar, expedição | Alta |
|| **Painel Caixa** | Fechamento, pagamento | Alta |
|| **Painel Admin** | CRUD, configurações | Média |

DEPOIS:
|| **Cardápio Público** | SSR, SEO, cliente | ✅ IMPLEMENTADO |
|| **Painel Garçom** | Mesas, pedidos | ✅ IMPLEMENTADO |
|| **Painel KDS** | Cozinha, bar, expedição | ✅ IMPLEMENTADO |
|| **Painel Caixa** | Fechamento, pagamento | ✅ IMPLEMENTADO |
|| **Painel Admin** | CRUD, configurações | ✅ IMPLEMENTADO |
```

#### 5.3 Seção 8.2 - API REST
```markdown
ANTES:
### 8.2 API REST (Mobile e Integrações)

#### Auth
|| Metodo | Endpoint | Descricao |
||--------|----------|-----------|
|| POST | `/api/auth/login` | Login |
...

DEPOIS:
### 8.2 Comunicação Multi-Plataforma

O Menu Digital utiliza **Dioxus Server Functions** para comunicação type-safe
entre todas as plataformas (Web, Mobile, Desktop).

**Não há API REST tradicional.** As Server Functions fornecem:
- Type-safety em compile-time
- Serialização automática
- Suporte a Web, Android, iOS e Desktop

Para integrações externas que requerem REST, considere criar um
adapter layer sobre as Server Functions.
```

#### 5.4 Remover Referências
- Remover menção a `_archive/` na seção 2.4
- Clarificar que `backend/` é legado e não usado

**Estimativa:** 1-2 horas

---

## 🧪 Prioridade BAIXA (P3) - Testes

### 6. Criar Testes E2E para Operações Avançadas

Após implementar as Server Functions, criar testes E2E com Playwright:

1. `split-tab.spec.ts` - Testar split de comanda
2. `merge-tabs.spec.ts` - Testar merge de comandas
3. `transfer-session.spec.ts` - Testar transferência de mesa
4. `transfer-items.spec.ts` - Testar transferência de itens

**Estimativa:** 4-6 horas

---

## 📊 Roadmap de Implementação

### Sprint 1 (Esta Semana)
- ✅ Validação completa contra PRD
- 🔧 Implementar 6 Server Functions faltantes
- 🔧 Ativar HttpOnly Cookies

### Sprint 2 (Próxima Semana)
- 🔍 Investigar Self-Service
- 📝 Atualizar PRD.md
- 🧪 Criar testes E2E

### Sprint 3 (Futuro)
- 🚀 Decidir sobre Impressão
- 📱 Planejar Mobile App
- 📊 Planejar Relatórios

---

## 🎉 Status Atual

**Conformidade com PRD:** 85%

**O que está funcionando:**
- ✅ Arquitetura Dioxus Fullstack
- ✅ 17 módulos backend completos
- ✅ 5 painéis frontend funcionais
- ✅ 68 Server Functions
- ✅ KDS Real-time
- ✅ Sistema de Pagamentos (2 modos)
- ✅ QR Codes completo

**O que precisa de atenção:**
- ⚠️ 6 Server Functions faltantes
- ⚠️ HttpOnly Cookies não ativo
- ⚠️ Self-Service não claro
- ⚠️ Impressão não implementada
- ⚠️ PRD desatualizado

**Conclusão:** Sistema está **85% completo** e **funcional para MVP**.
As funcionalidades faltantes são importantes mas não bloqueiam o uso básico.
