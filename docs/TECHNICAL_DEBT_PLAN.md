# Plano de Correção de Débitos Técnicos - Menu Digital

**Data:** 2026-01-13  
**Versão:** 1.0  
**Status:** 🟡 Em Planejamento

---

## Resumo Executivo

Este documento detalha o plano de correção dos débitos técnicos identificados na análise de cobertura de testes e code review do projeto Menu Digital.

### Métricas Atuais

| Métrica | Valor | Status |
|---------|-------|--------|
| Cobertura de Testes (TESTING_GUIDELINES) | 100% (11/11) | ✅ |
| Módulos Implementados | 14 | ✅ |
| Arquivos de Código | 118 | - |
| Arquivos de Teste | 30 | - |
| Débitos Técnicos Identificados | 15 | 🟡 |
| Débitos Críticos | 5 | 🔴 |

---

## 1. Classificação de Débitos Técnicos

### 🔴 Prioridade 1 - Bloqueados por Módulos

**Impacto:** Crítico - Funcionalidades core do PRD não testadas

| ID | Débito | Módulo Necessário | Status Módulo | Complexidade |
|----|--------|-------------------|---------------|--------------|
| DT-001 | Transfer items entre tabs | Orders | ✅ Implementado | Média |
| DT-002 | Split item (dividir pizza) | Orders | ✅ Implementado | Média |
| DT-003 | Pagamento parcial bloqueado | Payments | ❌ Não iniciado | Alta |
| DT-004 | Consumo mínimo | Payments | ❌ Não iniciado | Baixa |
| DT-005 | Fechamento automático de sessão | Orders + Payments | ⚠️ Parcial | Alta |

**Ação Imediata:** 
- DT-001, DT-002: Implementar testes (módulo já existe)
- DT-003, DT-004, DT-005: Implementar módulo Payments primeiro

---

### 🟡 Prioridade 2 - Melhorias de Robustez

**Impacto:** Alto - Previne bugs em produção e melhora confiabilidade

| ID | Débito | Descrição | Módulos Afetados |
|----|--------|-----------|------------------|
| DT-006 | Testes de concorrência | Race conditions em operações simultâneas | Tabs, Sessions |
| DT-007 | Testes de idempotência | Requisições duplicadas devem ser seguras | Todos |
| DT-008 | Testes de rollback | Falhas parciais devem reverter transações | Tabs, Orders |
| DT-009 | Error handling padronizado | AppError inconsistente em alguns serviços | Services |
| DT-010 | Logging estruturado | Substituir println! por tracing | Controllers |

**Ação:** Implementar após Fase 1-3 (foundation primeiro)

---

### 🟢 Prioridade 3 - Otimizações

**Impacto:** Médio - Melhora performance e qualidade de código

| ID | Débito | Descrição | Impacto Esperado |
|----|--------|-----------|------------------|
| DT-011 | Dead code removal | Código não utilizado | Reduz bundle size |
| DT-012 | Documentação inline | Faltam doc comments | Melhora DX |
| DT-013 | Performance queries | Queries N+1 detectadas | Reduz latência |
| DT-014 | Cache layer | Redis para sessões/tokens | Reduz carga DB |
| DT-015 | Rate limiting | Proteção contra abuso | Segurança |

**Ação:** Implementar continuamente conforme necessidade

---

## 2. Roadmap de Implementação

### Fase 1: Testes de Integração Tab-Orders 🟢 PRONTO PARA INICIAR

**Objetivo:** Cobrir gaps de regras de negócio que dependem de Orders

**Duração Estimada:** 1-2 dias  
**Prioridade:** Crítica  
**Bloqueadores:** Nenhum (módulo Orders já implementado)

#### Tarefas

- [ ] **Task 1.1:** Criar arquivo `backend/tests/tab_order_integration_tests.rs`
- [ ] **Task 1.2:** Implementar teste: transfer items entre tabs (mesma sessão)
  - Cenário: Tab A tem item X, transferir para Tab B
  - Validar: item removido de A, adicionado em B, totais recalculados
