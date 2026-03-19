#!/bin/bash

# Menu Digital - Executar Testes em Container Isolado
#
# Este script executa TODOS os testes dentro de containers Docker isolados.
# O ambiente de teste é completamente separado do ambiente de desenvolvimento.
# Fixtures são carregadas automaticamente no container.
#
# Uso:
#   ./scripts/test.sh              # Todos os testes
#   ./scripts/test.sh --unit       # Apenas testes unitários
#   ./scripts/test.sh --integration # Apenas testes de integração
#   ./scripts/test.sh --components # Apenas testes de componentes
#   ./scripts/test.sh --clean      # Limpar e reconstruir

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m'

UNIT_ONLY=false
INTEGRATION_ONLY=false
COMPONENTS_ONLY=false
CLEAN=false

# Parse arguments
for arg in "$@"; do
    case $arg in
        --unit)
            UNIT_ONLY=true
            ;;
        --integration)
            INTEGRATION_ONLY=true
            ;;
        --components)
            COMPONENTS_ONLY=true
            ;;
        --clean)
            CLEAN=true
            ;;
        --help|-h)
            echo ""
            echo "Menu Digital - Test Runner (Container Isolado)"
            echo ""
            echo "Uso:"
            echo "  ./scripts/test.sh              # Todos os testes"
            echo "  ./scripts/test.sh --unit       # Apenas testes unitários"
            echo "  ./scripts/test.sh --integration # Apenas testes de integração"
            echo "  ./scripts/test.sh --components  # Apenas testes de componentes"
            echo "  ./scripts/test.sh --clean      # Limpar e reconstruir"
            echo ""
            exit 0
            ;;
    esac
done

echo -e "${CYAN}=============================================="
echo "   Menu Digital - Test Runner"
echo "   Ambiente Isolado em Container"
echo "==============================================${NC}"
echo ""

# Verificar Docker
if ! command -v docker &> /dev/null; then
    echo -e "${RED}[ERRO] Docker não encontrado. Instale o Docker primeiro.${NC}"
    exit 1
fi

if ! docker ps > /dev/null 2>&1; then
    echo -e "${RED}[ERRO] Docker não está rodando. Inicie o Docker.${NC}"
    exit 1
fi

# Limpar se solicitado
if [ "$CLEAN" = true ]; then
    echo -e "${YELLOW}Limpando containers e volumes de teste...${NC}"
    docker compose -f docker-compose.test.yml down -v
    docker rmi menudigital-test 2>/dev/null || true
    echo -e "${GREEN}[OK] Limpeza concluída${NC}"
    echo ""
fi

# Preparar ambiente de teste isolado
if [ "$UNIT_ONLY" = false ] || [ "$INTEGRATION_ONLY" = true ] || [ "$COMPONENTS_ONLY" = true ]; then
    echo -e "${YELLOW}Preparando ambiente de teste isolado...${NC}"
    echo ""
    
    # Construir imagens se necessário
    echo -e "${YELLOW}Construindo imagens de teste...${NC}"
    docker compose -f docker-compose.test.yml build
    
    echo ""
    echo -e "${YELLOW}Iniciando ambiente de teste isolado...${NC}"
    echo -e "${CYAN}  - Banco PostgreSQL isolado (tmpfs, não persiste)${NC}"
    echo -e "${CYAN}  - Migrations executadas automaticamente${NC}"
    echo -e "${CYAN}  - Fixtures carregadas automaticamente${NC}"
    echo ""
    
    # Determinar quais testes executar
    TEST_COMMAND=""
    if [ "$COMPONENTS_ONLY" = true ]; then
        TEST_COMMAND="cargo test --test components_tests"
    elif [ "$INTEGRATION_ONLY" = true ]; then
        TEST_COMMAND="cargo test --test integration_tests -- --ignored"
    elif [ "$UNIT_ONLY" = true ]; then
        TEST_COMMAND="cargo test --lib"
    else
        # Todos os testes
        TEST_COMMAND="cargo test --lib --test components_tests --test integration_tests -- --ignored"
    fi
    
    # Executar testes no container
    if docker compose -f docker-compose.test.yml run --rm test bash -c "
        # Aguardar banco estar pronto
        echo 'Aguardando banco de dados estar pronto...'
        until pg_isready -h postgres -U menudigital_test -d menudigital_test > /dev/null 2>&1; do
          echo '  Aguardando PostgreSQL...'
          sleep 1
        done
        echo '[OK] Banco de dados está pronto'
        echo ''
        
        # Executar migrations (já executado pelo serviço migrations, mas garantir)
        echo 'Verificando migrations...'
        sqlx migrate run --source migrations || echo '[AVISO] Migrations podem já estar aplicadas'
        echo ''
        
        # Carregar fixtures se existirem
        if [ -d '/app/fixtures' ] && [ \"\$(ls -A /app/fixtures/*.sql 2>/dev/null)\" ]; then
          echo 'Carregando fixtures de teste...'
          for fixture in /app/fixtures/*.sql; do
            if [ -f \"\$fixture\" ]; then
              echo \"  Loading \$(basename \$fixture)...\"
              PGPASSWORD=menudigital_test psql -h postgres -U menudigital_test -d menudigital_test -f \"\$fixture\" || echo \"  [AVISO] Erro ao carregar \$fixture\"
            fi
          done
          echo '[OK] Fixtures carregadas'
        else
          echo '[INFO] Nenhum fixture encontrado'
        fi
        echo ''
        
        # Executar testes
        echo 'Executando testes...'
        echo ''
        ${TEST_COMMAND}
    "; then
        echo ""
        echo -e "${GREEN}=============================================="
        echo "   [OK] Todos os testes passaram!"
        echo "==============================================${NC}"
        echo ""
        
        # Limpar containers após sucesso
        echo -e "${YELLOW}Limpando containers de teste...${NC}"
        docker compose -f docker-compose.test.yml down
        echo -e "${GREEN}[OK] Ambiente de teste limpo${NC}"
    else
        echo ""
        echo -e "${RED}=============================================="
        echo "   [ERRO] Alguns testes falharam"
        echo "==============================================${NC}"
        echo ""
        
        # Manter containers para debug
        echo -e "${YELLOW}Containers mantidos para debug.${NC}"
        echo -e "${YELLOW}Para limpar: docker compose -f docker-compose.test.yml down${NC}"
        exit 1
    fi
fi

echo ""
echo -e "${GREEN}Testes concluídos com sucesso!${NC}"
