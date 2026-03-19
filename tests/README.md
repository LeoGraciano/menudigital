# Testes - Menu Digital

**Padrão:** Dioxus 0.7  
**Ambiente:** Containers Docker Isolados  
**Fixtures:** Carregadas Automaticamente

---

## 🚀 Início Rápido

```bash
# Executar todos os testes
./scripts/test.sh
```

**O que acontece:**
1. ✅ Cria container PostgreSQL isolado (tmpfs)
2. ✅ Executa migrations automaticamente
3. ✅ Carrega fixtures automaticamente
4. ✅ Executa todos os testes
5. ✅ Limpa containers após conclusão

---

## 📋 Tipos de Testes

### 1. Testes Unitários

**Localização:** `src/**/*.rs` (módulos `#[cfg(test)]`)

**Executar:**
```bash
./scripts/test.sh --unit
```

**Características:**
- ✅ Rápidos (< 1 segundo cada)
- ✅ Não requerem I/O
- ✅ Testam lógica isolada

### 2. Testes de Componentes

**Localização:** `tests/components/*.rs`

**Executar:**
```bash
./scripts/test.sh --components
```

**Características:**
- ✅ Usam `dioxus-ssr::render_element`
- ✅ Testam renderização de componentes
- ✅ Não requerem servidor

### 3. Testes de Integração

**Localização:** `tests/integration/*.rs`

**Executar:**
```bash
./scripts/test.sh --integration
```

**Características:**
- ✅ Requerem banco de dados
- ✅ Usam `#[cfg(feature = "server")]`
- ✅ Fixtures carregadas automaticamente
- ✅ Rodam em container isolado

---

## 🐳 Ambiente de Teste

### Container Isolado

```
┌─────────────────────────────────────┐
│  Container de Teste                 │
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

### Fixtures

Fixtures são carregadas automaticamente pelo `run-tests-container.sh`:

1. ✅ Aguarda banco estar pronto
2. ✅ Executa migrations
3. ✅ Carrega todos os arquivos `.sql` de `fixtures/`
4. ✅ Executa testes

**Localização:** `fixtures/*.sql`

---

## 📊 Cobertura de Código

### Gerar Relatório

```bash
./scripts/generate-coverage.sh
```

**Resultado:**
- Relatório HTML em `coverage/index.html`
- Containers limpos automaticamente

---

## 🔧 Comandos Úteis

### Executar Testes Específicos

```bash
# Todos os testes
./scripts/test.sh

# Apenas unitários
./scripts/test.sh --unit

# Apenas componentes
./scripts/test.sh --components

# Apenas integração
./scripts/test.sh --integration

# Limpar e reconstruir
./scripts/test.sh --clean
```

### Via Docker Compose

```bash
# Executar testes
docker-compose -f docker-compose.test.yml run --rm test

# Limpar ambiente
docker-compose -f docker-compose.test.yml down -v
```

### Debug

```bash
# Manter containers para debug
docker-compose -f docker-compose.test.yml run --rm test bash

# Ver logs
docker-compose -f docker-compose.test.yml logs test
```

---

## 📝 Estrutura de Testes

```
tests/
├── components/              # Testes de componentes Dioxus
│   ├── mod.rs
│   ├── ui_components.rs
│   └── layout_components.rs
├── integration/             # Testes de integração
│   ├── mod.rs
│   ├── auth_tests.rs
│   ├── database_tests.rs
│   ├── endpoints_tests.rs
│   ├── health_tests.rs
│   └── repository_tests.rs
├── common/                  # Utilitários compartilhados
│   └── mod.rs
├── components_tests.rs      # Entry point componentes
├── integration_tests.rs     # Entry point integração
├── persona_access_tests.rs
└── table_session_isolation_tests.rs
```

---

## ✅ Padrões Dioxus 0.7

### Feature Flags

```rust
#[cfg(feature = "server")]
mod server_tests {
    // Testes que usam sqlx, tokio, etc.
}
```

### Componentes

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

### Integração

```rust
#[cfg(feature = "server")]
mod server_tests {
    #[tokio::test]
    #[ignore] // Requer banco (rodam em container)
    async fn test_database() {
        // Fixtures já carregadas automaticamente
    }
}
```

---

## 🎯 Status Atual

| Tipo | Quantidade | Status |
|------|------------|--------|
| **Unitários** | 230 testes | ✅ Passando |
| **Componentes** | 4 testes | ✅ Passando |
| **Integração** | ~80 testes | ✅ Estrutura correta |

**Total:** 234+ testes

---

## 📚 Documentação

- [Guia Completo de Testes](../docs/TESTING_DIOXUS_0.7.md)
- [Como Executar Testes](../docs/COMO_EXECUTAR_TESTES.md)
- [Resumo de Testes](../docs/TESTING_SUMMARY.md)

---

**Última atualização:** 19/01/2026
