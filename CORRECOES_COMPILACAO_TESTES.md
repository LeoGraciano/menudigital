# Correções de Compilação - Testes de Integração

**Data:** 2026-01-20  
**Status:** 🔄 **EM PROGRESSO**

---

## ✅ Correções Aplicadas

### 1. Anotações de Tipo Explícitas

Adicionadas anotações de tipo explícitas para chamadas de Server Functions:

**Arquivos corrigidos:**
- ✅ `tests/integration/order_service_tests.rs`
- ✅ `tests/integration/tab_order_integration_tests.rs`
- ✅ `tests/integration/restaurant_flow_tests.rs`
- ✅ `tests/integration/bar_pub_flow_tests.rs`
- ✅ `tests/integration/kds_flow_tests.rs`

**Mudança aplicada:**
```rust
// Antes:
let waiter_login = login(...).await;

// Depois:
let waiter_login: LoginResponse = login(...).await;
```

### 2. Imports Corrigidos

**Adicionados imports necessários:**

```rust
use crate::server::functions::auth::login;
use crate::server::functions::auth::LoginResponse;
use dioxus::prelude::*;  // Para ServerFnError
```

**Arquivos corrigidos:**
- ✅ `tests/integration/order_service_tests.rs`
- ✅ `tests/integration/tab_order_integration_tests.rs`
- ✅ `tests/integration/restaurant_flow_tests.rs`
- ✅ `tests/integration/bar_pub_flow_tests.rs`
- ✅ `tests/integration/kds_flow_tests.rs`

### 3. Correção de Imports em `kds_flow_tests.rs`

**Problema:** Imports faltando no topo do módulo

**Correção aplicada:**
```rust
use crate::common::server_helpers::create_test_pool;
use crate::server::functions::auth::login;
use crate::server::functions::auth::LoginResponse;
use sqlx::PgPool;
use uuid::Uuid;
```

---

## ⚠️ Pendências

### 1. Verificar se `ServerFnError` está disponível

**Problema:** `dioxus::prelude::ServerFnError` pode não estar disponível em testes

**Solução aplicada:** Usar `dioxus::prelude::*` para importar tudo necessário

### 2. Outros erros de compilação

Ainda podem existir outros erros de compilação que precisam ser corrigidos. Execute:

```bash
cargo check --features server --test integration_tests
```

---

## 📋 Próximos Passos

1. ✅ Adicionar anotações de tipo explícitas
2. ✅ Corrigir imports
3. ⚠️ Verificar se todos os erros foram resolvidos
4. ⚠️ Executar testes de integração após correções

---

## 🔍 Verificação

Para verificar o progresso:

```bash
# Contar erros restantes
cargo check --features server --test integration_tests 2>&1 | grep "error\[E" | wc -l

# Ver primeiros erros
cargo check --features server --test integration_tests 2>&1 | grep "error\[E" | head -10
```

---

**Status:** Correções aplicadas, verificação pendente.