- [ ] **Task 1.3:** Implementar teste: transfer items entre sessões diferentes (deve falhar)
  - Validar: erro 422 "Cannot transfer items between different sessions"
- [ ] **Task 1.4:** Implementar teste: split item (dividir quantidade)
  - Cenário: Tab A tem 4 pizzas, dividir 2 para Tab B
  - Validar: Tab A fica com 2, Tab B ganha 2 novas
- [ ] **Task 1.5:** Implementar teste: tab com pedidos não pode ser cancelada
  - Validar: erro 422 ao tentar cancelar tab com orders
- [ ] **Task 1.6:** Atualizar `docs/TEST_COVERAGE_GAPS.md` marcando DT-001, DT-002 como resolvidos

**Arquivos Afetados:**
```
backend/tests/tab_order_integration_tests.rs (novo)
docs/TEST_COVERAGE_GAPS.md (atualizar)
```

**Critérios de Aceitação:**
- [ ] Todos os testes passam (100% success rate)
- [ ] Cobertura completa das regras do PRD 4.2 Cenário 6 e 7
- [ ] Seguir estrutura do TESTING_GUIDELINES.md

---

### Fase 2: Módulo Payments 🔴 CRÍTICO

**Objetivo:** Implementar gestão completa de pagamentos

**Duração Estimada:** 5-7 dias  
**Prioridade:** Crítica  
**Bloqueadores:** Nenhum

#### Etapa 2.1: Infraestrutura Base (2 dias)

- [ ] **Task 2.1.1:** Criar migration `20260115000001_create_payments.sql`
  - Tabelas: `payments`, `payment_methods`, `payment_items`
  - Enums: `payment_status`, `payment_type`
  - Triggers: `updated_at`, validações
- [ ] **Task 2.1.2:** Criar models em `src/models/payment.rs`
  - `Payment` entity
  - `PaymentMethod` entity
  - `PaymentItem` entity (linha de item pago)
  - DTOs: `CreatePaymentInput`, `PaymentResponse`, `PaymentFilter`
- [ ] **Task 2.1.3:** Implementar `src/repositories/payment_repository.rs`
  - CRUD básico
  - `find_by_tab_id`
  - `calculate_tab_paid_amount`
  - `validate_minimum_consumption`
- [ ] **Task 2.1.4:** Criar fixtures `backend/fixtures/013_payments.sql`
  - Dados de teste para 3 tenants
  - Cenários: pago, pendente, cancelado

#### Etapa 2.2: Regras de Negócio (2 dias)

- [ ] **Task 2.2.1:** Implementar `src/services/payment_service.rs`
  - `create_payment` - validar pagamento parcial bloqueado
  - `validate_minimum_consumption` - verificar consumo mínimo do tenant
  - `calculate_tab_total` - somar pedidos e aplicar taxas
  - `process_split_payment` - múltiplos métodos de pagamento
- [ ] **Task 2.2.2:** Validação: pagamento parcial não permitido
  ```rust
  if payment_amount < tab_total {
      return Err(AppError::UnprocessableEntity(
          "Partial payment not allowed".into()
      ));
  }
  ```
- [ ] **Task 2.2.3:** Validação: consumo mínimo
  ```rust
  if tab_total < tenant.minimum_consumption {
      return Err(AppError::UnprocessableEntity(
          format!("Minimum consumption R$ {} not met", tenant.minimum_consumption)
      ));
  }
  ```
- [ ] **Task 2.2.4:** Integração com gateways (mock inicial)
  - PIX (QR code + callback)
  - Cartão (mock Stone/Rede)
  - Dinheiro (direto)

#### Etapa 2.3: Controller e Routes (1 dia)

- [ ] **Task 2.3.1:** Implementar `src/controllers/payment_controller.rs`
  - `create_payment` - POST /tabs/:id/payments
  - `get_payment` - GET /payments/:id
  - `list_payments` - GET /tabs/:id/payments
  - `cancel_payment` - DELETE /payments/:id
