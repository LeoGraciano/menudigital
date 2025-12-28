# Status do Projeto - Menu Digital

**Atualizado em:** 27/12/2025

## Backend (Rust + Axum)

### Implementado e Funcionando

| Componente | Model | Repository | Service | Controller | Routes | Testes |
|------------|-------|------------|---------|------------|--------|--------|
| **Tenants** | OK | OK | OK | OK | OK | OK |
| **Units** | OK | OK | OK | OK | OK | OK |
| **Users** | OK | OK | OK | OK | OK | OK |
| **Auth (JWT)** | OK | - | OK | OK | OK | OK |
| **Tables** | OK | OK | OK | OK | OK | OK |
| **Areas** | OK | OK | OK | OK | OK | OK |

### Pendente de Implementacao

| Componente | Status |
|------------|--------|
| **Categories** | Nao iniciado |
| **Menu Items** | Nao iniciado |
| **Tabs/Comandas** | Nao iniciado |
| **Orders** | Nao iniciado |
| **Rotas Publicas (QR)** | Nao iniciado |
| **Table Sessions** | Removido (recriar quando necessario) |

### Infraestrutura

| Item | Status |
|------|--------|
| Migrations | OK (todas criadas) |
| Fixtures | OK (dados de teste) |
| Docker Compose | OK (dev + test) |
| Domain Events | Parcial (apenas TableEvents) |

### Notas

1. **Codigo morto removido**: Foram removidos services, handlers e models que nao estavam conectados a nenhuma rota.

2. **Warnings**: Existem ~68 warnings de dead_code que sao funcoes auxiliares nos repositorios. Serao removidas ou usadas conforme necessidade.

3. **Testes**: Requerem PostgreSQL rodando (Docker). Codigo compila mas testes de integracao precisam do banco.

## Proximos Passos

1. Implementar CRUD de Categories (com model, repo, service, controller, routes, testes)
2. Implementar CRUD de Menu Items
3. Implementar rotas publicas para acesso via QR Code
4. Implementar sistema de Tabs/Comandas
5. Implementar sistema de Orders

## Comandos Uteis

```bash
# Formatar codigo
cargo fmt

# Verificar lint
cargo clippy

# Compilar
cargo build

# Rodar testes (requer PostgreSQL)
docker-compose -f docker-compose.test.yml up -d postgres
cargo test
```
