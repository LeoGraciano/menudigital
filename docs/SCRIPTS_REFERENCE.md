# Referência de Scripts - Menu Digital

**Atualizado:** 2026-01-13

---

## 📋 Scripts Disponíveis

### Scripts Principais (Recomendados)

#### `start-dev.sh` - Desenvolvimento

Script principal para desenvolvimento com Docker Compose e hot reload.

**Uso:**
```bash
./scripts/start-dev.sh                      # Inicia tudo (sem fixtures)
./scripts/start-dev.sh --with-fixtures      # Inicia tudo + carrega fixtures
./scripts/start-dev.sh --load-fixtures      # Alias para --with-fixtures
./scripts/start-dev.sh -f                   # Alias curto para --load-fixtures
./scripts/start-dev.sh --build              # Rebuild das imagens
./scripts/start-dev.sh --clean              # Limpa tudo e reinicia
./scripts/start-dev.sh --stop               # Para tudo
./scripts/start-dev.sh --logs               # Mostra logs
./scripts/start-dev.sh --db-only            # Apenas PostgreSQL
```

**Características:**
- ✅ Docker Compose para ambiente completo
- ✅ Hot reload automático
- ✅ Migrations automáticas
- ✅ Suporte a fixtures
- ✅ Logs em tempo real

#### `start-prod.sh` - Produção

Script principal para produção com build otimizado.

**Uso:**
```bash
./scripts/start-prod.sh              # Inicia tudo
./scripts/start-prod.sh --build      # Rebuild das imagens
./scripts/start-prod.sh --clean      # Limpa volumes e reinicia
./scripts/start-prod.sh --stop       # Para tudo
./scripts/start-prod.sh --logs       # Mostra logs
```

**Nota:** Fixtures são apenas para desenvolvimento. Não estão disponíveis em produção.

**Características:**
- ✅ Build otimizado (release)
- ✅ Docker Compose para produção
- ✅ Migrations automáticas
- ✅ Configuração de produção

---

## 📝 Notas

- Use `start-dev.sh` para desenvolvimento
- Use `start-prod.sh` para produção
- Fixtures são apenas para desenvolvimento

---

**Última atualização:** 2026-01-13
