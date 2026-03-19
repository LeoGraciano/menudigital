# Testes no Padrão Dioxus 0.7

**Última atualização:** 19/01/2026  
**Versão Dioxus:** 0.7

---

## 📋 Visão Geral

Este projeto segue o padrão oficial de testes do Dioxus 0.7, organizando testes em três categorias:

1. **Testes Unitários** - Lógica isolada (inline no código)
2. **Testes de Componentes** - Renderização de componentes Dioxus
3. **Testes de Integração** - Banco de dados e Server Functions

**IMPORTANTE:** Todos os testes rodam em containers Docker isolados com fixtures carregadas automaticamente.

---

## 🏗️ Estrutura de Testes

```
tests/
├── components/              # Testes de componentes Dioxus
│   ├── mod.rs
│   ├── ui_components.rs      # Testes de componentes UI
│   └── layout_components.rs  # Testes de componentes de layout
├── integration/              # Testes de integração (server-only)
│   ├── mod.rs
│   ├── auth_tests.rs
│   ├── database_tests.rs
│   ├── endpoints_tests.rs
│   ├── health_tests.rs
│   └── repository_tests.rs
├── common/                   # Utilitários compartilhados
│   └── mod.rs
├── components_tests.rs       # Entry point para testes de componentes
├── integration_tests.rs      # Entry point para testes de integração
├── persona_access_tests.rs
└── table_session_isolation_tests.rs
```

---

## 🧪 Tipos de Testes

### 1. Testes Unitários (Inline)

**Localização:** `src/**/*.rs` (dentro de módulos `#[cfg(test)]`)

**Características:**
- ✅ Rápidos (< 1 segundo cada)
- ✅ Não requerem I/O (banco, rede)
- ✅ Testam lógica isolada
- ✅ Executam sempre com `cargo test`

**Exemplo:**
```rust
// src/server/services/jwt_service.rs
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_token() {
        let config = test_config();
        let token = generate_access_token(&config, user_id, tenant_id, "manager").unwrap();
        assert!(!token.is_empty());
    }
}
```

**Executar:**
```bash
# Via container (recomendado)
./scripts/test.sh --unit

# Ou localmente
cargo test --lib
```

---

### 2. Testes de Componentes (Dioxus SSR)

**Localização:** `tests/components/*.rs`

**Características:**
- ✅ Testam renderização de componentes
- ✅ Usam `dioxus-ssr` para renderizar RSX
- ✅ Não requerem servidor rodando
- ✅ Validam estrutura HTML gerada
- ✅ Rodam em container isolado

**Exemplo:**
```rust
// tests/components/ui_components.rs
use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[test]
fn test_button_renders() {
    let button = rsx! {
        button {
            class: "btn btn-primary",
            "Click me"
        }
    };

    let rendered = render_element(button);
    
    assert!(rendered.contains("button"));
    assert!(rendered.contains("Click me"));
}
```

**Executar:**
```bash
# Via container (recomendado)
./scripts/test.sh --components

# Ou localmente
cargo test --test components_tests
```

---

### 3. Testes de Integração (Server-only)

**Localização:** `tests/integration/*.rs`

**Características:**
- ⚠️ Requerem banco de dados
- ⚠️ Usam `#[cfg(feature = "server")]`
- ⚠️ Maioria marcada com `#[ignore]`
- ✅ Testam fluxos completos
- ✅ Rodam em container isolado
- ✅ Fixtures carregadas automaticamente

**Exemplo:**
```rust
// tests/integration/auth_tests.rs
#[cfg(feature = "server")]
mod server_tests {
    use sqlx::PgPool;

    #[tokio::test]
    #[ignore]
    async fn test_user_exists() {
        let pool = create_test_pool().await?;
        // ... teste ...
    }
}
```

**Executar:**
```bash
# Via container (recomendado - com fixtures)
./scripts/test.sh --integration

# Ou via Docker Compose diretamente
docker-compose -f docker-compose.test.yml run --rm test
```

---

## 🐳 Ambiente de Teste Isolado

### Container Docker

Todos os testes rodam em containers Docker isolados:

```
┌─────────────────────────────────────┐
│  Container de Teste (Isolado)      │
│                                     │
│  ┌──────────────┐  ┌─────────────┐ │
│  │  PostgreSQL  │  │   Testes    │ │
│  │  (tmpfs)     │  │  Container  │ │
│  │              │  │             │ │
│  │  - Dados não │  │  - Unit     │ │
│  │    persistem │  │  - Component│ │
│  │  - Porta não │  │  - Integra  │ │
│  │    exposta   │  │  - Fixtures │ │
│  └──────────────┘  └─────────────┘ │
│                                     │
│  ┌──────────────┐                   │
│  │  Migrations  │                   │
│  │  Container   │                   │
│  └──────────────┘                   │
└─────────────────────────────────────┘
```

