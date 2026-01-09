#!/bin/bash

#
# Menu Digital - Test Runner Script (Windows/Git Bash/Docker)
# Arquitetura Dioxus Fullstack Unificada
#
# Usa Docker Compose para executar os testes em ambiente isolado.
# Ideal para Windows onde compilação local pode ter problemas de linker.
#
# Uso:
#   ./scripts/run-tests-windows.sh              # Executa testes via Docker
#   ./scripts/run-tests-windows.sh --keep-db    # Mantém o banco após os testes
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

# Logs directory - only for errors
LOGS_DIR="$PROJECT_ROOT/logs"
ERROR_LOG="$LOGS_DIR/test_errors.log"

# Compose command
COMPOSE_CMD="docker compose -f docker-compose.test.yml"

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
    echo -e "${GREEN}Cleanup complete.${NC}"
}

# Cleanup function for exit
cleanup() {
    if [ "$KEEP_DB" = true ]; then
        echo -e "${YELLOW}Keeping database (--keep-db)${NC}"
        echo -e "${YELLOW}To remove later: $COMPOSE_CMD down -v --remove-orphans${NC}"
        docker rm -f menudigital-test 2>/dev/null || true
    else
        full_cleanup
    fi
}

trap cleanup EXIT

print_header() {
    echo -e "${BLUE}"
    echo "=============================================="
    echo "   Menu Digital - Test Runner (Docker)"
    echo "=============================================="
    echo -e "${NC}"
}

main() {
    print_header

    cd "$PROJECT_ROOT"

    # Create logs directory
    mkdir -p "$LOGS_DIR"

    # Verificar se existe banco de teste rodando
    if docker ps -q -f name=menudigital-postgres-test 2>/dev/null | grep -q .; then
        if [ "$KEEP_DB" = true ]; then
            echo -e "${YELLOW}Database already running, keeping it (--keep-db)${NC}"
        else
            echo -e "${YELLOW}Removing existing test database...${NC}"
            full_cleanup
        fi
    fi

    echo -e "${YELLOW}>>> Building and starting test containers...${NC}"

    # Build e run tests, capturing to temp file
    TEMP_LOG=$(mktemp)
    TEST_RESULT=0

    if $COMPOSE_CMD up --build --abort-on-container-exit test 2>&1 | tee "$TEMP_LOG"; then
        echo -e "${GREEN}✓ Tests completed${NC}"
        # Clear error log on success
        rm -f "$ERROR_LOG"
    else
        TEST_RESULT=$?
        echo -e "${RED}✗ Tests failed (exit code: $TEST_RESULT)${NC}"

        # Extract only errors and save to error log
        echo "=== Test Errors - $(date) ===" > "$ERROR_LOG"
        echo "" >> "$ERROR_LOG"
        grep -E "error\[E|^error|FAILED|panicked|cannot find|expected|mismatched|thread .* panicked" "$TEMP_LOG" >> "$ERROR_LOG" 2>/dev/null || true

        # Also capture context around errors (lines before/after)
        echo "" >> "$ERROR_LOG"
        echo "=== Full Error Context ===" >> "$ERROR_LOG"
        grep -B 2 -A 5 "error\[E" "$TEMP_LOG" >> "$ERROR_LOG" 2>/dev/null || true
        grep -B 2 -A 10 "FAILED" "$TEMP_LOG" >> "$ERROR_LOG" 2>/dev/null || true

        echo ""
        echo -e "${RED}=== ERROR LOG: $ERROR_LOG ===${NC}"
        cat "$ERROR_LOG"
    fi

    # Cleanup temp file
    rm -f "$TEMP_LOG"

    if [ $TEST_RESULT -ne 0 ]; then
        exit 1
    fi
}

main "$@"
