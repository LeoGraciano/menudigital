#!/bin/bash
set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Configuration
CONTAINER_NAME="menudigital-test-db"
DB_USER="test"
DB_PASSWORD="test"
DB_NAME="menudigital_test"
DB_PORT="5433"  # Different port to avoid conflicts with dev db

# Parse arguments
KEEP_ALIVE=false
CARGO_ARGS=()

for arg in "$@"; do
    case $arg in
        --keep-alive|-k)
            KEEP_ALIVE=true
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

    # Prune temporary resources (stopped containers, unused networks, build cache)
    # Does NOT remove images to avoid re-downloading postgres:16-alpine
    docker system prune -f 2>/dev/null || true

    echo -e "${GREEN}Full cleanup complete${NC}"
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
    postgres:16-alpine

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

# Change to project root
cd "$(dirname "$0")/.."

# Load environment variables from .env.example (base config)
if [ -f ".env.example" ]; then
    echo -e "${YELLOW}Loading environment from .env.example...${NC}"
    set -a
    source .env.example
    set +a
fi

# Override DATABASE_URL for tests (use test database)
export DATABASE_URL="postgres://${DB_USER}:${DB_PASSWORD}@localhost:${DB_PORT}/${DB_NAME}"

# Change to backend directory
cd backend

# Run migrations
echo -e "${YELLOW}Running migrations...${NC}"
~/.cargo/bin/sqlx migrate run
echo -e "${GREEN}Migrations complete${NC}"

# Load fixtures
echo -e "${YELLOW}Loading fixtures...${NC}"
for fixture in fixtures/*.sql; do
    echo "  Loading: $fixture"
    docker exec -i ${CONTAINER_NAME} psql -U ${DB_USER} -d ${DB_NAME} < "$fixture"
done
echo -e "${GREEN}Fixtures loaded${NC}"

# Run tests
echo -e "${YELLOW}Running tests...${NC}"
if ~/.cargo/bin/cargo test "${CARGO_ARGS[@]}" 2>&1; then
    echo -e "${GREEN}All tests passed!${NC}"
    exit 0
else
    echo -e "${RED}Some tests failed${NC}"
    exit 1
fi
