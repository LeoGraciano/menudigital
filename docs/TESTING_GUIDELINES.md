# Regras de Testes - Menu Digital

Este documento define as regras, convenções e boas práticas para testes no projeto Menu Digital.

---

## Visão Geral

O projeto utiliza **Dioxus 0.7 Fullstack** com uma arquitetura unificada. Os testes são organizados em:

| Tipo | Localização | Propósito |
|------|-------------|-----------|
| **Unitários** | `src/**/mod.rs` (inline) | Lógica isolada sem I/O |
| **Integração** | `tests/*.rs` | Banco de dados, HTTP |
| **E2E** | `tests/e2e/*.rs` | Fluxos completos |

---

## Estrutura de Testes

### Testes Unitários (Inline)

Testes unitários ficam no mesmo arquivo do código, dentro de um módulo `#[cfg(test)]`:

```rust
// src/shared/models/order.rs

pub enum OrderStatus {
    Pending,
    Confirmed,
    // ...
}

impl OrderStatus {
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Delivered | Self::Cancelled | Self::Rejected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_terminal() {
        assert!(OrderStatus::Delivered.is_terminal());
        assert!(OrderStatus::Cancelled.is_terminal());
        assert!(!OrderStatus::Pending.is_terminal());
    }
}
```

### Organização por Módulo

Para arquivos com muitos testes, organize em submódulos:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    mod order_status {
        use super::*;

        #[test]
        fn test_display() { /* ... */ }

        #[test]
        fn test_from_str() { /* ... */ }

        #[test]
        fn test_transitions() { /* ... */ }
    }

    mod order_destination {
        use super::*;

        #[test]
        fn test_default() { /* ... */ }
    }
}
```

---

## O Que Testar

### Models (Shared)

Todo model em `src/shared/models/` DEVE ter testes para:

1. **Display/FromStr** - Conversão para/de string
2. **Serde** - Serialização/deserialização JSON
3. **Métodos de lógica** - `is_terminal()`, `can_transition_to()`, etc.
4. **Default** - Se implementar `Default`

```rust
#[test]
fn test_serde_roundtrip() {
    let status = OrderStatus::Pending;
    let json = serde_json::to_string(&status).unwrap();
    let parsed: OrderStatus = serde_json::from_str(&json).unwrap();
    assert_eq!(status, parsed);
}
```

### Services

Services em `src/server/services/` DEVEM ter testes para:

1. **Lógica de negócio** - Validações, cálculos
2. **Transições de estado** - Fluxos válidos e inválidos
3. **Casos de erro** - Inputs inválidos, estados inválidos

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> Config {
        Config {
            database_url: "postgres://test:test@localhost/test".to_string(),
            jwt_secret: "test_secret_for_testing".to_string(),
            // ...
        }
    }

    #[test]
    fn test_generate_and_verify_token() {
        let config = test_config();
        let user_id = Uuid::new_v4();
        
        let token = generate_access_token(&config, user_id, None, "manager").unwrap();
        let claims = verify_access_token(&config, &token).unwrap();
        
        assert_eq!(claims.sub, user_id);
    }
}
```

### JWT e Autenticação

Testes de segurança são CRÍTICOS:

```rust
#[test]
fn test_wrong_secret_fails() {
    let config = test_config();
    let token = generate_access_token(&config, Uuid::new_v4(), None, "manager").unwrap();
    
    let wrong_config = Config { jwt_secret: "wrong".to_string(), ..config };
    assert!(verify_access_token(&wrong_config, &token).is_err());
}

#[test]
fn test_refresh_token_rejected_as_access() {
    let config = test_config();
    let refresh = generate_refresh_token(&config, Uuid::new_v4(), None, "manager").unwrap();
    assert!(verify_access_token(&config, &refresh).is_err());
}
```

### Multi-Tenant Isolation

CRÍTICO: Todo teste que envolve dados DEVE verificar isolamento:

```rust
#[test]
fn test_user_denied_access_to_other_tenant() {
    let user_tenant = Uuid::new_v4();
    let other_tenant = Uuid::new_v4();
    
    let claims = Claims {
        tenant_id: Some(user_tenant),
        role: "manager".to_string(),
        // ...
    };
    
    assert!(validate_tenant_access(&claims, other_tenant).is_err());
}
```

---

## Testes Assíncronos

