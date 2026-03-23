#!/bin/bash
#
# Test Database Manager - Creates isolated test database for integration tests
#
# Usage:
#   ./scripts/test-db.sh create <db_name>    - Create a new test database
#   ./scripts/test-db.sh drop <db_name>     - Drop a test database  
#   ./scripts/test-db.sh run <db_name>      - Run tests on isolated database
#   ./scripts/test-db.sh cleanup            - Clean up all test databases

set -e

# Configuration
DB_USER="menudigital"
DB_PASS="menudigital"
DB_HOST="localhost"
DB_PORT="5432"
DB_BASE="menudigital"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

print_status() {
    echo -e "${YELLOW}[TEST-DB]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[TEST-DB]${NC} $1"
}

print_error() {
    echo -e "${RED}[TEST-DB]${NC} $1"
}

# Get base connection URL (without database)
get_base_url() {
    echo "postgresql://${DB_USER}:${DB_PASS}@${DB_HOST}:${DB_PORT}"
}

# Create a new isolated test database
create_db() {
    local db_name="$1"
    local base_url=$(get_base_url)
    
    print_status "Creating database: $db_name"
    
    # Create database
    PGPASSWORD=$DB_PASS psql -h $DB_HOST -U $DB_USER -d postgres -c "DROP DATABASE IF EXISTS $db_name;" 2>/dev/null || true
    PGPASSWORD=$DB_PASS psql -h $DB_HOST -U $DB_USER -d postgres -c "CREATE DATABASE $db_name;"
    
    # Run migrations
    print_status "Running migrations..."
    export PGPASSWORD=$DB_PASS
    for f in $(ls -1 migrations/*.sql | sort); do
        PGPASSWORD=$DB_PASS psql -h $DB_HOST -U $DB_USER -d $db_name -f "$f" 2>&1 | grep -E "(ERROR|CREATE)" | head -1 || true
    done
    
    # Load fixtures
    print_status "Loading fixtures..."
    for f in $(ls -1 fixtures/*.sql | sort); do
        PGPASSWORD=$DB_PASS psql -h $DB_HOST -U $DB_USER -d $db_name -f "$f" 2>&1 | tail -1 || true
    done
    
    print_success "Database $db_name ready"
}

# Drop a test database
drop_db() {
    local db_name="$1"
    print_status "Dropping database: $db_name"
    PGPASSWORD=$DB_PASS psql -h $DB_HOST -U $DB_USER -d postgres -c "DROP DATABASE IF EXISTS $db_name;"
    print_success "Database $db_name dropped"
}

# Run tests on isolated database
run_tests() {
    local db_name="$1"
    shift
    local test_args="$@"
    
    export DATABASE_URL="postgresql://${DB_USER}:${DB_PASS}@${DB_HOST}:${DB_PORT}/${db_name}"
    export TEST_DATABASE_URL="$DATABASE_URL"
    export JWT_SECRET="test-secret-change-in-production-min-32-bytes"
    
    print_status "Running tests on database: $db_name"
    cargo test --package api --test integration_tests $test_args
}

# Cleanup all test databases
cleanup() {
    print_status "Cleaning up test databases..."
    PGPASSWORD=$DB_PASS psql -h $DB_HOST -U $DB_USER -d postgres -t -c "SELECT datname FROM pg_database WHERE datname LIKE 'test_%';" | \
        while read db; do
            if [ -n "$db" ]; then
                print_status "Dropping: $db"
                PGPASSWORD=$DB_PASS psql -h $DB_HOST -U $DB_USER -d postgres -c "DROP DATABASE IF EXISTS $db;" 2>/dev/null || true
            fi
        done
    print_success "Cleanup complete"
}

# Main
case "${1:-}" in
    create)
        db_name="${2:-test_$(date +%s)}"
        create_db "$db_name"
        ;;
    drop)
        db_name="${2}"
        if [ -z "$db_name" ]; then
            echo "Usage: $0 drop <db_name>"
            exit 1
        fi
        drop_db "$db_name"
        ;;
    run)
        db_name="${2:-test_isolated_$$}"
        shift 2
        create_db "$db_name"
        run_tests "$db_name" "$@"
        # Keep database for debugging unless explicitly cleaned
        ;;
    cleanup)
        cleanup
        ;;
    *)
        echo "Test Database Manager"
        echo ""
        echo "Usage: $0 <command> [args]"
        echo ""
        echo "Commands:"
        echo "  create [db_name]  - Create isolated test database"
        echo "  drop <db_name>    - Drop test database"
        echo "  run [db_name]    - Run tests on isolated database"
        echo "  cleanup           - Clean up all test databases"
        echo ""
        echo "Examples:"
        echo "  $0 create                      # Create test_1234567890"
        echo "  $0 run test_123                # Run tests on test_123"
        echo "  $0 run                        # Create unique db and run tests"
        ;;
esac
