#!/bin/bash

#
# Menu Digital - Production Startup Script
#
# Arquitetura Dioxus Fullstack Unificada
# Inicia todo o ambiente via Docker (PostgreSQL + App)
# Imagens são buildadas e executadas em modo produção.
#
# Uso:
#   ./scripts/start-prod.sh              # Inicia tudo
#   ./scripts/start-prod.sh --build      # Rebuild das imagens
#   ./scripts/start-prod.sh --clean      # Limpa volumes e reinicia
#   ./scripts/start-prod.sh --stop       # Para tudo
#   ./scripts/start-prod.sh --logs       # Mostra logs
#   ./scripts/start-prod.sh --with-fixtures  # Carrega fixtures (apenas dev/staging)
#

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m'

# Script directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_ROOT"

# Functions
print_header() {
    echo ""
    echo -e "${CYAN}╔════════════════════════════════════════════════════════════╗${NC}"
    echo -e "${CYAN}║${NC}     ${GREEN}Menu Digital - Production (Dioxus Fullstack)${NC}          ${CYAN}║${NC}"
    echo -e "${CYAN}╚════════════════════════════════════════════════════════════╝${NC}"
    echo ""
}

print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[OK]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

check_docker() {
    if ! command -v docker &> /dev/null; then
        print_error "Docker não encontrado. Por favor, instale o Docker."
        exit 1
    fi

    if ! docker info &> /dev/null; then
        print_error "Docker não está rodando. Por favor, inicie o Docker."
        exit 1
    fi

    print_success "Docker disponível"
}

check_env() {
    if [ ! -f ".env" ]; then
        print_warning "Arquivo .env não encontrado. Criando com valores padrão..."
        cat > .env << 'EOF'
# Menu Digital - Environment Variables (Production)
# IMPORTANTE: Altere JWT_SECRET para um valor seguro em produção!

JWT_SECRET=CHANGE-THIS-TO-A-SECURE-SECRET-IN-PRODUCTION
JWT_ACCESS_EXPIRES_IN=900
JWT_REFRESH_EXPIRES_IN=604800

# PostgreSQL
POSTGRES_PASSWORD=menudigital

# Logs
RUST_LOG=info
EOF
        print_warning "Edite o arquivo .env antes de usar em produção!"
    fi
}

stop_containers() {
    print_status "Parando containers..."
    docker compose down --remove-orphans 2>/dev/null || true
    print_success "Containers parados"
}

clean_all() {
    print_status "Limpando volumes e imagens..."
    docker compose down -v --remove-orphans 2>/dev/null || true
    docker rmi menudigital-app 2>/dev/null || true
    print_success "Limpeza concluída"
}

wait_for_postgres() {
    print_status "Aguardando PostgreSQL..."
    local retries=30
    while [ $retries -gt 0 ]; do
        if docker compose exec -T postgres pg_isready -U menudigital -d menudigital &>/dev/null; then
            print_success "PostgreSQL pronto"
            return 0
        fi
        retries=$((retries - 1))
        sleep 1
    done
    print_error "PostgreSQL não iniciou a tempo"
    exit 1
}

wait_for_app() {
    print_status "Aguardando App..."
    local retries=120
    while [ $retries -gt 0 ]; do
        if curl -s http://localhost:3000/ &>/dev/null; then
            print_success "App pronto"
            return 0
        fi
        retries=$((retries - 1))
        sleep 2
    done
    print_warning "App ainda iniciando... verifique os logs"
}

load_fixtures() {
    print_status "Carregando fixtures..."

    # Fixtures estão no diretório raiz do projeto
    for fixture in fixtures/*.sql; do
        if [ -f "$fixture" ]; then
            filename=$(basename "$fixture")
            echo "  Carregando: $filename"
            docker compose exec -T postgres \
                psql -U menudigital -d menudigital -q < "$fixture" 2>/dev/null || true
        fi
    done

    print_success "Fixtures carregados"
}

show_logs() {
    docker compose logs -f
}

start_services() {
    local build_flag=""
    local with_fixtures="$2"

    if [ "$1" == "--build" ]; then
        build_flag="--build"
        print_status "Rebuild das imagens habilitado (isso pode demorar)"
    fi

    print_status "Iniciando containers..."
    docker compose up -d $build_flag

    wait_for_postgres

    # App roda migrations automaticamente via init_pool
    print_status "App executando migrations..."
    sleep 5

    # Carregar fixtures se solicitado
    if [ "$with_fixtures" == "true" ]; then
        load_fixtures
    fi

    wait_for_app

    show_urls
}

show_urls() {
    echo ""
    echo -e "${GREEN}═══════════════════════════════════════════════════════════════${NC}"
    echo -e "${GREEN}  Ambiente de produção iniciado com sucesso!${NC}"
    echo -e "${GREEN}═══════════════════════════════════════════════════════════════${NC}"
    echo ""
    echo -e "  ${CYAN}App:${NC}       http://localhost:3000"
    echo -e "  ${CYAN}Postgres:${NC}  localhost:5432 (interno)"
    echo ""
    echo -e "  ${YELLOW}Arquitetura:${NC} Dioxus Fullstack (Server Functions)"
    echo ""
    echo -e "  ${YELLOW}Comandos úteis:${NC}"
    echo -e "    ./scripts/start-prod.sh --logs    # Ver logs"
    echo -e "    ./scripts/start-prod.sh --stop    # Parar tudo"
    echo -e "    docker compose ps                 # Status dos containers"
    echo ""
}

# Main
print_header
check_docker
check_env

# Parse arguments
WITH_FIXTURES="false"
ACTION=""

for arg in "$@"; do
    case "$arg" in
        --with-fixtures)
            WITH_FIXTURES="true"
            ;;
        --stop|--clean|--build|--logs|--help|-h)
            ACTION="$arg"
            ;;
        *)
            if [ -z "$ACTION" ]; then
                ACTION="$arg"
            fi
            ;;
    esac
done

case "${ACTION:-}" in
    --stop)
        stop_containers
        ;;
    --clean)
        clean_all
        start_services --build "$WITH_FIXTURES"
        ;;
    --build)
        start_services --build "$WITH_FIXTURES"
        ;;
    --logs)
        show_logs
        ;;
    --help|-h)
        echo "Uso: $0 [opção]"
        echo ""
        echo "Opções:"
        echo "  (nenhuma)        Inicia o ambiente de produção"
        echo "  --build          Rebuild das imagens Docker"
        echo "  --clean          Limpa volumes e reinicia do zero"
        echo "  --stop           Para todos os containers"
        echo "  --logs           Mostra logs em tempo real"
        echo "  --with-fixtures  Carrega fixtures (apenas dev/staging)"
        echo "  --help           Mostra esta ajuda"
        ;;
    *)
        start_services "" "$WITH_FIXTURES"
        ;;
esac