Para código assíncrono, use `#[tokio::test]`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_register_client() {
        let hub = KdsHub::new();
        let client_id = Uuid::new_v4();
        let unit_id = Uuid::new_v4();
        
        let _rx = hub.register_client(client_id, unit_id, Uuid::new_v4()).await;
        
        assert_eq!(hub.client_count().await, 1);
    }
}
```

---

## Fixtures e Helpers

### Test Config

Crie uma função helper para configuração de teste:

```rust
fn test_config() -> Config {
    Config {
        database_url: "postgres://test:test@localhost/test".to_string(),
        jwt_secret: "test_secret_key_for_jwt_testing_purposes_only".to_string(),
        jwt_access_expires_in: 900,
        jwt_refresh_expires_in: 604800,
        storage_path: "./storage".to_string(),
        host: "localhost".to_string(),
        port: 8080,
    }
}
```

### Test Claims

Para testes de autorização:

```rust
fn admin_claims(tenant_id: Uuid) -> Claims {
    Claims {
        sub: Uuid::new_v4(),
        tenant_id: Some(tenant_id),
        unit_id: None,
        role: "tenant_admin".to_string(),
        token_type: "access".to_string(),
        exp: chrono::Utc::now().timestamp() + 3600,
        iat: chrono::Utc::now().timestamp(),
    }
}

fn employee_claims(tenant_id: Uuid, unit_id: Uuid) -> Claims {
    Claims {
        sub: Uuid::new_v4(),
        tenant_id: Some(tenant_id),
        unit_id: Some(unit_id),
        role: "employee".to_string(),
        token_type: "access".to_string(),
        exp: chrono::Utc::now().timestamp() + 3600,
        iat: chrono::Utc::now().timestamp(),
    }
}
```

---

## Testes de Integração

Para testes que precisam de banco de dados, crie arquivos em `tests/`:

```rust
// tests/repository_tests.rs

use menudigital::server::repositories::*;
use sqlx::PgPool;

async fn setup_test_db() -> PgPool {
    let database_url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://test:test@localhost/menudigital_test".to_string());
    
    PgPool::connect(&database_url).await.unwrap()
}

#[tokio::test]
async fn test_create_and_find_order() {
    let pool = setup_test_db().await;
    let repo = OrderRepository::new(pool);
    
    // Test implementation...
}
```

---

## Comandos

### Testes Unitários (Rápidos, sem banco)

```bash
# Executar todos os testes unitários
cargo test --lib

# Executar testes de um módulo específico
cargo test shared::models::order

# Executar teste específico
cargo test test_is_terminal

# Com output detalhado
cargo test -- --nocapture
```

### Testes de Integração (Container Isolado)

```bash
# Todos os sistemas
./scripts/test.sh

# Apenas testes de integração
./scripts/test.sh --integration

# Apenas testes unitários
./scripts/test.sh --unit

# Apenas testes de componentes
./scripts/test.sh --components

# Via Docker Compose diretamente
docker-compose -f docker-compose.test.yml run --rm test
```

**Nota:** Testes de integração são executados em containers Docker isolados. Veja [COMO_EXECUTAR_TESTES.md](./COMO_EXECUTAR_TESTES.md) para mais detalhes.

---

## Cobertura Obrigatória

### Por Módulo

| Módulo | Cobertura Mínima |
|--------|------------------|
| `shared/models/*` | Display, FromStr, Serde, métodos de lógica |
| `server/services/jwt_service` | Geração, verificação, expiração, tipos de token |
| `server/services/auth_service` | Login, logout, refresh, validação de senha |
| `server/config` | Configurações por role/persona |

### Segurança (CRÍTICO)

Testes que DEVEM existir:

- [ ] Token com secret errado é rejeitado
- [ ] Refresh token não é aceito como access token
- [ ] Access token não é aceito como refresh token
- [ ] Usuário não acessa tenant de outro
- [ ] Usuário com unit_id não acessa outras units
- [ ] Super admin acessa qualquer tenant/unit
- [ ] Token expirado é rejeitado

---

## Padrões de Nomenclatura

```rust
// Padrão: test_<ação>_<cenário>
#[test]
fn test_display() { }

#[test]
fn test_from_str_valid() { }

#[test]
fn test_from_str_invalid() { }

#[test]
fn test_transition_pending_to_confirmed() { }

#[test]
fn test_user_denied_access_to_other_tenant() { }
```

---

## Checklist Antes do Commit

- [ ] Todos os testes passam (`cargo test`)
- [ ] Novos modelos têm testes de Display/FromStr/Serde
- [ ] Novos services têm testes de lógica
- [ ] Mudanças em auth/JWT têm testes de segurança
- [ ] Mudanças multi-tenant têm testes de isolamento

---

## CI/CD

Os testes são executados automaticamente no CI:

```yaml
# .github/workflows/test.yml
name: Tests
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo test --all-features
```

---

## Links Úteis

- [Rust Testing Documentation](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [Tokio Testing](https://tokio.rs/tokio/topics/testing)
- [Development Guidelines](./DEVELOPMENT_GUIDELINES.md)
- [Status do Projeto](./STATUS.md)
