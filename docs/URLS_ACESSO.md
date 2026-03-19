# URLs de Acesso - Menu Digital

**Data:** 14/01/2026  
**Status:** ✅ Documentado

---

## 🌐 URLs da Aplicação

### 🚀 Produção (Docker Compose)

**Aplicação Principal:**
- **URL:** http://localhost:3000
- **Health Check:** http://localhost:3000/api/health
- **PostgreSQL:** localhost:5433

**Como iniciar:**
```bash
# Via script
./scripts/start-prod.sh

# Ou diretamente
docker compose up --build -d
```

---

### 🛠️ Desenvolvimento (Hot Reload)

**Frontend:**
- **URL:** http://localhost:8080
- **Backend API:** http://localhost:3001
- **PostgreSQL:** localhost:5432

**Como iniciar:**
```bash
# Via script
./scripts/start-dev.sh

# Com fixtures
./scripts/start-dev.sh --with-fixtures

# Ou diretamente
docker compose -f docker-compose.dev.yml up --build
```

---

## 📋 Resumo das Portas

| Ambiente | Serviço | Porta | URL |
|----------|---------|-------|-----|
| **Produção** | Aplicação | 3000 | http://localhost:3000 |
| **Produção** | PostgreSQL | 5433 | localhost:5433 |
| **Desenvolvimento** | Frontend | 8080 | http://localhost:8080 |
| **Desenvolvimento** | Backend API | 3001 | http://localhost:3001 |
| **Desenvolvimento** | PostgreSQL | 5432 | localhost:5432 |

---

## 🔐 Credenciais de Acesso

### Super Admin (Recomendado)
- **Email:** `admin@menudigital.com`
- **Senha:** `Test@123`

### Outros Usuários
- **Restaurante:** `joao@bomsabor.com` / `Test@123`
- **Pub:** `patrick@pubirlandes.com` / `Test@123`

> 📝 **Nota:** As credenciais estão disponíveis apenas após carregar os fixtures.
> 
> Para carregar fixtures:
> ```bash
> ./scripts/start-dev.sh --with-fixtures
> # ou
> ./scripts/load-fixtures.sh
> ```

---

## ✅ Verificar se a Aplicação Está Rodando

### Health Check

```bash
# Via curl
curl http://localhost:3000/api/health

# Via PowerShell
Invoke-WebRequest -Uri http://localhost:3000/api/health

# Via browser
http://localhost:3000/api/health
```

**Resposta esperada:**
```json
{
  "status": "ok",
  "database": "connected"
}
```

### Verificar Containers

```bash
# Ver status dos containers
docker compose ps

# Ver logs da aplicação
docker compose logs -f app

# Ver logs do PostgreSQL
docker compose logs -f postgres
```

---

## 🐛 Troubleshooting

### Porta já em uso

**Erro:**
```
Error: bind: address already in use
```

**Solução:**
```bash
# Windows
netstat -ano | findstr :3000

# Linux/Mac
lsof -i :3000

# Parar processo ou mudar porta no docker-compose.yml
```

### Aplicação não responde

1. Verificar se Docker está rodando:
   ```bash
   docker ps
   ```

2. Verificar logs:
   ```bash
   docker compose logs app
   ```

3. Verificar se containers estão saudáveis:
   ```bash
   docker compose ps
   ```

---

## 📝 Notas Importantes

1. **Produção vs Desenvolvimento:**
   - Produção usa porta **3000** (aplicação unificada Dioxus Fullstack)
   - Desenvolvimento usa portas **8080** (frontend) e **3001** (backend)

2. **Primeira Execução:**
   - Migrations são executadas automaticamente
   - Para dados de teste, use `--with-fixtures`

3. **Acesso Externo:**
   - Por padrão, apenas `localhost` está acessível
   - Para acesso externo, configure firewall/proxy reverso

---

**Última atualização:** 14/01/2026
