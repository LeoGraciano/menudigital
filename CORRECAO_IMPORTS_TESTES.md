# Correção de Imports nos Testes de Integração

**Data:** 2026-01-20  
**Status:** ✅ **CORRIGIDO**

---

## Problema Identificado

Os testes de integração estavam usando `crate::server::*` e `crate::shared::*`, mas quando compilamos testes com `cargo test --test integration_tests`, o `crate` se refere ao crate de teste, não ao crate principal (`menudigital`).

**Erro:**
```
error[E0433]: failed to resolve: unresolved import
help: a similar path exists: `dioxus::server`
```

---

## Solução Aplicada

### Mudança de Imports

**Antes:**
```rust
use crate::server::functions::auth::login;
use crate::server::models::order::UpdateOrderStatusRequest;
use crate::shared::models::order::CreateOrderRequest;
```

**Depois:**
```rust
use menudigital::server::functions::auth::login;
use menudigital::server::models::order::UpdateOrderStatusRequest;
use menudigital::shared::models::order::CreateOrderRequest;
```

### Exceção: Módulo `common`

O módulo `common` está em `tests/common`, não em `src`, então continua usando `crate::common::*`:

```rust
use crate::common::server_helpers::create_test_pool; // ✅ Correto
```

---

## Arquivos Corrigidos

1. ✅ `tests/integration/order_service_tests.rs`
2. ✅ `tests/integration/tab_order_integration_tests.rs`
3. ✅ `tests/integration/restaurant_flow_tests.rs`
4. ✅ `tests/integration/bar_pub_flow_tests.rs`
5. ✅ `tests/integration/kds_flow_tests.rs`
6. ✅ `tests/integration/repository_tests.rs`

---

## Padrão de Import Correto

Para testes de integração:

```rust
// Módulos do crate principal
use menudigital::server::*;
use menudigital::shared::*;

// Módulos de teste (common)
use crate::common::*;
```

---

**Status:** ✅ Todos os imports corrigidos. Sistema deve compilar corretamente agora.