- [ ] **Task 2.3.2:** Criar rotas em `src/routes/payments.rs`
  - Aplicar middlewares: auth, tenant
  - Permissões: cashier, manager, admin
- [ ] **Task 2.3.3:** Atualizar `src/routes/mod.rs` e `src/main.rs`

#### Etapa 2.4: Testes (2 dias)

- [ ] **Task 2.4.1:** Criar `backend/tests/payment_http_tests.rs`
  - Módulos: crud_tests, tenant_isolation_tests, permission_tests
  - auth_tests, validation_tests, error_tests
  - business_rules_tests (pagamento parcial, consumo mínimo)
- [ ] **Task 2.4.2:** Implementar testes de integração
  - Tab → Order → Payment (fluxo completo)
  - Split payment (múltiplos métodos)
  - Refund (estorno)

**Arquivos Criados/Modificados:**
```
backend/migrations/20260115000001_create_payments.sql (novo)
backend/src/models/payment.rs (novo)
backend/src/repositories/payment_repository.rs (novo)
backend/src/services/payment_service.rs (novo)
backend/src/controllers/payment_controller.rs (novo)
backend/src/routes/payments.rs (novo)
backend/fixtures/013_payments.sql (novo)
backend/tests/payment_http_tests.rs (novo)
docs/api/payments.md (novo)
```

**Critérios de Aceitação:**
- [ ] Migration roda sem erros
- [ ] Todos os testes HTTP passam
- [ ] Pagamento parcial é bloqueado
- [ ] Consumo mínimo é validado
- [ ] Documentação API completa

---

### Fase 3: Fechamento Automático de Sessão 🟡

**Objetivo:** Sessão fecha automaticamente quando todas as tabs estão pagas

**Duração Estimada:** 2-3 dias  
**Prioridade:** Alta  
**Bloqueadores:** Fase 2 (Payments) deve estar completa

#### Tarefas

- [ ] **Task 3.1:** Adicionar campo `auto_close_enabled` em `units` table
  - Migration: `ALTER TABLE units ADD auto_close_enabled BOOLEAN DEFAULT true`
- [ ] **Task 3.2:** Implementar domain event `TabPaid`
  ```rust
  pub enum DomainEvent {
      TabPaid { tab_id: Uuid, session_id: Uuid },
      // ...
  }
  ```
- [ ] **Task 3.3:** Event listener em `PaymentService`
  ```rust
  async fn on_tab_paid(&self, session_id: Uuid) -> Result<()> {
      if self.all_tabs_paid(session_id).await? {
          self.session_service.close_session(session_id).await?;
      }
      Ok(())
  }
  ```
- [ ] **Task 3.4:** Query: verificar se todas tabs da sessão estão pagas
  ```rust
  async fn all_tabs_paid(&self, session_id: Uuid) -> Result<bool> {
      let result = sqlx::query!(
          r#"
          SELECT COUNT(*) as unpaid_count
          FROM tabs
          WHERE session_id = $1 AND status != 'paid'
          "#,
          session_id
      )
      .fetch_one(&self.pool)
      .await?;
      Ok(result.unpaid_count == 0)
  }
  ```
- [ ] **Task 3.5:** Testes de integração
  - Criar sessão → 2 tabs → pagar tab 1 (sessão não fecha)
  - Pagar tab 2 → sessão fecha automaticamente
  - Configurar unit com `auto_close_enabled = false` → sessão não fecha

**Arquivos Afetados:**
```
backend/migrations/20260116000001_add_auto_close_sessions.sql (novo)
backend/src/services/payment_service.rs (modificar)
backend/src/services/session_service.rs (modificar)
backend/tests/session_auto_close_tests.rs (novo)
```

**Critérios de Aceitação:**
- [ ] Sessão fecha automaticamente quando todas tabs pagas
- [ ] Configuração por unidade funciona
- [ ] Testes cobrem todos os cenários

