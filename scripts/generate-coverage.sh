#!/bin/bash
# Generate test coverage report
# Executa testes em container isolado e gera relatório de cobertura
# Requer: cargo install cargo-llvm-cov (dentro do container)

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m'

echo -e "${CYAN}=============================================="
echo "   Menu Digital - Coverage Report"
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

echo -e "${YELLOW}Preparando ambiente de teste isolado...${NC}"
echo ""

# Construir imagens se necessário
echo -e "${YELLOW}Construindo imagens de teste...${NC}"
docker compose -f docker-compose.test.yml build

echo ""
echo -e "${YELLOW}Executando testes com cobertura em container isolado...${NC}"
echo -e "${CYAN}  - Banco PostgreSQL isolado (tmpfs)${NC}"
echo -e "${CYAN}  - Migrations executadas automaticamente${NC}"
echo -e "${CYAN}  - Fixtures carregadas automaticamente${NC}"
echo ""

# Criar diretório de cobertura
mkdir -p coverage

# Executar testes com cobertura no container
# O container já tem cargo-llvm-cov instalado ou instala automaticamente
if docker compose -f docker-compose.test.yml run --rm \
    -e CARGO_LLVM_COV_OUTPUT_DIR=/app/coverage \
    test bash -c "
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
        
        # Instalar cargo-llvm-cov se não estiver instalado
        if ! command -v cargo-llvm-cov &> /dev/null; then
            echo 'Instalando cargo-llvm-cov...'
            cargo install cargo-llvm-cov --locked
        fi
        
        # Executar testes com cobertura
        echo 'Executando testes com cobertura...'
        cargo llvm-cov --html --output-dir /app/coverage --features server --lib --test integration_tests --test components_tests
        
        echo ''
        echo 'Cobertura gerada em /app/coverage/'
    "; then
    echo ""
    echo -e "${GREEN}=============================================="
    echo "   [OK] Relatório de cobertura gerado!"
    echo "==============================================${NC}"
    echo ""
    
    # Copiar relatório do container para host
    CONTAINER_ID=$(docker compose -f docker-compose.test.yml run -d test bash -c "sleep 1")
    docker cp ${CONTAINER_ID}:/app/coverage ./coverage 2>/dev/null || true
    docker rm ${CONTAINER_ID} > /dev/null 2>&1 || true
    
    # Limpar containers
    echo -e "${YELLOW}Limpando containers de teste...${NC}"
    docker compose -f docker-compose.test.yml down
    echo -e "${GREEN}[OK] Ambiente de teste limpo${NC}"
    
    echo ""
    echo -e "${GREEN}Relatório de cobertura disponível em:${NC}"
    echo -e "${CYAN}  coverage/index.html${NC}"
    echo ""
    echo -e "${YELLOW}Abra coverage/index.html no navegador para visualizar${NC}"
else
    echo ""
    echo -e "${RED}=============================================="
    echo "   [ERRO] Falha ao gerar cobertura"
    echo "==============================================${NC}"
    echo ""
    exit 1
fi
