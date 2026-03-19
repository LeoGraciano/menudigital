#!/bin/bash
# =============================================================================
# PostgreSQL Backup Script for Menu Digital
# =============================================================================
# Usage: ./backup-db.sh [options]
#
# Options:
#   -h, --host      Database host (default: localhost)
#   -p, --port      Database port (default: 5432)
#   -d, --database  Database name (default: menudigital)
#   -u, --user      Database user (default: menudigital)
#   -o, --output    Output directory (default: ./backups)
#   -r, --retain    Days to retain backups (default: 7)
#   --compress      Compress backup with gzip (default: true)
#   --help          Show this help message
#
# Environment variables:
#   PGPASSWORD      Database password (required)
#   DATABASE_URL    Full connection string (optional, overrides other options)
#
# Examples:
#   ./backup-db.sh
#   ./backup-db.sh -h db.example.com -d mydb -o /mnt/backups
#   PGPASSWORD=secret ./backup-db.sh
# =============================================================================

set -euo pipefail

# Default values
DB_HOST="${DB_HOST:-localhost}"
DB_PORT="${DB_PORT:-5432}"
DB_NAME="${DB_NAME:-menudigital}"
DB_USER="${DB_USER:-menudigital}"
OUTPUT_DIR="${BACKUP_DIR:-./backups}"
RETAIN_DAYS="${RETAIN_DAYS:-7}"
COMPRESS="${COMPRESS:-true}"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Logging functions
log_info() {
    echo -e "${GREEN}[INFO]${NC} $(date '+%Y-%m-%d %H:%M:%S') - $1"
}

log_warn() {
    echo -e "${YELLOW}[WARN]${NC} $(date '+%Y-%m-%d %H:%M:%S') - $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $(date '+%Y-%m-%d %H:%M:%S') - $1" >&2
}

# Show help
show_help() {
    head -30 "$0" | tail -27 | sed 's/^# //' | sed 's/^#//'
    exit 0
}

# Parse command line arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        -h|--host)
            DB_HOST="$2"
            shift 2
            ;;
        -p|--port)
            DB_PORT="$2"
            shift 2
            ;;
        -d|--database)
            DB_NAME="$2"
            shift 2
            ;;
        -u|--user)
            DB_USER="$2"
            shift 2
            ;;
        -o|--output)
            OUTPUT_DIR="$2"
            shift 2
            ;;
        -r|--retain)
            RETAIN_DAYS="$2"
            shift 2
            ;;
        --compress)
            COMPRESS="$2"
            shift 2
            ;;
        --help)
            show_help
            ;;
        *)
            log_error "Unknown option: $1"
            exit 1
            ;;
    esac
done

# Parse DATABASE_URL if provided
if [[ -n "${DATABASE_URL:-}" ]]; then
    # Extract components from URL: postgresql://user:pass@host:port/dbname
    if [[ "$DATABASE_URL" =~ postgresql://([^:]+):([^@]+)@([^:]+):([0-9]+)/(.+) ]]; then
        DB_USER="${BASH_REMATCH[1]}"
        PGPASSWORD="${BASH_REMATCH[2]}"
        DB_HOST="${BASH_REMATCH[3]}"
        DB_PORT="${BASH_REMATCH[4]}"
        DB_NAME="${BASH_REMATCH[5]}"
        export PGPASSWORD
    fi
fi

# Check for required tools
if ! command -v pg_dump &> /dev/null; then
    log_error "pg_dump not found. Please install PostgreSQL client tools."
    exit 1
fi

# Check for password
if [[ -z "${PGPASSWORD:-}" ]]; then
    log_error "PGPASSWORD environment variable not set"
    exit 1
fi

# Create output directory
mkdir -p "$OUTPUT_DIR"

# Generate backup filename with timestamp
TIMESTAMP=$(date '+%Y%m%d_%H%M%S')
BACKUP_FILE="${OUTPUT_DIR}/${DB_NAME}_${TIMESTAMP}.sql"

log_info "Starting backup of database: ${DB_NAME}"
log_info "Host: ${DB_HOST}:${DB_PORT}"
log_info "Output: ${BACKUP_FILE}"

# Perform backup
START_TIME=$(date +%s)

if [[ "$COMPRESS" == "true" ]]; then
    BACKUP_FILE="${BACKUP_FILE}.gz"
    pg_dump \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$DB_NAME" \
        --no-owner \
        --no-acl \
        --clean \
        --if-exists \
        --format=plain \
        | gzip > "$BACKUP_FILE"
else
    pg_dump \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$DB_NAME" \
        --no-owner \
        --no-acl \
        --clean \
        --if-exists \
        --format=plain \
        > "$BACKUP_FILE"
fi

END_TIME=$(date +%s)
DURATION=$((END_TIME - START_TIME))
FILE_SIZE=$(du -h "$BACKUP_FILE" | cut -f1)

log_info "Backup completed in ${DURATION}s"
log_info "File size: ${FILE_SIZE}"

# Clean up old backups
if [[ "$RETAIN_DAYS" -gt 0 ]]; then
    log_info "Cleaning up backups older than ${RETAIN_DAYS} days..."
    DELETED_COUNT=$(find "$OUTPUT_DIR" -name "${DB_NAME}_*.sql*" -mtime +${RETAIN_DAYS} -delete -print | wc -l)
    if [[ "$DELETED_COUNT" -gt 0 ]]; then
        log_info "Deleted ${DELETED_COUNT} old backup(s)"
    fi
fi

# Verify backup
if [[ -f "$BACKUP_FILE" ]]; then
    if [[ "$COMPRESS" == "true" ]]; then
        if gzip -t "$BACKUP_FILE" 2>/dev/null; then
            log_info "Backup verification: OK (gzip integrity check passed)"
        else
            log_error "Backup verification: FAILED (gzip integrity check failed)"
            exit 1
        fi
    else
        if [[ -s "$BACKUP_FILE" ]]; then
            log_info "Backup verification: OK (file is not empty)"
        else
            log_error "Backup verification: FAILED (file is empty)"
            exit 1
        fi
    fi
else
    log_error "Backup file not found: ${BACKUP_FILE}"
    exit 1
fi

# Output summary
echo ""
echo "============================================"
echo "  BACKUP SUMMARY"
echo "============================================"
echo "  Database:    ${DB_NAME}"
echo "  File:        ${BACKUP_FILE}"
echo "  Size:        ${FILE_SIZE}"
echo "  Duration:    ${DURATION}s"
echo "  Compressed:  ${COMPRESS}"
echo "============================================"

exit 0
