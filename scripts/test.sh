#!/bin/bash

#
# Menu Digital - Test Runner Script
# Arquitetura Dioxus Fullstack Unificada
#
# Uso:
#   ./scripts/test.sh                    # Executa todos os testes
#   ./scripts/test.sh --keep-alive       # Mantém o banco após os testes
#   ./scripts/test.sh -- --test-threads=1  # Passa argumentos para cargo test
#

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
CONTAINER_NAME="menudigital-test-db"
DB_USER="menudigital_test"
DB_PASSWORD="menudigital_test"
DB_NAME="menudigital_test"
DB_PORT="5433"  # Different port to avoid conflicts with dev db

# Script directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_ROOT"

# Parse arguments
KEEP_ALIVE=false
CARGO_ARGS=()

for arg in "$@"; do
    case $arg in
        --keep-alive|-k)
            KEEP_ALIVE=true
            ;;
        --)
            # Everything after -- goes to cargo test
            shift
            CARGO_ARGS=("$@")
            break
            ;;
        *)
            CARGO_ARGS+=("$arg")
            ;;
    esac
done

# Full cleanup function - removes container and temp files only (preserves images)
full_cleanup() {
    echo -e "${YELLOW}Performing full cleanup...${NC}"

    # Stop container if running
    docker stop ${CONTAINER_NAME} 2>/dev/null || true

    # Remove container (force)
    docker rm -f ${CONTAINER_NAME} 2>/dev/null || true

    echo -e "${GREEN}Cleanup complete${NC}"
}

# Cleanup function for exit
cleanup() {
    if [ "$KEEP_ALIVE" = true ]; then
        echo -e "${YELLOW}Keeping container alive (--keep-alive)${NC}"
        echo -e "${YELLOW}Container: ${CONTAINER_NAME}${NC}"
        echo -e "${YELLOW}Connection: postgres://${DB_USER}:${DB_PASSWORD}@localhost:${DB_PORT}/${DB_NAME}${NC}"
        echo -e "${YELLOW}To stop: docker stop ${CONTAINER_NAME} && docker rm ${CONTAINER_NAME}${NC}"
    else
        full_cleanup
    fi
}

# Trap to ensure cleanup on exit (including errors and interrupts)
trap cleanup EXIT INT TERM

print_header() {
    echo -e "${BLUE}"
    echo "=============================================="
    echo "   Menu Digital - Test Runner (Fullstack)"
    echo "=============================================="
    echo -e "${NC}"
}

print_header

echo -e "${YELLOW}Starting test environment...${NC}"

# ALWAYS clean up before starting to ensure fresh state
full_cleanup

# Start PostgreSQL container with tmpfs for ephemeral data
echo -e "${YELLOW}Starting PostgreSQL container...${NC}"
docker run -d \
    --name ${CONTAINER_NAME} \
    -e POSTGRES_USER=${DB_USER} \
    -e POSTGRES_PASSWORD=${DB_PASSWORD} \
    -e POSTGRES_DB=${DB_NAME} \
    -p ${DB_PORT}:5432 \
    --tmpfs /var/lib/postgresql/data:rw \
    postgres:18-alpine

# Wait for PostgreSQL to be ready
echo -e "${YELLOW}Waiting for PostgreSQL to be ready...${NC}"
MAX_RETRIES=30
RETRY_COUNT=0
until docker exec ${CONTAINER_NAME} pg_isready -U ${DB_USER} -d ${DB_NAME} > /dev/null 2>&1; do
    RETRY_COUNT=$((RETRY_COUNT + 1))
    if [ $RETRY_COUNT -ge $MAX_RETRIES ]; then
        echo -e "${RED}PostgreSQL failed to start after ${MAX_RETRIES} attempts${NC}"
        exit 1
    fi
    sleep 1
done
echo -e "${GREEN}PostgreSQL is ready${NC}"

# Set DATABASE_URL for tests
export DATABASE_URL="postgres://${DB_USER}:${DB_PASSWORD}@localhost:${DB_PORT}/${DB_NAME}"

# Run migrations
echo -e "${YELLOW}Running migrations...${NC}"
sqlx migrate run --source migrations
echo -e "${GREEN}Migrations complete${NC}"

# Load fixtures
echo -e "${YELLOW}Loading fixtures...${NC}"
for fixture in fixtures/*.sql; do
    if [ -f "$fixture" ]; then
        filename=$(basename "$fixture")
        echo "  Loading: $filename"
        docker exec -i ${CONTAINER_NAME} psql -U ${DB_USER} -d ${DB_NAME} < "$fixture"
    fi
done
echo -e "${GREEN}Fixtures loaded${NC}"

# Run tests
echo -e "${YELLOW}Running tests...${NC}"
if cargo test "${CARGO_ARGS[@]}" 2>&1; then
    echo -e "${GREEN}All tests passed!${NC}"
    exit 0
else
    echo -e "${RED}Some tests failed${NC}"
    exit 1
fi
