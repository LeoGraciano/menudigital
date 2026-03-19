# Correções dos Scripts - Menu Digital

**Data:** 14/01/2026  
**Status:** ✅ Corrigido

---

## 🔧 Problemas Identificados e Corrigidos

### 1. ❌ Script `run-tests.sh` não encontrado no container

**Problema:**
- Dockerfile usava `COPY <<EOF` (heredoc) que não funciona em todas as versões do Docker
- Erro: `exec /app/run-tests.sh: no such file or directory`

**Solução:**
- ✅ Criado arquivo `scripts/run-tests-container.sh` separado
- ✅ Dockerfile agora copia o arquivo: `COPY scripts/run-tests-container.sh /app/run-tests.sh`
- ✅ Script tem permissão de execução: `RUN chmod +x /app/run-tests.sh`

---

### 2. ❌ Diretório `tests/` não copiado para o container

**Problema:**
- Dockerfile não copiava o diretório `tests/` para o container
- Testes de integração não eram encontrados

**Solução:**
- ✅ Adicionado `COPY tests ./tests` no Dockerfile (target: test)

---

### 3. ❌ Comandos `docker-compose` vs `docker compose`

**Problema:**
- Scripts usavam `docker-compose` (v1) em vez de `docker compose` (v2)
- Inconsistência entre scripts

**Solução:**
- ✅ Todos os scripts atualizados para usar `docker compose` (v2)
- ✅ Scripts atualizados:
  - `scripts/test.sh`
  - `scripts/deploy.sh`
  - `scripts/start-dev.sh` (já estava correto)
  - `scripts/start-prod.sh` (já estava correto)

---

### 4. ❌ Comando de build do Dioxus incorreto

**Problema:**
- Dockerfile usava `--platform fullstack` que não existe
- Erro: `error: invalid value 'fullstack' for '--platform <PLATFORM>'`

**Solução:**
- ✅ Corrigido para `--platform server` (valor correto para Dioxus Fullstack)

---

## 📝 Arquivos Modificados

### Criados
- ✅ `scripts/run-tests-container.sh` - Script de testes para container

### Modificados
- ✅ `Dockerfile` - Corrigido build e cópia de arquivos
- ✅ `scripts/test.sh` - Atualizado para `docker compose`
- ✅ `scripts/deploy.sh` - Atualizado para `docker compose` e melhorado

---

## ✅ Verificações Realizadas

### Dockerfile
- ✅ Copia `scripts/run-tests-container.sh` corretamente
- ✅ Copia diretório `tests/` para o container
- ✅ Usa `--platform server` para build
- ✅ Script tem permissão de execução

### Scripts
- ✅ Todos usam `docker compose` (v2)
- ✅ Scripts têm shebang correto (`#!/bin/bash`)
- ✅ Permissões corretas (executáveis)

---

## 🧪 Como Testar

### Testar Build
```bash
docker compose -f docker-compose.test.yml build test
```

### Testar Script de Testes
```bash
./scripts/test.sh
```

### Testar Deploy Completo
```bash
./scripts/deploy.sh deploy
```

---

## 📋 Status Final

| Item | Status |
|------|--------|
| Script run-tests-container.sh | ✅ Criado |
| Dockerfile copia script | ✅ Corrigido |
| Dockerfile copia tests/ | ✅ Corrigido |
| Dockerfile build platform | ✅ Corrigido |
| Scripts usam docker compose | ✅ Atualizado |
| Scripts executáveis | ✅ OK |

---

**Última atualização:** 14/01/2026