---

### Fase 4: Testes de Robustez 🟡

**Objetivo:** Garantir sistema robusto em condições adversas

**Duração Estimada:** 3-4 dias  
**Prioridade:** Alta  
**Bloqueadores:** Fases 1-3 completas

#### Etapa 4.1: Concorrência (2 dias)

- [ ] **Task 4.1.1:** Identificar operações críticas que precisam de locks
  - Merge de tabs
  - Transfer items
  - Criação de sessão em mesa
  - Atualização de status
- [ ] **Task 4.1.2:** Implementar locks pessimistas com `SELECT FOR UPDATE`
  ```rust
  let tab = sqlx::query_as!(
      Tab,
      "SELECT * FROM tabs WHERE id = $1 FOR UPDATE",
      tab_id
  )
  .fetch_one(&pool)
  .await?;
  ```
- [ ] **Task 4.1.3:** Testes de concorrência
  ```rust
  #[tokio::test]
  async fn test_concurrent_merge_tabs() {
      // Spawn 10 threads tentando merge simultâneo
      // Apenas 1 deve suceder
  }
  ```
- [ ] **Task 4.1.4:** Criar arquivo `backend/tests/concurrency_tests.rs`

#### Etapa 4.2: Idempotência (1 dia)

- [ ] **Task 4.2.1:** Adicionar `idempotency_key` em operações críticas
  - POST /tabs
  - POST /orders
  - POST /payments
- [ ] **Task 4.2.2:** Implementar middleware de idempotência
  ```rust
  // Verificar se operação já foi executada
  if let Some(cached) = redis.get(idempotency_key).await? {
      return Ok(cached);
  }
  ```
- [ ] **Task 4.2.3:** Testes
  - POST repetido retorna mesmo resultado
  - 2ª chamada não cria duplicata

#### Etapa 4.3: Rollback (1 dia)

- [ ] **Task 4.3.1:** Identificar operações que precisam de transações
  - Merge de tabs (3+ queries)
  - Transfer items (2+ queries)
  - Split item (3+ queries)
- [ ] **Task 4.3.2:** Implementar transações com savepoints
  ```rust
  let mut tx = pool.begin().await?;
  
  // Operação 1
  sqlx::query!(...).execute(&mut *tx).await?;
  
  // Operação 2 (pode falhar)
  if let Err(e) = sqlx::query!(...).execute(&mut *tx).await {
      tx.rollback().await?;
      return Err(e);
  }
  
  tx.commit().await?;
  ```
- [ ] **Task 4.3.3:** Testes de falha parcial
  - Simular erro na 2ª query de merge
  - Validar que nada foi modificado (rollback)

**Arquivos Criados/Modificados:**
```
backend/tests/concurrency_tests.rs (novo)
backend/tests/idempotency_tests.rs (novo)
backend/tests/rollback_tests.rs (novo)
backend/src/middleware/idempotency.rs (novo)
backend/src/repositories/*.rs (modificar - adicionar FOR UPDATE)
```

**Critérios de Aceitação:**
- [ ] Testes de concorrência passam 100%
- [ ] Operações são idempotentes
- [ ] Rollback funciona corretamente

---

### Fase 5: Otimizações 🟢

**Objetivo:** Melhorar performance e escalabilidade

**Duração Estimada:** 4-5 dias  
**Prioridade:** Média  
**Bloqueadores:** Nenhum (pode ser feito em paralelo)

#### Etapa 5.1: Queries (2 dias)

- [ ] **Task 5.1.1:** Audit de queries com EXPLAIN ANALYZE
  ```sql
  EXPLAIN ANALYZE SELECT * FROM tabs WHERE session_id = '...';
  ```
- [ ] **Task 5.1.2:** Identificar queries N+1
  - Exemplo: buscar tabs → para cada tab buscar pedidos
  - Solução: usar JOIN
  ```rust
  sqlx::query_as!(
      TabWithOrders,
      r#"
      SELECT t.*, o.* FROM tabs t
      LEFT JOIN orders o ON o.tab_id = t.id
      WHERE t.session_id = $1
      "#,
      session_id
  )
  ```
