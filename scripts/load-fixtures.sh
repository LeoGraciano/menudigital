#!/bin/bash

#
# Menu Digital - Fixture Loader
# Carrega dados de teste/desenvolvimento no banco de dados
#

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

# Script directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
FIXTURES_DIR="$PROJECT_ROOT/fixtures"

# Database connection (default to local dev)
DB_HOST="${DB_HOST:-localhost}"
DB_PORT="${DB_PORT:-5432}"
DB_NAME="${DB_NAME:-menudigital}"
DB_USER="${DB_USER:-menudigital}"
DB_PASSWORD="${DB_PASSWORD:-menudigital}"

# Build connection string
export PGPASSWORD="$DB_PASSWORD"

print_header() {
    echo -e "${BLUE}"
    echo "=============================================="
    echo "       Menu Digital - Fixture Loader"
    echo "=============================================="
    echo -e "${NC}"
}

print_section() {
    echo -e "${BLUE}>>> $1${NC}"
}

print_success() {
    echo -e "${GREEN}✓ $1${NC}"
}

print_error() {
    echo -e "${RED}✗ $1${NC}"
}

print_warning() {
    echo -e "${YELLOW}! $1${NC}"
}

# Check if psql is available
check_psql() {
    if ! command -v psql &> /dev/null; then
        print_error "psql not found. Please install PostgreSQL client."
        exit 1
    fi
}

# Wait for database to be ready
wait_for_db() {
    print_section "Waiting for database..."

    local max_attempts=30
    local attempt=1

    while [ $attempt -le $max_attempts ]; do
        if psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d "$DB_NAME" -c '\q' 2>/dev/null; then
            print_success "Database is ready"
            return 0
        fi

        echo "  Attempt $attempt/$max_attempts - waiting..."
        sleep 1
        ((attempt++))
    done

    print_error "Database not available after $max_attempts attempts"
    exit 1
}

# Clear existing data
clear_data() {
    print_section "Clearing existing data..."

    psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d "$DB_NAME" -q <<EOF
TRUNCATE TABLE
    order_item_customizations,
    order_items,
    orders,
    payments,
    print_jobs,
    tabs,
    tables,
    areas,
    item_customization_groups,
    customization_options,
    customization_groups,
    menu_items,
    categories,
    kds_stations,
    users,
    units,
    tenants
CASCADE;
EOF

    print_success "Data cleared"
}

# Load fixtures
load_fixtures() {
    print_section "Loading fixtures..."

    # Get all fixture files sorted by name
    local fixtures=($(ls -1 "$FIXTURES_DIR"/*.sql 2>/dev/null | sort))

    if [ ${#fixtures[@]} -eq 0 ]; then
        print_warning "No fixture files found in $FIXTURES_DIR"
        return 0
    fi

    for fixture in "${fixtures[@]}"; do
        local filename=$(basename "$fixture")
        echo "  Loading: $filename"

        if psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d "$DB_NAME" -q -f "$fixture"; then
            print_success "  $filename loaded"
        else
            print_error "  Failed to load $filename"
            exit 1
        fi
    done

    print_success "All fixtures loaded successfully"
}

# Show summary
show_summary() {
    print_section "Summary"

    echo ""
    echo "Loaded data counts:"

    psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d "$DB_NAME" -t <<EOF
SELECT 'Tenants: ' || COUNT(*) FROM tenants
UNION ALL SELECT 'Units: ' || COUNT(*) FROM units
UNION ALL SELECT 'Users: ' || COUNT(*) FROM users
UNION ALL SELECT 'Categories: ' || COUNT(*) FROM categories
UNION ALL SELECT 'Menu Items: ' || COUNT(*) FROM menu_items
UNION ALL SELECT 'Tables: ' || COUNT(*) FROM tables
UNION ALL SELECT 'Areas: ' || COUNT(*) FROM areas
UNION ALL SELECT 'Customization Groups: ' || COUNT(*) FROM customization_groups
UNION ALL SELECT 'Customization Options: ' || COUNT(*) FROM customization_options;
EOF

    echo ""
}

# Main
main() {
    print_header

    check_psql
    wait_for_db

    # Check for --clear flag
    if [ "$1" == "--clear" ] || [ "$1" == "-c" ]; then
        clear_data
    fi

    load_fixtures
    show_summary

    print_success "Fixtures loaded successfully!"
    echo ""
    echo -e "${YELLOW}Test credentials:${NC}"
    echo "  Super Admin: admin@menudigital.com / Test@123"
    echo "  Tenant Admin: joao@bomsabor.com / Test@123"
    echo "  Pub Admin: patrick@pubirlandes.com / Test@123"
    echo ""
}

# Help
if [ "$1" == "--help" ] || [ "$1" == "-h" ]; then
    echo "Usage: $0 [OPTIONS]"
    echo ""
    echo "Options:"
    echo "  -c, --clear    Clear existing data before loading fixtures"
    echo "  -h, --help     Show this help message"
    echo ""
    echo "Environment variables:"
    echo "  DB_HOST        Database host (default: localhost)"
    echo "  DB_PORT        Database port (default: 5432)"
    echo "  DB_NAME        Database name (default: menudigital)"
    echo "  DB_USER        Database user (default: menudigital)"
    echo "  DB_PASSWORD    Database password (default: menudigital)"
    echo ""
    exit 0
fi

main "$@"
