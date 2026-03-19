# Menu Digital

Sistema de gerenciamento para restaurantes e bares, 100% desenvolvido em Rust.

## Stack de Tecnologias

### Backend e Frontend (100% Rust)

| Tecnologia | Versao | Docker Image |
|------------|--------|--------------|
| **Rust** | 1.92+ (Edition 2024) | `rust:1.92-alpine` |
| **Dioxus** | 0.7 | - |
| **Axum** | 0.8 | - |
| **SQLx** | 0.8 | - |
| **Tokio** | 1.48 | - |
| **PostgreSQL** | 18 | `postgres:18-alpine` |

### Styling

| Tecnologia | Versao |
|------------|--------|
| **Tailwind CSS** | 4.x |

## Requisitos

- Docker Desktop
- Git

## Testes

### Executar Testes

```bash
# Todos os testes (container isolado)
./scripts/test.sh

# Apenas testes unitários
./scripts/test.sh --unit

# Apenas testes de componentes
./scripts/test.sh --components

# Apenas testes de integração
./scripts/test.sh --integration

# Gerar cobertura
./scripts/generate-coverage.sh
```

**Cobertura Atual:** ~50-60%
- ✅ 230 testes unitários
- ✅ 4 testes de componentes
- ⚠️ ~63 testes de integração

Para mais detalhes, veja [docs/COBERTURA_TESTES.md](docs/COBERTURA_TESTES.md)

---

## Desenvolvimento

### Iniciar Ambiente

**Windows (Git Bash) / Linux / Mac:**

```bash
# Iniciar sem fixtures (banco limpo)
./scripts/start-dev.sh

# Iniciar com fixtures (dados de teste)
./scripts/start-dev.sh --with-fixtures

# Rebuild das imagens
./scripts/start-dev.sh --build

# Rebuild com fixtures
./scripts/start-dev.sh --build --with-fixtures
```

**Nota:** No Windows, use Git Bash para executar os scripts `.sh`. Eles funcionam nativamente no Linux/Mac.

### URLs

| Servico | URL |
|---------|-----|
| Frontend | http://localhost:8080 |
| Backend API | http://localhost:3001 |
| PostgreSQL | localhost:5432 |

### Usuarios de Teste

| Tipo | Email | Senha |
|------|-------|-------|
| Super Admin | admin@menudigital.com | Test@123 |
| Restaurante | joao@bomsabor.com | Test@123 |
| Pub | patrick@pubirlandes.com | Test@123 |

### Comandos Uteis

```bash
# Ver logs
./scripts/start-dev.sh --logs

# Parar tudo
./scripts/start-dev.sh --stop

# Limpar e reiniciar do zero
./scripts/start-dev.sh --clean

# Apenas PostgreSQL
./scripts/start-dev.sh --db-only

# Carregar fixtures separadamente
./scripts/load-fixtures.sh
```

## Estrutura do Projeto

```
menudigital/
├── src/               # Dioxus 0.7 Fullstack (código ativo)
│   ├── server/        # Server Functions + lógica backend
│   ├── pages/         # Páginas/Views
│   ├── components/    # Componentes UI
│   └── stores/        # State management
├── tests/             # Testes (unit, component, integration)
├── fixtures/          # Dados de teste
├── migrations/        # Migrations do banco
├── docs/              # Documentação
└── scripts/           # Scripts de desenvolvimento
```

## Testes

### Executar Testes

**Todos os testes são executados em containers Docker isolados.**

```bash
# Todos os testes (container isolado)
./scripts/test.sh

# Apenas testes unitários
./scripts/test.sh --unit

# Apenas testes de componentes
./scripts/test.sh --components

# Apenas testes de integração
./scripts/test.sh --integration

# Gerar cobertura
./scripts/generate-coverage.sh
```

**Cobertura Atual:** ~50-60%
- ✅ 230 testes unitários
- ✅ 4 testes de componentes
- ⚠️ ~63 testes de integração

**Características:**
- ✅ Ambiente completamente isolado (não usa banco real)
- ✅ Padronizado para todos os desenvolvedores
- ✅ Dados em tmpfs (não persistem após testes)
- ✅ Migrations e fixtures executados automaticamente
- ✅ Rede isolada (zero conflitos com ambiente dev)

### Documentação de Testes

- [Como Executar Testes](docs/COMO_EXECUTAR_TESTES.md) - Guia completo passo a passo
- [Cobertura de Testes](docs/COBERTURA_TESTES.md) - Análise detalhada de cobertura
- [Testes em Container Isolado](docs/TESTES_CONTAINER_ISOLADO.md) - Arquitetura e isolamento
- [Padrão Dioxus 0.7](docs/TESTING_DIOXUS_0.7.md) - Padrão oficial de testes
- [Regras de Testes](docs/TESTING_GUIDELINES.md) - Diretrizes e boas práticas

## Documentacao

- [Regras de Desenvolvimento](docs/DEVELOPMENT_GUIDELINES.md)
- [Status do Projeto](docs/STATUS.md)
- [Arquitetura](docs/ARCHITECTURE.md)
- [PRD](docs/PRD.md)