- [ ] **Task 5.1.3:** Adicionar índices compostos
  ```sql
  CREATE INDEX idx_tabs_session_status ON tabs(session_id, status);
  CREATE INDEX idx_orders_tab_status ON orders(tab_id, status);
  ```
- [ ] **Task 5.1.4:** Benchmark antes/depois
  ```bash
  cargo bench --bench queries
  ```

#### Etapa 5.2: Caching (2 dias)

- [ ] **Task 5.2.1:** Setup Redis
  - Adicionar dependency `redis = "0.24"`
  - Configurar em `AppState`
- [ ] **Task 5.2.2:** Cache de sessões ativas
  ```rust
  // Key: session:{id}
  // TTL: 1 hora
  let session = redis.get(key).await?
      .unwrap_or_else(|| db.find_session(id).await?);
  ```
- [ ] **Task 5.2.3:** Cache de tokens JWT
  ```rust
  // Key: token:{user_id}
  // TTL: tempo do token
  ```
- [ ] **Task 5.2.4:** Invalidação em atualizações
  ```rust
  redis.del(format!("session:{}", id)).await?;
  ```

#### Etapa 5.3: Rate Limiting (1 dia)

- [ ] **Task 5.3.1:** Implementar middleware
  ```rust
  // lib: tower-governor
  let governor_conf = Box::new(
      GovernorConfigBuilder::default()
          .per_second(10)
          .burst_size(20)
          .finish()
          .unwrap(),
  );
  ```
- [ ] **Task 5.3.2:** Rate limit por IP
- [ ] **Task 5.3.3:** Rate limit por tenant
- [ ] **Task 5.3.4:** Headers de rate limit
  ```
  X-RateLimit-Limit: 100
  X-RateLimit-Remaining: 95
  X-RateLimit-Reset: 1609459200
  ```

**Arquivos Criados/Modificados:**
```
backend/migrations/20260120000001_add_composite_indexes.sql (novo)
backend/src/cache/redis.rs (novo)
backend/src/middleware/rate_limit.rs (novo)
backend/benches/queries.rs (novo)
Cargo.toml (adicionar redis, tower-governor)
```

**Critérios de Aceitação:**
- [ ] Queries 50% mais rápidas (benchmark)
- [ ] Cache hit rate > 80%
- [ ] Rate limiting funciona

---

### Fase 6: Observabilidade 🟢

**Objetivo:** Facilitar debugging e monitoramento

**Duração Estimada:** 3-4 dias  
**Prioridade:** Média  
**Bloqueadores:** Nenhum

#### Etapa 6.1: Logging Estruturado (2 dias)

- [ ] **Task 6.1.1:** Adicionar dependencies
  ```toml
  tracing = "0.1"
  tracing-subscriber = "0.3"
  tracing-opentelemetry = "0.22"
  ```
- [ ] **Task 6.1.2:** Substituir println! por tracing
  ```rust
  // Antes
  println!("Creating tab {}", tab_id);
  
  // Depois
  tracing::info!(tab_id = %tab_id, "Creating tab");
  ```
- [ ] **Task 6.1.3:** Correlation IDs
  ```rust
  let correlation_id = Uuid::new_v4();
  tracing::Span::current().record("correlation_id", &correlation_id.to_string());
  ```
- [ ] **Task 6.1.4:** JSON output para produção
  ```rust
  tracing_subscriber::fmt()
      .json()
      .with_target(true)
      .with_level(true)
      .init();
  ```

#### Etapa 6.2: Métricas (1 dia)

- [ ] **Task 6.2.1:** Setup Prometheus exporter
  ```toml
  prometheus = "0.13"
  axum-prometheus = "0.4"
  ```
