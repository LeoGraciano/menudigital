#!/bin/bash
#
# PostgreSQL Restore Script for Menu Digital
# Restores database from backup file
#
# Usage:
#   ./scripts/restore-db.sh backup_file.sql.gz
#   ./scripts/restore-db.sh --list                    # List available backups
#   ./scripts/restore-db.sh --latest                  # Restore latest backup
#
# Environment variables:
#   DATABASE_URL - Full PostgreSQL connection string
#   DB_HOST      - Database host (default: localhost)
#   DB_PORT      - Database port (default: 5432)
#   DB_NAME      - Database name (default: menudigital)
#   DB_USER      - Database user (default: menudigital)
#   PGPASSWORD   - Database password
#   BACKUP_DIR   - Backup directory (default: ./backups)
#

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Logging functions
log_info() {
    echo -e "${BLUE}[INFO]${NC} $(date '+%Y-%m-%d %H:%M:%S') - $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $(date '+%Y-%m-%d %H:%M:%S') - $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $(date '+%Y-%m-%d %H:%M:%S') - $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $(date '+%Y-%m-%d %H:%M:%S') - $1"
}

# Default values
BACKUP_DIR="${BACKUP_DIR:-./backups}"

# Parse DATABASE_URL if provided
if [[ -n "${DATABASE_URL:-}" ]]; then
    # Parse: postgresql://user:password@host:port/database
    if [[ "$DATABASE_URL" =~ postgresql://([^:]+):([^@]+)@([^:]+):([0-9]+)/(.+) ]]; then
        DB_USER="${BASH_REMATCH[1]}"
        export PGPASSWORD="${BASH_REMATCH[2]}"
        DB_HOST="${BASH_REMATCH[3]}"
        DB_PORT="${BASH_REMATCH[4]}"
        DB_NAME="${BASH_REMATCH[5]}"
    else
        log_error "Failed to parse DATABASE_URL"
        exit 1
    fi
else
    DB_HOST="${DB_HOST:-localhost}"
    DB_PORT="${DB_PORT:-5432}"
    DB_NAME="${DB_NAME:-menudigital}"
    DB_USER="${DB_USER:-menudigital}"
fi

# Show usage
show_usage() {
    echo "PostgreSQL Restore Script for Menu Digital"
    echo ""
    echo "Usage:"
    echo "  $0 <backup_file>     Restore from specific backup file"
    echo "  $0 --list            List available backups"
    echo "  $0 --latest          Restore from latest backup"
    echo "  $0 --help            Show this help message"
    echo ""
    echo "Options:"
    echo "  --no-confirm         Skip confirmation prompt"
    echo "  --drop-existing      Drop existing database before restore"
    echo ""
    echo "Examples:"
    echo "  $0 backups/menudigital_2024-01-15_120000.sql.gz"
    echo "  $0 --latest --no-confirm"
    echo "  $0 --list"
}

# List available backups
list_backups() {
    log_info "Available backups in ${BACKUP_DIR}:"
    echo ""

    if [[ ! -d "$BACKUP_DIR" ]]; then
        log_warning "Backup directory does not exist: ${BACKUP_DIR}"
        return 1
    fi

    local backups
    backups=$(find "$BACKUP_DIR" -name "*.sql.gz" -type f 2>/dev/null | sort -r)

    if [[ -z "$backups" ]]; then
        log_warning "No backup files found"
        return 1
    fi

    echo "File                                          Size        Date"
    echo "------------------------------------------------------------"

    while IFS= read -r backup; do
        local filename size date
        filename=$(basename "$backup")
        size=$(du -h "$backup" | cut -f1)
        date=$(stat -c %y "$backup" 2>/dev/null || stat -f %Sm "$backup" 2>/dev/null)
        printf "%-45s %8s    %s\n" "$filename" "$size" "${date:0:19}"
    done <<< "$backups"

    echo ""
    local total_count total_size
    total_count=$(echo "$backups" | wc -l)
    total_size=$(du -ch $backups 2>/dev/null | tail -1 | cut -f1)
    log_info "Total: ${total_count} backups, ${total_size}"
}

# Get latest backup file
get_latest_backup() {
    if [[ ! -d "$BACKUP_DIR" ]]; then
        log_error "Backup directory does not exist: ${BACKUP_DIR}"
        return 1
    fi

    local latest
    latest=$(find "$BACKUP_DIR" -name "*.sql.gz" -type f 2>/dev/null | sort -r | head -1)

    if [[ -z "$latest" ]]; then
        log_error "No backup files found in ${BACKUP_DIR}"
        return 1
    fi

    echo "$latest"
}

# Verify backup file
verify_backup() {
    local backup_file="$1"

    if [[ ! -f "$backup_file" ]]; then
        log_error "Backup file not found: ${backup_file}"
        return 1
    fi

    # Check if it's a valid gzip file
    if ! gzip -t "$backup_file" 2>/dev/null; then
        log_error "Backup file is not a valid gzip archive: ${backup_file}"
        return 1
    fi

    log_info "Backup file verified: ${backup_file}"
    return 0
}

# Check database connectivity
check_db_connection() {
    log_info "Checking database connectivity..."

    if ! command -v psql &> /dev/null; then
        log_error "psql is not installed"
        return 1
    fi

    if ! psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d postgres -c "SELECT 1;" &>/dev/null; then
        log_error "Cannot connect to PostgreSQL server at ${DB_HOST}:${DB_PORT}"
        return 1
    fi

    log_success "Database connection successful"
    return 0
}

# Check if database exists
database_exists() {
    psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d postgres -tAc \
        "SELECT 1 FROM pg_database WHERE datname='${DB_NAME}'" 2>/dev/null | grep -q 1
}

# Get current database info
get_db_info() {
    if database_exists; then
        local table_count row_count
        table_count=$(psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d "$DB_NAME" -tAc \
            "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema = 'public';" 2>/dev/null || echo "0")

        log_info "Current database '${DB_NAME}' has ${table_count} tables"
    else
        log_info "Database '${DB_NAME}' does not exist (will be created)"
    fi
}

# Drop and recreate database
drop_database() {
    log_warning "Dropping existing database '${DB_NAME}'..."

    # Terminate existing connections
    psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d postgres -c \
        "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = '${DB_NAME}' AND pid <> pg_backend_pid();" \
        &>/dev/null || true

    # Drop the database
    psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d postgres -c \
        "DROP DATABASE IF EXISTS \"${DB_NAME}\";" || {
        log_error "Failed to drop database"
        return 1
    }

    log_success "Database dropped"
}

# Create database if not exists
create_database() {
    if ! database_exists; then
        log_info "Creating database '${DB_NAME}'..."

        psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d postgres -c \
            "CREATE DATABASE \"${DB_NAME}\" WITH ENCODING 'UTF8';" || {
            log_error "Failed to create database"
            return 1
        }

        log_success "Database created"
    fi
}

# Restore database
restore_database() {
    local backup_file="$1"
    local start_time end_time duration

    log_info "Starting restore from: ${backup_file}"
    log_info "Target database: ${DB_NAME}@${DB_HOST}:${DB_PORT}"

    start_time=$(date +%s)

    # Decompress and restore
    if gunzip -c "$backup_file" | psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d "$DB_NAME" -v ON_ERROR_STOP=1; then
        end_time=$(date +%s)
        duration=$((end_time - start_time))

        log_success "Restore completed in ${duration} seconds"
        return 0
    else
        log_error "Restore failed"
        return 1
    fi
}

# Verify restore
verify_restore() {
    log_info "Verifying restore..."

    # Check table count
    local table_count
    table_count=$(psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d "$DB_NAME" -tAc \
        "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema = 'public';")

    if [[ "$table_count" -gt 0 ]]; then
        log_success "Restore verified: ${table_count} tables found"

        # Show some stats
        echo ""
        log_info "Table summary:"
        psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d "$DB_NAME" -c \
            "SELECT table_name, pg_size_pretty(pg_total_relation_size(quote_ident(table_name))) as size
             FROM information_schema.tables
             WHERE table_schema = 'public'
             ORDER BY pg_total_relation_size(quote_ident(table_name)) DESC
             LIMIT 10;" 2>/dev/null || true

        return 0
    else
        log_error "Restore verification failed: no tables found"
        return 1
    fi
}

# Main function
main() {
    local backup_file=""
    local no_confirm=false
    local drop_existing=false

    # Parse arguments
    while [[ $# -gt 0 ]]; do
        case "$1" in
            --help|-h)
                show_usage
                exit 0
                ;;
            --list|-l)
                list_backups
                exit $?
                ;;
            --latest)
                backup_file=$(get_latest_backup) || exit 1
                shift
                ;;
            --no-confirm)
                no_confirm=true
                shift
                ;;
            --drop-existing)
                drop_existing=true
                shift
                ;;
            -*)
                log_error "Unknown option: $1"
                show_usage
                exit 1
                ;;
            *)
                backup_file="$1"
                shift
                ;;
        esac
    done

    # Check if backup file is specified
    if [[ -z "$backup_file" ]]; then
        log_error "No backup file specified"
        echo ""
        show_usage
        exit 1
    fi

    # Verify backup file
    verify_backup "$backup_file" || exit 1

    # Check database connection
    check_db_connection || exit 1

    # Get current database info
    get_db_info

    # Confirm restore
    if [[ "$no_confirm" != true ]]; then
        echo ""
        log_warning "This will restore the database '${DB_NAME}' from:"
        log_warning "  ${backup_file}"
        echo ""

        if [[ "$drop_existing" == true ]]; then
            log_warning "The existing database will be DROPPED first!"
        else
            log_warning "Existing data may be overwritten or cause conflicts."
        fi

        echo ""
        read -p "Are you sure you want to continue? (yes/no): " confirm

        if [[ "$confirm" != "yes" ]]; then
            log_info "Restore cancelled"
            exit 0
        fi
    fi

    # Drop existing database if requested
    if [[ "$drop_existing" == true ]] && database_exists; then
        drop_database || exit 1
    fi

    # Create database if needed
    create_database || exit 1

    # Restore
    restore_database "$backup_file" || exit 1

    # Verify
    verify_restore || exit 1

    echo ""
    log_success "Database restore completed successfully!"
}

# Run main function
main "$@"
