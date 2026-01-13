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

## Desenvolvimento

### Iniciar Ambiente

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
├── backend/           # API Axum (legado, sendo migrado)
├── frontend/          # Dioxus 0.7 Fullstack
├── shared/            # Tipos compartilhados
├── docs/              # Documentacao
└── scripts/           # Scripts de desenvolvimento
```

## Documentacao

- [Regras de Desenvolvimento](docs/DEVELOPMENT_GUIDELINES.md)
- [Regras de Testes](backend/tests/TESTING_GUIDELINES.md)
- [Status do Projeto](docs/STATUS.md)