**Características:**
- ✅ Banco em tmpfs (não persiste após testes)
- ✅ Rede isolada (`test-network`)
- ✅ Portas não expostas
- ✅ Migrations executadas automaticamente
- ✅ **Fixtures carregadas automaticamente**

---

## 🚀 Como Executar Testes

### Todos os Testes (Recomendado)

```bash
./scripts/test.sh
```

**O que acontece:**
1. ✅ Cria container PostgreSQL isolado (tmpfs)
2. ✅ Executa migrations automaticamente
3. ✅ Carrega fixtures automaticamente
4. ✅ Executa todos os testes (unit + components + integration)
5. ✅ Limpa containers após conclusão

### Testes Específicos

```bash
# Apenas testes unitários
./scripts/test.sh --unit

# Apenas testes de componentes
./scripts/test.sh --components

# Apenas testes de integração
./scripts/test.sh --integration

# Limpar e reconstruir
./scripts/test.sh --clean
```

### Via Docker Compose Diretamente

```bash
# Executar todos os testes
docker-compose -f docker-compose.test.yml run --rm test

# Limpar ambiente
docker-compose -f docker-compose.test.yml down -v
```

---

## 📊 Cobertura de Código

### Gerar Relatório de Cobertura

```bash
./scripts/generate-coverage.sh
```

**O que acontece:**
1. ✅ Cria container isolado
2. ✅ Carrega fixtures automaticamente
3. ✅ Executa testes com cobertura
4. ✅ Gera relatório HTML em `coverage/index.html`
5. ✅ Limpa containers após conclusão

**Abrir relatório:**
```bash
# Abrir coverage/index.html no navegador
```

---

## 🔧 Configuração

### Cargo.toml

```toml
[dev-dependencies]
# Dioxus SSR para testes de componentes
dioxus-ssr = "0.7"
# Test utilities
tokio-test = "0.4"
```

### Feature Flags

Testes de integração usam `#[cfg(feature = "server")]` para garantir que:
- ✅ Não compilam para WASM
- ✅ Apenas executam quando feature `server` está ativa
- ✅ Seguem padrão oficial Dioxus 0.7

### Docker Compose Test

```yaml
services:
  postgres:
    # Banco isolado em tmpfs
    tmpfs:
      - /var/lib/postgresql/data
    
  test:
    volumes:
      - ./fixtures:/app/fixtures:ro  # Fixtures montadas
    # Fixtures carregadas automaticamente pelo run-tests-container.sh
```

---

## 📝 Padrões e Boas Práticas

### 1. Feature Flags

**✅ Correto:**
```rust
#[cfg(feature = "server")]
mod server_tests {
    // Testes que usam sqlx, tokio, etc.
}
```

**❌ Evitar:**
```rust
#[cfg(not(target_arch = "wasm32"))]
// Não usar mais - usar feature flags
```

### 2. Testes de Componentes

**✅ Correto:**
```rust
use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[test]
fn test_component() {
    let rsx = rsx! { button { "Click" } };
    let html = render_element(rsx);
    assert!(html.contains("button"));
}
```

### 3. Testes de Integração

**✅ Correto:**
```rust
#[cfg(feature = "server")]
mod server_tests {
    #[tokio::test]
    #[ignore] // Requer banco de dados (rodam em container)
    async fn test_database() {
        // Fixtures já carregadas automaticamente
        // ...
    }
}
```

### 4. Sempre Use Containers

**✅ Correto:**
```bash
./scripts/test.sh
```

**❌ Evitar:**
```bash
# Não executar testes localmente sem container
export TEST_DATABASE_URL="..."
cargo test -- --ignored
```

---

## 🎯 Cobertura Atual

| Tipo | Quantidade | Status | Execução |
|------|------------|--------|----------|
| **Unitários** | 230 testes | ✅ Passando | Container |
| **Componentes** | 4 testes | ✅ Passando | Container |
| **Integração** | ~80 testes | ✅ Estrutura correta | Container |

**Total:** 234+ testes

**Cobertura Estimada:** ~50-60%

---

## 📚 Referências

- [Dioxus 0.7 Testing Guide](https://dioxuslabs.com/learn/0.7/guides/testing/)
- [Dioxus Component Testing](https://dioxuslabs.com/learn/0.6/cookbook/testing)
- [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov)

---

## 🔄 Próximos Passos

1. ✅ Estrutura de testes no padrão Dioxus 0.7
2. ✅ Testes de componentes básicos
3. ✅ Todos os testes rodam em containers isolados
4. ✅ Fixtures carregadas automaticamente
5. ⚠️ Expandir testes de componentes (mais componentes UI)
6. ⚠️ Remover `#[ignore]` e configurar ambiente automatizado
7. ⚠️ Implementar testes E2E com Playwright
8. ⚠️ Configurar CI/CD para execução automática

---

**Última atualização:** 19/01/2026
