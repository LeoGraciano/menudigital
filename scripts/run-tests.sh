#!/bin/bash

#
# Menu Digital - Test Runner Script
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
    echo "       Menu Digital - Test Runner"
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

    # Run backend tests
    print_section "Running backend tests..."
    echo "" >> "$FINAL_LOG"
    echo "Backend Tests:" >> "$FINAL_LOG"

    BACKEND_EXIT=0
    docker compose -f docker-compose.test.yml run --rm backend-test 2>&1 | tee -a "$LOG_DIR/backend-full-$TIMESTAMP.log" || BACKEND_EXIT=$?

    if [ $BACKEND_EXIT -eq 0 ]; then
        print_success "Backend tests passed"
        echo "  Status: PASSED" >> "$FINAL_LOG"
    else
        print_error "Backend tests failed (exit code: $BACKEND_EXIT)"
        echo "  Status: FAILED (exit code: $BACKEND_EXIT)" >> "$FINAL_LOG"
        echo "  See: logs/backend-test-result.log for details" >> "$FINAL_LOG"
    fi

    # Run frontend tests
    print_section "Running frontend tests..."
    echo "" >> "$FINAL_LOG"
    echo "Frontend Tests:" >> "$FINAL_LOG"

    FRONTEND_EXIT=0
    docker compose -f docker-compose.test.yml run --rm frontend-test 2>&1 | tee -a "$LOG_DIR/frontend-full-$TIMESTAMP.log" || FRONTEND_EXIT=$?

    if [ $FRONTEND_EXIT -eq 0 ]; then
        print_success "Frontend tests passed"
        echo "  Status: PASSED" >> "$FINAL_LOG"
    else
        print_error "Frontend tests failed (exit code: $FRONTEND_EXIT)"
        echo "  Status: FAILED (exit code: $FRONTEND_EXIT)" >> "$FINAL_LOG"
        echo "  See: logs/frontend-test-result.log for details" >> "$FINAL_LOG"
    fi

    # Final summary
    echo "" >> "$FINAL_LOG"
    echo "=========================" >> "$FINAL_LOG"
    echo "Summary:" >> "$FINAL_LOG"

    echo ""
    echo -e "${BLUE}=============================================="
    echo "                  SUMMARY"
    echo -e "==============================================${NC}"

    FINAL_EXIT=0

    if [ $BACKEND_EXIT -eq 0 ] && [ $FRONTEND_EXIT -eq 0 ]; then
        print_success "All tests passed!"
        echo "RESULT: SUCCESS - All tests passed" >> "$FINAL_LOG"
        echo ""
        echo -e "${GREEN}Log file: $FINAL_LOG${NC}"
    else
        print_error "Some tests failed!"
        echo "RESULT: FAILURE - Some tests failed" >> "$FINAL_LOG"
        FINAL_EXIT=1

        echo ""
        echo -e "${YELLOW}Check the following logs for details:${NC}"

        if [ $BACKEND_EXIT -ne 0 ]; then
            echo "  - $LOG_DIR/backend-test-result.log"
            echo "  - $LOG_DIR/backend-test-output.log"
        fi

        if [ $FRONTEND_EXIT -ne 0 ]; then
            echo "  - $LOG_DIR/frontend-test-result.log"
            echo "  - $LOG_DIR/frontend-lint-output.log"
            echo "  - $LOG_DIR/frontend-tsc-output.log"
            echo "  - $LOG_DIR/frontend-build-output.log"
        fi

        echo ""
        echo -e "${YELLOW}Full log: $FINAL_LOG${NC}"
    fi

    echo "" >> "$FINAL_LOG"
    echo "Completed at: $(date)" >> "$FINAL_LOG"

    exit $FINAL_EXIT
}

# Run main function
main "$@"
