#!/bin/bash

#
# Menu Digital - Test Runner Script
# Arquitetura Dioxus Fullstack Unificada
# Executa todos os testes em containers Docker isolados
#

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Script directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

# Log directory
LOG_DIR="$PROJECT_ROOT/logs"
TIMESTAMP=$(date +"%Y%m%d_%H%M%S")
FINAL_LOG="$LOG_DIR/test-run-$TIMESTAMP.log"

# Cleanup function
cleanup() {
    echo -e "${YELLOW}Cleaning up test containers and volumes...${NC}"
    cd "$PROJECT_ROOT"
    docker compose -f docker-compose.test.yml down -v --remove-orphans 2>/dev/null || true
    echo -e "${GREEN}Cleanup complete.${NC}"
}

# Trap to ensure cleanup on exit
trap cleanup EXIT

# Print header
print_header() {
    echo -e "${BLUE}"
    echo "=============================================="
    echo "   Menu Digital - Test Runner (Fullstack)"
    echo "=============================================="
    echo -e "${NC}"
}

# Print section
print_section() {
    echo -e "${BLUE}>>> $1${NC}"
}

# Print success
print_success() {
    echo -e "${GREEN}✓ $1${NC}"
}

# Print error
print_error() {
    echo -e "${RED}✗ $1${NC}"
}

# Main execution
main() {
    print_header

    cd "$PROJECT_ROOT"

    # Create logs directory
    mkdir -p "$LOG_DIR"

    # Initialize final log
    echo "Test Run: $TIMESTAMP" > "$FINAL_LOG"
    echo "=========================" >> "$FINAL_LOG"
    echo "" >> "$FINAL_LOG"

    print_section "Building test containers..."
    echo "Building containers..." >> "$FINAL_LOG"

    if ! docker compose -f docker-compose.test.yml build 2>&1 | tee -a "$LOG_DIR/build-$TIMESTAMP.log"; then
        print_error "Failed to build containers"
        echo "FAILURE: Container build failed" >> "$FINAL_LOG"
        exit 1
    fi
    print_success "Containers built successfully"

    # Run app tests (Dioxus Fullstack - Server Functions + Client)
    print_section "Running tests (Server Functions + Client)..."
    echo "" >> "$FINAL_LOG"
    echo "App Tests:" >> "$FINAL_LOG"

    APP_EXIT=0
    docker compose -f docker-compose.test.yml run --rm app-test 2>&1 | tee -a "$LOG_DIR/app-test-$TIMESTAMP.log" || APP_EXIT=$?

    if [ $APP_EXIT -eq 0 ]; then
        print_success "All tests passed"
        echo "  Status: PASSED" >> "$FINAL_LOG"
    else
        print_error "Tests failed (exit code: $APP_EXIT)"
        echo "  Status: FAILED (exit code: $APP_EXIT)" >> "$FINAL_LOG"
        echo "  See: logs/app-test-$TIMESTAMP.log for details" >> "$FINAL_LOG"
    fi

    # Final summary
    echo "" >> "$FINAL_LOG"
    echo "=========================" >> "$FINAL_LOG"
    echo "Summary:" >> "$FINAL_LOG"

    echo ""
    echo -e "${BLUE}=============================================="
    echo "                  SUMMARY"
    echo -e "==============================================${NC}"

    if [ $APP_EXIT -eq 0 ]; then
        print_success "All tests passed!"
        echo "RESULT: SUCCESS - All tests passed" >> "$FINAL_LOG"
        echo ""
        echo -e "${GREEN}Log file: $FINAL_LOG${NC}"
    else
        print_error "Some tests failed!"
        echo "RESULT: FAILURE - Some tests failed" >> "$FINAL_LOG"

        echo ""
        echo -e "${YELLOW}Check the following logs for details:${NC}"
        echo "  - $LOG_DIR/app-test-$TIMESTAMP.log"
        echo ""
        echo -e "${YELLOW}Full log: $FINAL_LOG${NC}"
    fi

    echo "" >> "$FINAL_LOG"
    echo "Completed at: $(date)" >> "$FINAL_LOG"

    exit $APP_EXIT
}

# Run main function
main "$@"
