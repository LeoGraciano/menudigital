#!/bin/bash

#
# Menu Digital - Test Runner Script (Windows/Git Bash)
# Usa Docker para rodar testes (evita problemas de linker no Windows)
# Compatível com Docker Compose v2.x usando múltiplos -f
#

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

# Script directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

# Compose command with multiple files (compatível com todas as versões)
COMPOSE_CMD="docker compose -f docker-compose.yml -f docker-compose.test.yml"

# Parse arguments
KEEP_DB=false
for arg in "$@"; do
    case $arg in
        --keep-db|-k|--keep-alive)
            KEEP_DB=true
            ;;
    esac
done

# Full cleanup function
full_cleanup() {
    echo -e "${YELLOW}Removing test containers, volumes and networks...${NC}"
    cd "$PROJECT_ROOT"
    $COMPOSE_CMD down -v --remove-orphans 2>/dev/null || true
    docker network rm menudigital_default 2>/dev/null || true
    echo -e "${GREEN}Cleanup complete.${NC}"
}

# Cleanup function for exit
cleanup() {
    if [ "$KEEP_DB" = true ]; then
        echo -e "${YELLOW}Keeping database (--keep-db)${NC}"
        echo -e "${YELLOW}To remove later: $COMPOSE_CMD down -v --remove-orphans${NC}"
        docker rm -f menudigital-backend-test menudigital-frontend-test 2>/dev/null || true
    else
        full_cleanup
    fi
}

trap cleanup EXIT

print_header() {
    echo -e "${BLUE}"
    echo "=============================================="
    echo "       Menu Digital - Test Runner"
    echo "=============================================="
    echo -e "${NC}"
}

main() {
    print_header

    cd "$PROJECT_ROOT"

    # Verificar se existe banco de teste rodando
    if docker ps -q -f name=menudigital-postgres-test 2>/dev/null | grep -q .; then
        if [ "$KEEP_DB" = true ]; then
            echo -e "${YELLOW}Database already running, keeping it (--keep-db)${NC}"
        else
            echo -e "${YELLOW}Removing existing test database...${NC}"
            full_cleanup
        fi
    fi

    mkdir -p logs

    echo -e "${YELLOW}>>> Building and starting test containers...${NC}"

    # Build e run backend tests
    if $COMPOSE_CMD up --build --abort-on-container-exit backend-test 2>&1; then
        echo -e "${GREEN}✓ Backend tests completed${NC}"
    else
        echo -e "${RED}✗ Backend tests failed${NC}"
        exit 1
    fi
}

main "$@"
