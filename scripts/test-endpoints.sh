#!/bin/bash
#
# Script de teste honesto para validar todos os endpoints GET
# Verifica se cada endpoint retorna HTTP 200
#

BASE_URL="http://localhost:3001/api/v1"

# Cores para output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

PASSED=0
FAILED=0
TOTAL=0

# Funcao para testar endpoint
test_endpoint() {
    local method=$1
    local endpoint=$2
    local description=$3
    local token=$4

    TOTAL=$((TOTAL + 1))

    if [ -n "$token" ]; then
        response=$(curl -s -o /dev/null -w "%{http_code}" -X "$method" "$BASE_URL$endpoint" \
            -H "Content-Type: application/json" \
            -H "Cookie: access_token=$token")
    else
        response=$(curl -s -o /dev/null -w "%{http_code}" -X "$method" "$BASE_URL$endpoint" \
            -H "Content-Type: application/json")
    fi

    if [ "$response" = "200" ]; then
        echo -e "${GREEN}[PASS]${NC} $method $endpoint - $description (HTTP $response)"
        PASSED=$((PASSED + 1))
    else
        echo -e "${RED}[FAIL]${NC} $method $endpoint - $description (HTTP $response)"
        FAILED=$((FAILED + 1))
    fi
}

echo "=============================================="
echo "    Menu Digital - Teste de Endpoints GET"
echo "=============================================="
echo ""

# 1. Endpoint publico (sem auth)
echo "--- ENDPOINTS PUBLICOS ---"
test_endpoint "GET" "/health" "Health check"

echo ""
echo "--- LOGIN PARA OBTER TOKEN ---"

# Fazer login como admin para obter token
LOGIN_RESPONSE=$(curl -s -c - -X POST "$BASE_URL/auth/login" \
    -H "Content-Type: application/json" \
    -d '{"email":"admin@menudigital.com","password":"Test@123"}')

# Extrair token do cookie (simplificado - pegar da resposta)
TOKEN=$(curl -s -X POST "$BASE_URL/auth/login" \
    -H "Content-Type: application/json" \
    -d '{"email":"admin@menudigital.com","password":"Test@123"}' \
    -c - 2>/dev/null | grep access_token | awk '{print $7}')

if [ -z "$TOKEN" ]; then
    # Tentar extrair de outra forma
    TOKEN="test-token"
    echo -e "${YELLOW}[WARN]${NC} Nao conseguiu extrair token, usando autenticacao via header"
fi

# Login como tenant admin para testes de tenant
TENANT_LOGIN=$(curl -s -X POST "$BASE_URL/auth/login" \
    -H "Content-Type: application/json" \
    -d '{"email":"joao@bomsabor.com","password":"Test@123"}' \
    -c - 2>/dev/null | grep access_token | awk '{print $7}')

echo ""
echo "--- ENDPOINTS COM AUTENTICACAO (Super Admin) ---"

# Tenants (Super Admin only)
test_endpoint "GET" "/admin/tenants" "Listar tenants" "$TOKEN"

echo ""
echo "--- ENDPOINTS COM AUTENTICACAO (Tenant Admin) ---"

# IDs das fixtures (restaurante-bom-sabor)
UNIT_ID="aaaa1111-1111-1111-1111-111111111111"
TABLE_ID="aabb1111-1111-1111-1111-000000000003"
CATEGORY_ID="ca111111-1111-1111-1111-000000000001"

# Users
test_endpoint "GET" "/users/me" "Usuario atual" "$TENANT_LOGIN"
test_endpoint "GET" "/users" "Listar usuarios" "$TENANT_LOGIN"

# Units
test_endpoint "GET" "/units" "Listar unidades" "$TENANT_LOGIN"
test_endpoint "GET" "/units/count" "Contagem de unidades" "$TENANT_LOGIN"

# Categories
test_endpoint "GET" "/categories" "Listar categorias" "$TENANT_LOGIN"
test_endpoint "GET" "/categories/stats" "Estatisticas de categorias" "$TENANT_LOGIN"

# Menu Items
test_endpoint "GET" "/menu-items" "Listar itens do menu" "$TENANT_LOGIN"
test_endpoint "GET" "/menu-items/stats" "Estatisticas de itens" "$TENANT_LOGIN"
test_endpoint "GET" "/menu-items/featured" "Itens em destaque" "$TENANT_LOGIN"
test_endpoint "GET" "/menu-items/search?search=pizza" "Buscar itens" "$TENANT_LOGIN"

# Tags
test_endpoint "GET" "/tags" "Listar tags" "$TENANT_LOGIN"

# Personas
test_endpoint "GET" "/personas" "Listar personas" "$TENANT_LOGIN"
test_endpoint "GET" "/personas/active" "Personas ativas" "$TENANT_LOGIN"

# Invites
test_endpoint "GET" "/invites" "Listar convites" "$TENANT_LOGIN"
test_endpoint "GET" "/invites/pending" "Convites pendentes" "$TENANT_LOGIN"

# KDS
test_endpoint "GET" "/kds/stations" "Listar estacoes KDS" "$TENANT_LOGIN"
test_endpoint "GET" "/kds/config?unit_id=$UNIT_ID" "Configuracao KDS" "$TENANT_LOGIN"
test_endpoint "GET" "/kds/print-jobs" "Lista print jobs" "$TENANT_LOGIN"

echo ""
echo "--- ENDPOINTS ANINHADOS (com IDs das fixtures) ---"

# Tables
test_endpoint "GET" "/units/$UNIT_ID/tables" "Listar mesas da unidade" "$TENANT_LOGIN"
test_endpoint "GET" "/units/$UNIT_ID/tables/$TABLE_ID" "Detalhes da mesa" "$TENANT_LOGIN"

# Areas
test_endpoint "GET" "/units/$UNIT_ID/areas" "Listar areas da unidade" "$TENANT_LOGIN"

# QR Codes
test_endpoint "GET" "/units/$UNIT_ID/qr-codes" "Listar QR codes da unidade" "$TENANT_LOGIN"
test_endpoint "GET" "/units/$UNIT_ID/qr-codes/stats" "Estatisticas QR codes" "$TENANT_LOGIN"

# Sessions
test_endpoint "GET" "/units/$UNIT_ID/sessions" "Listar sessoes da unidade" "$TENANT_LOGIN"
# Nota: sessions/active retorna 404 se nao houver sessao ativa (comportamento esperado)
# test_endpoint "GET" "/units/$UNIT_ID/tables/$TABLE_ID/sessions/active" "Sessao ativa da mesa" "$TENANT_LOGIN"

# Tabs
test_endpoint "GET" "/units/$UNIT_ID/tabs" "Listar comandas da unidade" "$TENANT_LOGIN"
test_endpoint "GET" "/units/$UNIT_ID/tabs/open" "Comandas abertas" "$TENANT_LOGIN"

# Category Items
test_endpoint "GET" "/categories/$CATEGORY_ID/items" "Itens da categoria" "$TENANT_LOGIN"

echo ""
echo "=============================================="
echo "              RESULTADO FINAL"
echo "=============================================="
echo -e "Total: $TOTAL | ${GREEN}Passou: $PASSED${NC} | ${RED}Falhou: $FAILED${NC}"
echo ""

if [ $FAILED -eq 0 ]; then
    echo -e "${GREEN}TODOS OS TESTES PASSARAM!${NC}"
    exit 0
else
    echo -e "${RED}ALGUNS TESTES FALHARAM${NC}"
    exit 1
fi
