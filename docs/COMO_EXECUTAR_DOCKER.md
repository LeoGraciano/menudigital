# Como Executar a Aplicação via Docker

**Data:** 14/01/2026  
**Status:** ✅ Documentado

---

## 📋 Pré-requisitos

1. **Docker Desktop** instalado e rodando
   - Windows: Docker Desktop for Windows
   - Linux: Docker Engine + Docker Compose
   - Mac: Docker Desktop for Mac

2. **Verificar se Docker está rodando:**
   ```bash
   docker --version
   docker compose version
   docker ps
   ```

---

## 🚀 Executar Aplicação (Produção)

### Passo 1: Iniciar Docker Desktop

**Windows:**
- Abrir Docker Desktop
- Aguardar até que o ícone fique verde/ativo

**Linux:**
```bash
sudo systemctl start docker
```

### Passo 2: Parar Containers Existentes (Opcional)

```bash
# Windows PowerShell
docker compose down -v

# Linux/Mac
docker-compose down -v
```

### Passo 3: Construir e Iniciar

```bash
# Windows PowerShell
docker compose up --build -d

# Linux/Mac
docker-compose up --build -d
```

**O que acontece:**
1. Constrói a imagem da aplicação
2. Inicia PostgreSQL (porta 5433)
3. Executa migrations automaticamente
4. Inicia a aplicação (porta 3000)

### Passo 4: Verificar Status

```bash
# Ver logs
docker compose logs -f app

# Ver status dos containers
docker compose ps

# Verificar saúde
docker compose ps
```

### Passo 5: Acessar Aplicação

- **Aplicação:** http://localhost:3000
- **Health Check:** http://localhost:3000/api/health
- **PostgreSQL:** localhost:5433

---

## 🛠️ Comandos Úteis

### Ver Logs

```bash
# Todos os serviços
docker compose logs -f

# Apenas aplicação
docker compose logs -f app

# Apenas PostgreSQL
docker compose logs -f postgres

# Apenas migrations
docker compose logs migrations
```

### Parar Aplicação

```bash
# Parar (mantém volumes)
docker compose stop

# Parar e remover containers
docker compose down

# Parar e remover containers + volumes
docker compose down -v
```

### Reiniciar Aplicação

```bash
# Reiniciar containers
docker compose restart

# Reconstruir e reiniciar
docker compose up --build -d
```

### Acessar Container

```bash
# Shell no container da aplicação
docker compose exec app sh

# Shell no PostgreSQL
docker compose exec postgres psql -U menudigital -d menudigital
```

### Limpar Tudo

```bash
# Parar e remover tudo
docker compose down -v

# Remover imagens
docker compose down --rmi all

# Limpeza completa (cuidado!)
docker system prune -a --volumes
```

---

## 🔧 Desenvolvimento com Docker

### Modo Desenvolvimento (Hot Reload)

```bash
# Usar docker-compose.dev.yml
docker compose -f docker-compose.dev.yml up --build
```

**Diferenças:**
- Hot reload ativado (`dx serve`)
- Porta 8080 (em vez de 3000)
- Volumes montados para desenvolvimento

---

## 🐛 Troubleshooting

### Docker Desktop não está rodando

**Erro:**
```
error during connect: open //./pipe/dockerDesktopLinuxEngine: The system cannot find the file specified
```

**Solução:**
1. Abrir Docker Desktop
2. Aguardar inicialização completa
3. Verificar: `docker ps`

### Porta já em uso

**Erro:**
```
Error: bind: address already in use
```

**Solução:**
```bash
# Verificar o que está usando a porta
netstat -ano | findstr :3000  # Windows
lsof -i :3000                 # Linux/Mac

# Parar processo ou mudar porta no docker-compose.yml
```

### Erro de permissão (Linux)

**Erro:**
```
permission denied while trying to connect to the Docker daemon socket
```

**Solução:**
```bash
sudo usermod -aG docker $USER
# Fazer logout e login novamente
```

### Migrations falhando

**Erro:**
```
migrations: error: database connection failed
```

**Solução:**
```bash
# Verificar se PostgreSQL está saudável
docker compose ps postgres

# Ver logs do PostgreSQL
docker compose logs postgres

# Aguardar mais tempo (aumentar healthcheck retries)
```

### Build falhando

**Erro:**
```
error: failed to compile
```

**Solução:**
```bash
# Limpar cache
docker compose build --no-cache

# Verificar logs completos
docker compose build --progress=plain
```

---

## 📊 Verificar Saúde da Aplicação

### Health Check

```bash
# Via curl
curl http://localhost:3000/api/health

# Via PowerShell
Invoke-WebRequest -Uri http://localhost:3000/api/health

# Via browser
http://localhost:3000/api/health
```

### Verificar Banco de Dados

```bash
# Conectar ao PostgreSQL
docker compose exec postgres psql -U menudigital -d menudigital

# Verificar tabelas
\dt

# Verificar migrations aplicadas
SELECT * FROM _sqlx_migrations;
```

---

## 🔐 Variáveis de Ambiente

### Produção (docker-compose.yml)

Variáveis padrão:
- `POSTGRES_PASSWORD`: menudigital (alterar em produção!)
- `JWT_SECRET`: dev-secret-change-in-production (alterar em produção!)
- `DATABASE_URL`: Configurado automaticamente
- `PORT`: 3000
- `HOST`: 0.0.0.0

### Personalizar

Criar arquivo `.env`:
```env
POSTGRES_PASSWORD=senha_segura_aqui
JWT_SECRET=secret_jwt_seguro_aqui
```

Docker Compose carregará automaticamente.

---

## 📝 Estrutura de Volumes

### Volumes Criados

- `postgres_data`: Dados do PostgreSQL (persistente)
- `./storage:/app/storage`: Arquivos da aplicação (uploads, etc.)

### Backup de Dados

```bash
# Backup do banco
docker compose exec postgres pg_dump -U menudigital menudigital > backup.sql

# Restaurar backup
docker compose exec -T postgres psql -U menudigital menudigital < backup.sql
```

---

## 🎯 Próximos Passos

Após iniciar a aplicação:

1. ✅ Verificar health check: http://localhost:3000/api/health
2. ✅ Acessar aplicação: http://localhost:3000
3. ✅ Verificar logs: `docker compose logs -f app`
4. ✅ Testar endpoints: Ver `scripts/test-endpoints.ps1`

---

**Última atualização:** 14/01/2026
