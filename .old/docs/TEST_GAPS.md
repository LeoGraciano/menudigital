# Lacunas de Teste Identificadas

**Data:** 2026-01-08  
**Contexto:** Bug encontrado onde `tenant_admin` sem `unit_id` não conseguia acessar `/cashier`

---

## Resumo do Bug

O usuário `joao@bomsabor.com` (tenant_admin) tem `unit_id = NULL` no banco de dados. Ao acessar `/cashier`, a página tentava usar esse `unit_id` nulo para buscar comandas, resultando no erro "Unidade não encontrada".

**Solução implementada:** Criado `UnitSwitcher` que permite admins (PlatformAdmin, TenantAdmin, TenantStaff) selecionar qual unidade visualizar.

---

## Lacunas Identificadas

### 1. Sem Testes para Server Functions do Cashier

**Arquivo:** `src/server/functions/cashier.rs`  
**Funções sem testes:**
- `get_cashier_tabs()`
- `get_cashier_tab_details()`
- `confirm_external_payment()`
- `reopen_tab()`
- `request_payment()`
- `update_tab_fees()`
- `process_payment()`
- `get_tab_payments()`
- `cancel_payment()`
- `close_tab_unpaid()`
- `get_tenant_units()` (nova)

**Testes necessários:**
- Verificar que cada função valida autenticação
- Verificar isolamento multi-tenant
- Verificar que admin sem unit_id pode funcionar com unit selecionado
- Verificar que employee só acessa sua própria unit

### 2. Sem Diretório de Testes de Integração

**Esperado:** `tests/*.rs` (conforme TESTING_GUIDELINES.md)  
**Realidade:** Diretório não existe

**Testes de integração necessários:**
- Testes HTTP que simulam requests reais
- Testes com banco de dados
- Testes de fluxo completo (login → acesso página → operação)

### 3. Sem Testes E2E

**Esperado:** `tests/e2e/*.rs`  
**Realidade:** Diretório não existe

**Testes E2E necessários:**
- Simular cada persona acessando cada endpoint
- Verificar fluxos completos de negócio

### 4. Validação de Acesso por Persona ✅ IMPLEMENTADO

**Implementação:** Guards de acesso por role e persona em todas as páginas protegidas.

**Guards disponíveis:**
- `use_auth_guard()` - Apenas autenticação
- `use_auth_guard_with_role(role)` - Requer role específico
- `use_auth_guard_with_persona(persona)` - Requer persona específica
- `use_auth_guard_with_personas(&[...])` - Requer qualquer das personas listadas

**Páginas protegidas:**
| Página | Guard | Quem pode acessar |
|--------|-------|-------------------|
| AdminCategories | `with_role("manager")` | Manager+ |
| AdminMenu | `with_role("manager")` | Manager+ |
| AdminUsers | `with_role("tenant_admin")` | TenantAdmin+ |
| AdminSettings | `with_role("tenant_admin")` | TenantAdmin+ |
| Cashier | `with_persona("cashier")` | Persona cashier, Manager+, Admin |
| KdsPanel | `with_personas(["kitchen", "bar"])` | Personas kitchen/bar, Manager+, Admin |
| KdsExpedition | `with_personas(["expeditor", "kitchen", "bar"])` | Personas, Manager+, Admin |
| Tables | `with_personas(["waiter", "reception"])` | Personas, Manager+, Admin |
| Orders | `with_persona("waiter")` | Persona waiter, Manager+, Admin |
| NewOrder | `with_persona("waiter")` | Persona waiter, Manager+, Admin |

**Cenários corrigidos:**
| Persona | unit_id | Esperado | Status |
|---------|---------|----------|--------|
| TenantAdmin | NULL | Selecionar unit | ✅ OK (UnitSwitcher) |
| TenantAdmin | Definido | Acesso direto | ✅ OK |
| Manager | Definido | Acesso direto | ✅ OK |
| Employee | Definido | Acesso direto | ✅ OK |
| Employee sem persona | Definido | Redirecionado | ✅ OK (Guard) |

---

## Plano de Correção

### Fase 1: Testes Unitários (Prioridade Alta) ✅ CONCLUÍDO

Adicionar bloco `#[cfg(test)]` em:
- [x] `src/server/functions/cashier.rs` - 22 testes adicionados
- [ ] `src/stores/unit_context.rs` - Pendente (componente Dioxus, difícil testar unitariamente)

### Fase 2: Testes de Integração (Prioridade Média) ✅ CONCLUÍDO

Estrutura criada:
```
tests/
├── common/
│   └── mod.rs          # Helpers, setup/teardown ✅
└── persona_access_tests.rs  # Testes de acesso por persona ✅ (9 testes)
```

### Fase 3: Testes E2E (Prioridade Baixa) - PENDENTE

Criar estrutura:
```
tests/e2e/
├── login_flow.rs       # Fluxo de login
├── cashier_flow.rs     # Fluxo do caixa
└── full_order_flow.rs  # Pedido completo
```

---

## Testes Críticos de Segurança (OBRIGATÓRIOS)

Conforme TESTING_GUIDELINES.md, os seguintes testes DEVEM existir:

- [x] Token com secret errado é rejeitado (jwt_service tests)
- [x] Refresh token não é aceito como access token (jwt_service tests)
- [x] Access token não é aceito como refresh token (jwt_service tests)
- [x] Usuário não acessa tenant de outro (jwt_service tests)
- [x] Usuário com unit_id não acessa outras units (jwt_service tests)
- [x] Super admin acessa qualquer tenant/unit (jwt_service tests)
- [x] Token expirado é rejeitado (jwt_service tests)

### Testes de Acesso por Persona ✅ IMPLEMENTADOS
- [x] TenantAdmin sem unit_id pode selecionar e acessar qualquer unit do seu tenant
- [x] Employee sem persona correta é redirecionado para dashboard
- [x] Manager/Admin tem acesso a todas as páginas operacionais
- [x] Employee com persona específica só acessa páginas permitidas

---

## Fixtures Relevantes

Os seguintes usuários existem nas fixtures para testes:

| Email | Role | unit_id | Pode acessar cashier? |
|-------|------|---------|----------------------|
| `admin@menudigital.com` | platform_admin | NULL | Sim (com UnitSwitcher) |
| `joao@bomsabor.com` | tenant_admin | NULL | Sim (com UnitSwitcher) |
| `maria@bomsabor.com` | manager | Definido | Sim (sua unit) |
| `pedro@bomsabor.com` | employee | Definido | Sim (sua unit) |
| `caixa@bomsabor.com` | employee | Definido | Sim (sua unit) |

---

## Comandos para Executar Testes

```bash
# Executar todos os testes (container isolado)
./scripts/test.sh  # Todos os sistemas
./scripts/test.sh  # Linux/Mac

# Apenas testes unitários
./scripts/test.sh --unit

# Apenas testes de integração
./scripts/test.sh --integration

# Executar testes de um módulo específico
cargo test server::functions::cashier

# Com output detalhado
cargo test -- --nocapture
```

---

## Referências

- [TESTING_GUIDELINES.md](./TESTING_GUIDELINES.md)
- [DEVELOPMENT_GUIDELINES.md](./DEVELOPMENT_GUIDELINES.md)
- [STATUS.md](./STATUS.md)
