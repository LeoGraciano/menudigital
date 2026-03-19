# Scripts Disponíveis - Menu Digital

**Data:** 14/01/2026  
**Status:** ✅ Documentado

---

## 📋 Visão Geral

Todos os scripts são **`.sh` (Bash)** e funcionam em:
- ✅ **Linux** (nativo)
- ✅ **Mac** (nativo)
- ✅ **Windows** (via Git Bash)

**Não há necessidade de scripts `.ps1` separados!**

---

## 🚀 Scripts Principais

### 1. `start-dev.sh` - Desenvolvimento

Inicia ambiente de desenvolvimento com hot reload.

```bash
# Uso básico
./scripts/start-dev.sh                      # Inicia tudo (sem fixtures)
./scripts/start-dev.sh --with-fixtures      # Inicia tudo + carrega fixtures
./scripts/start-dev.sh --build              # Rebuild das imagens
./scripts/start-dev.sh --clean              # Limpa tudo e reinicia
./scripts/start-dev.sh --stop               # Para tudo
./scripts/start-dev.sh --logs               # Mostra logs
./scripts/start-dev.sh --db-only            # Apenas PostgreSQL
```

**Características:**
- Hot reload ativado (`dx serve`)
- Porta: **8080**
- Compose file: `docker-compose.dev.yml`
- Volumes montados para desenvolvimento

---

### 2. `start-prod.sh` - Produção

Inicia ambiente de produção (build otimizado).

```bash
# Uso básico
./scripts/start-prod.sh              # Inicia tudo
./scripts/start-prod.sh --build      # Rebuild das imagens
./scripts/start-prod.sh --clean      # Limpa volumes e reinicia
./scripts/start-prod.sh --stop       # Para tudo
./scripts/start-prod.sh --logs       # Mostra logs
```

**Características:**
- Build otimizado para produção
- Porta: **3000**
- Compose file: `docker-compose.yml`
- Sem hot reload (mais rápido)

---

### 3. `deploy.sh` - Deploy Completo

Executa pipeline completo: **Build → Testes → Deploy**

```bash
# Deploy completo (build + testes + start)
./scripts/deploy.sh deploy

# Deploy sem testes (apenas build + start)
./scripts/deploy.sh deploy --skip-tests

# Apenas build
./scripts/deploy.sh build

# Apenas testes
./scripts/deploy.sh test

# Apenas start (sem rebuild)
./scripts/deploy.sh start

# Parar tudo
./scripts/deploy.sh stop

# Ver logs
./scripts/deploy.sh logs

# Status dos containers
./scripts/deploy.sh status

# Limpar tudo
./scripts/deploy.sh clean
```

**Pipeline de Deploy:**
1. **Build** - Constrói imagem de produção
2. **Testes** - Executa testes em container isolado
3. **Start** - Inicia aplicação em produção

**Se os testes falharem, o deploy é abortado!**

---

## 🧪 Scripts de Teste

### 4. `test.sh` - Testes Isolados

Executa testes em container Docker isolado.

```bash
# Todos os testes
./scripts/test.sh

# Apenas testes unitários
./scripts/test.sh --unit

# Apenas testes de integração
./scripts/test.sh --integration

# Com cobertura
./scripts/test.sh --coverage

# Limpar ambiente
./scripts/test.sh --clean
```

**Características:**
- Ambiente completamente isolado
- Banco de dados temporário (tmpfs)
- Migrations e fixtures automáticos

---

### 5. `test-endpoints.sh` - Testes HTTP

Testa endpoints HTTP quando o servidor está rodando.

```bash
# Testar todos os endpoints
./scripts/test-endpoints.sh

# Testar endpoint específico
./scripts/test-endpoints.sh /api/health
```

**Requisito:** Servidor deve estar rodando (`start-dev.sh` ou `start-prod.sh`)

---

## 🗄️ Scripts de Banco de Dados

### 6. `backup-db.sh` - Backup

Cria backup do banco de dados.

```bash
# Backup completo
./scripts/backup-db.sh

# Backup com nome customizado
./scripts/backup-db.sh meu-backup.sql
```

---

### 7. `restore-db.sh` - Restaurar

Restaura backup do banco de dados.

```bash
# Listar backups disponíveis
./scripts/restore-db.sh --list

# Restaurar último backup
./scripts/restore-db.sh --latest

# Restaurar backup específico
./scripts/restore-db.sh backup-2026-01-14.sql
```

---

### 8. `load-fixtures.sh` - Carregar Fixtures

Carrega fixtures de desenvolvimento no banco.

```bash
# Carregar todos os fixtures
./scripts/load-fixtures.sh

# Carregar fixture específico
./scripts/load-fixtures.sh 001_tenants.sql
```

---

## 📝 Scripts de Teste

### `test.sh` - Testes (Todos os Sistemas)

Executa todos os testes em container isolado.

```bash
# Todos os testes
./scripts/test.sh

# Apenas testes unitários
./scripts/test.sh --unit

# Apenas testes de componentes
./scripts/test.sh --components

# Apenas testes de integração
./scripts/test.sh --integration

# Limpar e reconstruir
./scripts/test.sh --clean
```

**Nota:** Funciona em Windows (via Git Bash), Linux e Mac.

---

### `test-endpoints.ps1` - Testes HTTP (Windows PowerShell)

Versão PowerShell do `test-endpoints.sh`.

```powershell
.\scripts\test-endpoints.ps1
```

**Nota:** Use `test-endpoints.sh` via Git Bash se possível (padronizado).

---

## 🎯 Fluxo Recomendado

### Desenvolvimento Diário

```bash
# 1. Iniciar ambiente
./scripts/start-dev.sh --with-fixtures

# 2. Desenvolver (hot reload ativo)

# 3. Executar testes
./scripts/test.sh

# 4. Parar ambiente
./scripts/start-dev.sh --stop
```

### Deploy para Produção

```bash
# Deploy completo (recomendado)
./scripts/deploy.sh deploy

# Ou manualmente:
./scripts/deploy.sh build
./scripts/deploy.sh test
./scripts/deploy.sh start
```

### Testes Antes de Commit

```bash
# Executar todos os testes
./scripts/test.sh

# Verificar endpoints (se servidor rodando)
./scripts/test-endpoints.sh
```

---

## 🔧 Troubleshooting

### Script não executa no Windows

**Problema:** `./scripts/start-dev.sh: Permission denied`

**Solução:**
```bash
# No Git Bash
chmod +x scripts/*.sh
```

### Script não encontrado

**Problema:** `./scripts/start-dev.sh: No such file or directory`

**Solução:**
```bash
# Verificar se está no diretório raiz do projeto
pwd
# Deve mostrar: /c/Users/.../menudigital

# Executar com caminho completo se necessário
bash scripts/start-dev.sh
```

### Docker não encontrado

**Problema:** `docker: command not found`

**Solução:**
- Verificar se Docker Desktop está instalado
- Verificar se Docker está rodando
- Adicionar Docker ao PATH (se necessário)

---

## 📚 Referências

- [Como Executar Docker](docs/COMO_EXECUTAR_DOCKER.md)
- [Como Executar Testes](docs/COMO_EXECUTAR_TESTES.md)
- [README.md](../README.md)

---

**Última atualização:** 14/01/2026