- [ ] **Task 6.2.2:** Métricas de negócio
  ```rust
  gauge!("tabs.active", active_count);
  histogram!("orders.preparation_time", prep_time);
  counter!("payments.total", 1);
  ```
- [ ] **Task 6.2.3:** Métricas técnicas (automático via axum-prometheus)
  - Latência de requests
  - Taxa de erros
  - Throughput

#### Etapa 6.3: Health Checks (1 dia)

- [ ] **Task 6.3.1:** Endpoint `/health`
  ```rust
  pub async fn health_check(State(state): State<AppState>) -> impl IntoResponse {
      let db_ok = state.pool.acquire().await.is_ok();
      let redis_ok = state.redis.ping().await.is_ok();
      
      if db_ok && redis_ok {
          (StatusCode::OK, "healthy")
      } else {
          (StatusCode::SERVICE_UNAVAILABLE, "unhealthy")
      }
  }
  ```
- [ ] **Task 6.3.2:** Endpoint `/readiness`
- [ ] **Task 6.3.3:** Endpoint `/metrics` (Prometheus)

**Arquivos Criados/Modificados:**
```
backend/src/observability/tracing.rs (novo)
backend/src/observability/metrics.rs (novo)
backend/src/routes/health.rs (novo)
backend/src/main.rs (modificar - setup tracing)
```

**Critérios de Aceitação:**
- [ ] Logs estruturados em JSON
- [ ] Métricas expostas em /metrics
- [ ] Health checks funcionam

---

## 3. Métricas de Sucesso

### Fase 1-3 (Foundation)
- [ ] 100% dos testes de integração Tab-Orders passando
- [ ] Módulo Payments completo e testado
- [ ] Fechamento automático de sessão funciona

### Fase 4 (Robustez)
- [ ] Zero race conditions em testes de concorrência
- [ ] 100% de idempotência em operações críticas
- [ ] Rollback funciona em 100% dos casos de falha

### Fase 5 (Performance)
- [ ] 50% de melhoria em latência de queries
- [ ] Cache hit rate > 80%
- [ ] Rate limiting previne abuso

### Fase 6 (Observabilidade)
- [ ] 100% dos logs são estruturados
- [ ] Métricas de negócio expostas
- [ ] Health checks respondem em < 100ms

---

## 4. Riscos e Mitigações

| Risco | Probabilidade | Impacto | Mitigação |
|-------|---------------|---------|-----------|
| Payments atrasa cronograma | Média | Alto | Começar imediatamente, priorizar MVP |
| Race conditions complexas | Alta | Médio | Testes extensivos, code review rigoroso |
| Cache invalidation bugs | Média | Médio | Testes de integração, TTL conservador |
| Performance degradation | Baixa | Alto | Benchmark contínuo, EXPLAIN ANALYZE |

---

## 5. Próximos Passos

### Ação Imediata (Esta Semana)

1. **Revisar e aprovar este plano** com stakeholders
2. **Criar branch** `feat/tab-order-integration`
3. **Iniciar Fase 1** - Testes de integração Tab-Orders
4. **Atualizar STATUS.md** com progresso diário

### Pergunta para o Time

**Qual fase devemos priorizar após a Fase 1?**

- **Opção A:** Fase 2 (Payments) - Crítico para MVP
- **Opção B:** Fase 4 (Robustez) - Prevenir bugs em produção
- **Opção C:** Fase 5 (Performance) - Otimizar antes de escalar

**Recomendação:** Opção A (Payments) → depois B (Robustez) → depois C (Performance)

---

## 6. Referências

- [TEST_COVERAGE_GAPS.md](./TEST_COVERAGE_GAPS.md)
- [TESTING_GUIDELINES.md](../backend/tests/TESTING_GUIDELINES.md)
- [PRD.md](./PRD.md)
- [STATUS.md](./STATUS.md)
- [DEVELOPMENT_GUIDELINES.md](./DEVELOPMENT_GUIDELINES.md)

---

**Documento vivo:** Atualizar conforme progresso e descobertas
