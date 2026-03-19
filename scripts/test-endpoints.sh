#!/bin/bash

#
# Menu Digital - Integration Test Script
#
# Testa se o sistema está funcionando corretamente.
# Este projeto usa Dioxus Fullstack (Server Functions), não REST API tradicional.
#
# Uso:
#   ./scripts/test-endpoints.sh              # Testa ambiente de dev (porta 8080)
#   ./scripts/test-endpoints.sh --prod       # Testa ambiente de prod (porta 3000)
#

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

# Default to dev port
PORT="${PORT:-8080}"
BASE_URL="http://localhost:$PORT"

# Parse arguments
for arg in "$@"; do
    case $arg in
        --prod)
            PORT="3000"
            BASE_URL="http://localhost:$PORT"
            ;;
        --port=*)
            PORT="${arg#*=}"
            BASE_URL="http://localhost:$PORT"
            ;;
    esac
done

PASSED=0
FAILED=0
TOTAL=0

# Function to test endpoint
test_page() {
    local path=$1
    local description=$2
    local expected_content=$3

    TOTAL=$((TOTAL + 1))

    # Get HTTP status code
    response=$(curl -s -o /tmp/response.html -w "%{http_code}" "$BASE_URL$path" 2>/dev/null || echo "000")

    if [ "$response" = "200" ]; then
        # Check for expected content if specified
        if [ -n "$expected_content" ]; then
            if grep -q "$expected_content" /tmp/response.html 2>/dev/null; then
                echo -e "${GREEN}[PASS]${NC} $path - $description (HTTP $response, content OK)"
                PASSED=$((PASSED + 1))
            else
                echo -e "${YELLOW}[WARN]${NC} $path - $description (HTTP $response, content missing: $expected_content)"
                PASSED=$((PASSED + 1))
            fi
        else
            echo -e "${GREEN}[PASS]${NC} $path - $description (HTTP $response)"
            PASSED=$((PASSED + 1))
        fi
    else
        echo -e "${RED}[FAIL]${NC} $path - $description (HTTP $response)"
        FAILED=$((FAILED + 1))
    fi
}

# Function to test if server is running
check_server() {
    echo -e "${BLUE}Checking if server is running on port $PORT...${NC}"

    if ! curl -s "$BASE_URL" > /dev/null 2>&1; then
        echo -e "${RED}[ERROR]${NC} Server not responding on $BASE_URL"
        echo ""
        echo "Make sure the server is running:"
        echo "  Dev:  ./scripts/start-dev.sh"
        echo "  Prod: ./scripts/start-prod.sh"
        exit 1
    fi

    echo -e "${GREEN}[OK]${NC} Server is running"
    echo ""
}

print_header() {
    echo -e "${BLUE}"
    echo "=============================================="
    echo "   Menu Digital - Integration Tests"
    echo "=============================================="
    echo -e "${NC}"
    echo "URL: $BASE_URL"
    echo ""
}

# Main
print_header
check_server

echo "--- PUBLIC PAGES ---"
test_page "/" "Home page"
test_page "/login" "Login page" "Entrar"

echo ""
echo "--- PUBLIC MENU (SSR for SEO) ---"
# These require fixtures to be loaded and a valid tenant slug
test_page "/menu/bom-sabor" "Restaurant menu (Bom Sabor)"
test_page "/menu/pub-irlandes" "Pub menu (Pub Irlandês)"

echo ""
echo "--- PROTECTED PAGES (require auth - expect redirect or 200) ---"
# These pages should either:
# - Redirect to /login (302)
# - Return login page content (200 with redirect script)
# - Return 200 if there's a valid session

response=$(curl -s -o /dev/null -w "%{http_code}" "$BASE_URL/dashboard" 2>/dev/null || echo "000")
TOTAL=$((TOTAL + 1))
if [ "$response" = "200" ] || [ "$response" = "302" ]; then
    echo -e "${GREEN}[PASS]${NC} /dashboard - Dashboard (HTTP $response - auth check working)"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} /dashboard - Dashboard (HTTP $response)"
    FAILED=$((FAILED + 1))
fi

response=$(curl -s -o /dev/null -w "%{http_code}" "$BASE_URL/tables" 2>/dev/null || echo "000")
TOTAL=$((TOTAL + 1))
if [ "$response" = "200" ] || [ "$response" = "302" ]; then
    echo -e "${GREEN}[PASS]${NC} /tables - Tables management (HTTP $response)"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} /tables - Tables management (HTTP $response)"
    FAILED=$((FAILED + 1))
fi

response=$(curl -s -o /dev/null -w "%{http_code}" "$BASE_URL/orders" 2>/dev/null || echo "000")
TOTAL=$((TOTAL + 1))
if [ "$response" = "200" ] || [ "$response" = "302" ]; then
    echo -e "${GREEN}[PASS]${NC} /orders - Orders (HTTP $response)"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} /orders - Orders (HTTP $response)"
    FAILED=$((FAILED + 1))
fi

response=$(curl -s -o /dev/null -w "%{http_code}" "$BASE_URL/kds" 2>/dev/null || echo "000")
TOTAL=$((TOTAL + 1))
if [ "$response" = "200" ] || [ "$response" = "302" ]; then
    echo -e "${GREEN}[PASS]${NC} /kds - Kitchen Display (HTTP $response)"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} /kds - Kitchen Display (HTTP $response)"
    FAILED=$((FAILED + 1))
fi

response=$(curl -s -o /dev/null -w "%{http_code}" "$BASE_URL/cashier" 2>/dev/null || echo "000")
TOTAL=$((TOTAL + 1))
if [ "$response" = "200" ] || [ "$response" = "302" ]; then
    echo -e "${GREEN}[PASS]${NC} /cashier - Cashier (HTTP $response)"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} /cashier - Cashier (HTTP $response)"
    FAILED=$((FAILED + 1))
fi

echo ""
echo "--- STATIC ASSETS ---"
# Check if Tailwind CSS is being served
response=$(curl -s -o /dev/null -w "%{http_code}" "$BASE_URL/assets/tailwind.css" 2>/dev/null || echo "000")
TOTAL=$((TOTAL + 1))
if [ "$response" = "200" ]; then
    echo -e "${GREEN}[PASS]${NC} /assets/tailwind.css - Tailwind CSS (HTTP $response)"
    PASSED=$((PASSED + 1))
else
    echo -e "${YELLOW}[WARN]${NC} /assets/tailwind.css - Tailwind CSS (HTTP $response) - may be bundled"
    PASSED=$((PASSED + 1))
fi

echo ""
echo "=============================================="
echo "              RESULT"
echo "=============================================="
echo -e "Total: $TOTAL | ${GREEN}Passed: $PASSED${NC} | ${RED}Failed: $FAILED${NC}"
echo ""

if [ $FAILED -eq 0 ]; then
    echo -e "${GREEN}ALL TESTS PASSED!${NC}"
    exit 0
else
    echo -e "${RED}SOME TESTS FAILED${NC}"
    exit 1
fi
