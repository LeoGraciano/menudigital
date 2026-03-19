# Testes em Container Isolado - Menu Digital

**Padrão:** Dioxus 0.7  
**Ambiente:** Docker Containers Isolados  
**Fixtures:** Carregadas Automaticamente

---

## 🎯 Princípios

1. **Todos os testes rodam em containers isolados**
2. **Fixtures carregadas automaticamente**
3. **Banco de dados em tmpfs (não persiste)**
4. **Scripts padronizados (.sh apenas)**

---

## 🐳 Arquitetura

```
┌─────────────────────────────────────────────────┐
│  Docker Compose Test Network (test-network)    │
│                                                 │
│  ┌──────────────┐  ┌──────────────┐           │
│  │  PostgreSQL  │  │  Migrations  │           │
│  │              │  │              │           │
│  │  - tmpfs     │  │  - Executa   │           │
│  │  - Isolado   │  │    migrations│           │
│  │  - Porta não │  │    automatic.│           │
│  │    exposta   │  │              │           │
│  └──────────────┘  └──────────────┘           │
│           │                │                   │
│           └────────┬────────┘                  │
│                    │                           │
│           ┌────────▼────────┐                  │
│           │  Test Container │                  │
│           │                  │                  │
│           │  - Unit tests    │                  │
│           │  - Component tests│                 │
│           │  - Integration    │                  │
│           │  - Load fixtures  │                  │
│           └──────────────────┘                  │
└─────────────────────────────────────────────────┘
```

---

## 📋 Fluxo de Execução

### 1. Preparação

```bash
./scripts/test.sh
```

**O que acontece:**

1. ✅ Verifica Docker disponível
2. ✅ Constrói imagens se necessário
3. ✅ Cria rede isolada (`test-network`)

### 2. Inicialização de Serviços

**PostgreSQL:**
- Container isolado
- Banco em tmpfs (não persiste)
- Porta não exposta
- Healthcheck configurado

**Migrations:**
- Executa automaticamente após PostgreSQL estar pronto
- Aplica todas as migrations de `migrations/`

### 3. Carregamento de Fixtures

**Automático via `run-tests-container.sh`:**

```bash
# Aguarda banco estar pronto
until pg_isready -h postgres -U menudigital_test -d menudigital_test; do
  sleep 1
done

# Carrega fixtures
for fixture in /app/fixtures/*.sql; do
  psql -h postgres -U menudigital_test -d menudigital_test -f "$fixture"
done
```

**Fixtures disponíveis:**
- `001_tenants.sql`
- `002_units.sql`
- `003a_users.sql`
- `003b_tenant_personas.sql`
- `003c_user_invites.sql`
- `003d_user_personas.sql`
- `004_categories.sql`
- `005_menu_items.sql`
- `006_tables_areas.sql`
- `007_customizations.sql`
- `008_table_sessions.sql`
- `009_tabs.sql`
- `009_tags.sql`
- `010_orders.sql`
- `011_order_items.sql`
- `012_kds.sql`
- `013_landing_page.sql`
- `014_payments.sql`

### 4. Execução de Testes

**Ordem de execução:**

1. ✅ Testes Unitários (`cargo test --lib`)
2. ✅ Testes de Componentes (`cargo test --test components_tests`)
3. ✅ Testes de Integração (`cargo test --test integration_tests -- --ignored`)

### 5. Limpeza

**Após conclusão:**
- ✅ Containers removidos automaticamente
- ✅ Volumes limpos
- ✅ Rede isolada removida

---

## 🔧 Configuração

### docker-compose.test.yml

```yaml
services:
  postgres:
    tmpfs:
      - /var/lib/postgresql/data  # Não persiste
    
  test:
    volumes:
      - ./fixtures:/app/fixtures:ro  # Fixtures montadas
    depends_on:
      postgres:
        condition: service_healthy
      migrations:
        condition: service_completed_successfully
```

### run-tests-container.sh

Script interno do container que:
1. ✅ Aguarda banco estar pronto
2. ✅ Verifica migrations
3. ✅ **Carrega fixtures automaticamente**
4. ✅ Executa todos os testes
5. ✅ Retorna código de saída apropriado

---

## 🚀 Comandos

### Executar Todos os Testes

```bash
./scripts/test.sh
```

### Testes Específicos

```bash
# Apenas unitários
./scripts/test.sh --unit

# Apenas componentes
./scripts/test.sh --components

# Apenas integração
./scripts/test.sh --integration
```

### Cobertura

```bash
./scripts/generate-coverage.sh
```

**O que faz:**
1. ✅ Cria container isolado
2. ✅ Carrega fixtures automaticamente
3. ✅ Executa testes com cobertura
4. ✅ Gera relatório HTML
5. ✅ Copia relatório para `coverage/`

### Limpeza

```bash
# Limpar e reconstruir
./scripts/test.sh --clean

# Ou via Docker Compose
docker-compose -f docker-compose.test.yml down -v
```

---

## ✅ Vantagens

### Isolamento Completo

- ✅ Banco de dados isolado (não afeta dev/prod)
- ✅ Dados em tmpfs (não persistem)
- ✅ Rede isolada
- ✅ Portas não expostas

### Automatização

- ✅ Migrations executadas automaticamente
- ✅ **Fixtures carregadas automaticamente**
- ✅ Containers limpos automaticamente
- ✅ Mesmo ambiente para todos os desenvolvedores

### Padronização

- ✅ Scripts .sh apenas (padrão Unix)
- ✅ Mesmo comando em qualquer sistema
- ✅ Docker como única dependência

---

## 🐛 Debug

### Manter Containers para Debug

```bash
# Executar e manter container
docker-compose -f docker-compose.test.yml run --rm test bash

# Dentro do container:
psql -h postgres -U menudigital_test -d menudigital_test
```

### Ver Logs

```bash
docker-compose -f docker-compose.test.yml logs test
docker-compose -f docker-compose.test.yml logs postgres
```

### Verificar Fixtures

```bash
# Dentro do container de teste
psql -h postgres -U menudigital_test -d menudigital_test -c "SELECT COUNT(*) FROM users;"
```

---

## 📊 Status

| Item | Status |
|------|--------|
| Containers isolados | ✅ |
| Fixtures automáticas | ✅ |
| Scripts .sh padronizados | ✅ |
| Banco tmpfs | ✅ |
| Migrations automáticas | ✅ |
| Limpeza automática | ✅ |

---

## 📚 Referências

- [Guia Completo de Testes](TESTING_DIOXUS_0.7.md)
- [Como Executar Testes](COMO_EXECUTAR_TESTES.md)
- [README de Testes](../tests/README.md)

---

**Última atualização:** 19/01/2026
