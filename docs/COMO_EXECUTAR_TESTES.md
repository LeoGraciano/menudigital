# Como Executar Testes - Menu Digital

**Última atualização:** 19/01/2026

---

## 🚀 Início Rápido

### ✅ Abordagem Recomendada: Containers Isolados

**Todos os testes de integração são executados em containers Docker isolados.**

```bash
# Windows
./scripts/test.sh

# Linux/Mac
./scripts/test.sh
```

**Vantagens:**
- ✅ Ambiente completamente isolado (não usa banco real)
- ✅ Padronizado para todos os desenvolvedores
- ✅ Dados em tmpfs (não persistem após testes)
- ✅ Migrations e fixtures executados automaticamente
- ✅ Mesmo comando em qualquer sistema operacional

---

## 📋 Tipos de Testes

### 1. Testes Unitários (Rápidos, sem banco)

**Executar:**
```bash
cargo test --lib
```

**Ou via script:**
```bash
./scripts/test.sh --unit
```

**Características:**
- ✅ Rápidos (< 1 segundo cada)
- ✅ Não requerem I/O (banco, rede)
- ✅ Testam lógica isolada
- ✅ Executam sempre com `cargo test`

---

### 2. Testes de Integração (Container Isolado)

**Executar:**
```bash
# Windows
./scripts/test.sh -Integration

# Linux/Mac
./scripts/test.sh --integration
```

**Ou diretamente com Docker Compose:**
```bash
docker-compose -f docker-compose.test.yml run --rm test
```

**O que acontece:**
1. ✅ Container PostgreSQL isolado é criado (tmpfs, não persiste)
2. ✅ Migrations são executadas automaticamente
3. ✅ Fixtures são carregadas automaticamente
4. ✅ Testes são executados dentro do container
5. ✅ Containers são removidos após testes

**Características:**
- ✅ Ambiente completamente isolado
- ✅ Não afeta banco de desenvolvimento
- ✅ Dados não persistem (tmpfs)
- ✅ Padronizado para todos

---

### 3. Todos os Testes

**Executar:**
```bash
# Windows
./scripts/test.sh

# Linux/Mac
./scripts/test.sh
```

**O que acontece:**
1. Executa testes unitários localmente
2. Executa testes de integração em container isolado
3. Limpa containers após conclusão

---

## 🔧 Comandos Úteis

### Limpar Ambiente de Teste

```bash
# Windows
./scripts/test.sh -Clean

# Linux/Mac
./scripts/test.sh --clean
```

**Ou manualmente:**
```bash
docker-compose -f docker-compose.test.yml down -v
```

---

### Ver Logs dos Testes

```bash
# Ver logs do container de teste
docker logs menudigital-test

# Ver logs do banco de teste
docker logs menudigital-postgres-test
```

---

### Executar Testes Específicos

**Dentro do container:**
```bash
# Executar apenas um teste específico
docker-compose -f docker-compose.test.yml run --rm test cargo test --test integration_tests -- --ignored test_database_connectivity

# Executar testes de um módulo
docker-compose -f docker-compose.test.yml run --rm test cargo test --test integration_tests -- --ignored auth
```

---

## 🏗️ Arquitetura do Ambiente de Teste

### Isolamento Completo

```
┌─────────────────────────────────────┐
│  Rede Isolada (test-network)       │
│                                     │
│  ┌──────────────┐  ┌─────────────┐ │
│  │  PostgreSQL  │  │   Test      │ │
│  │  (tmpfs)     │  │  Container  │ │
│  │              │  │             │ │
│  │  - Dados não │  │  - Executa  │ │
│  │    persistem │  │    testes   │ │
│  │  - Porta não │  │  - Migrations│ │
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
- ✅ Rede isolada (`test-network`)
- ✅ Banco em tmpfs (não persiste)
- ✅ Portas não expostas (isolamento completo)
- ✅ Containers removidos após testes

---

## 📊 Estrutura dos Testes

### Testes Unitários (Inline)

**Localização:** `src/**/*.rs` (dentro de módulos `#[cfg(test)]`)

**Exemplo:**
```rust
// src/server/services/jwt_service.rs
#[cfg(test)]
mod tests {
    #[test]
    fn test_generate_token() {
        // ...
    }
}
```

---

### Testes de Integração

**Localização:** `tests/integration/*.rs`

**Arquivos:**
- `auth_tests.rs` - Autenticação
- `database_tests.rs` - Estrutura do banco
- `endpoints_tests.rs` - Lógica de negócio
- `repository_tests.rs` - Repositórios
- `health_tests.rs` - Health checks

**Todos marcados com `#[ignore]`** - executados apenas em containers.

---

## 🐛 Troubleshooting

### Erro: "Container não encontrado"

**Solução:**
```bash
# Reconstruir imagens
docker-compose -f docker-compose.test.yml build

# Executar novamente
./scripts/test.sh  # ou ./scripts/test.sh
```

---

### Erro: "Banco de dados não está pronto"

**Solução:**
```bash
# Verificar se PostgreSQL está rodando
docker ps | grep menudigital-postgres-test

# Ver logs
docker logs menudigital-postgres-test

# Limpar e recriar
./scripts/test.sh -Clean
./scripts/test.sh
```

---

### Testes Muito Lentos

**Causas possíveis:**
- Primeira execução (build de imagens)
- Cache do Cargo não configurado

**Soluções:**
- Volume `cargo_cache` já está configurado
- Primeira execução pode demorar ~5-10 minutos
- Execuções subsequentes são mais rápidas

---

### Limpar Tudo e Começar do Zero

```bash
# Parar e remover tudo
docker-compose -f docker-compose.test.yml down -v

# Remover imagens
docker rmi menudigital-test 2>/dev/null || true

# Executar novamente
./scripts/test.sh
```

---

## 📝 Boas Práticas

### 1. Sempre Use Containers para Testes de Integração

✅ **Correto:**
```bash
./scripts/test.sh
```

❌ **Evitar:**
```bash
# Não configure banco local para testes
export TEST_DATABASE_URL="..."
cargo test -- --ignored
```

---

### 2. Limpe Após Testes

Os scripts fazem isso automaticamente, mas se você executar manualmente:

```bash
docker-compose -f docker-compose.test.yml down
```

---

### 3. Use Scripts Padronizados

✅ **Correto:**
```bash
./scripts/test.sh
```

❌ **Evitar:**
```bash
# Não execute docker-compose diretamente (a menos que necessário)
docker-compose -f docker-compose.test.yml run --rm test
```

---

## 🔗 Referências

- [Análise Honesta de Cobertura](ANALISE_HONESTA_TESTES.md) - Situação atual
- [Regras de Testes](TESTING_GUIDELINES.md) - Diretrizes
- [Resumo das Melhorias](RESUMO_MELHORIAS_TESTES.md) - Melhorias implementadas

---

## 📞 Suporte

Se encontrar problemas:

1. Verificar logs: `docker logs menudigital-test`
2. Limpar e recriar: `./scripts/test.sh -Clean`
3. Verificar Docker: `docker ps`
4. Abrir issue no repositório

---

**Última atualização:** 14/01/2026
