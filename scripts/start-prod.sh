#!/bin/bash

#
# Menu Digital - Production Startup Script
#
# Inicia todo o ambiente via Docker (PostgreSQL + Backend + Frontend)
# Imagens são buildadas e executadas em modo produção.
#
# Uso:
#   ./scripts/start-prod.sh              # Inicia tudo
#   ./scripts/start-prod.sh --build      # Rebuild das imagens
#   ./scripts/start-prod.sh --clean      # Limpa volumes e reinicia
#   ./scripts/start-prod.sh --stop       # Para tudo
#   ./scripts/start-prod.sh --logs       # Mostra logs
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
    echo -e "${CYAN}║${NC}           ${GREEN}Menu Digital - Production Environment${NC}            ${CYAN}║${NC}"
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
        print_error "Docker nao encontrado. Por favor, instale o Docker."
        exit 1
    fi

    if ! docker info &> /dev/null; then
        print_error "Docker nao esta rodando. Por favor, inicie o Docker."
        exit 1
    fi

    print_success "Docker disponivel"
}

check_env() {
    if [ ! -f ".env" ]; then
        print_warning "Arquivo .env nao encontrado. Criando com valores padrao..."
        cat > .env << 'EOF'
# Menu Digital - Environment Variables (Production)
# IMPORTANTE: Altere JWT_SECRET para um valor seguro em producao!

JWT_SECRET=CHANGE-THIS-TO-A-SECURE-SECRET-IN-PRODUCTION
JWT_ACCESS_EXPIRES_IN=900
JWT_REFRESH_EXPIRES_IN=604800

# PostgreSQL
POSTGRES_USER=menudigital
POSTGRES_PASSWORD=menudigital
POSTGRES_DB=menudigital

# Logs
RUST_LOG=info
EOF
        print_warning "Edite o arquivo .env antes de usar em producao!"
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
    docker rmi menudigital-backend menudigital-frontend 2>/dev/null || true
    print_success "Limpeza concluida"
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
    print_error "PostgreSQL nao iniciou a tempo"
    exit 1
}

wait_for_backend() {
    print_status "Aguardando Backend..."
    local retries=60
    while [ $retries -gt 0 ]; do
        if curl -s http://localhost:3001/health &>/dev/null; then
            print_success "Backend pronto"
            return 0
        fi
        retries=$((retries - 1))
        sleep 2
    done
    print_warning "Backend ainda iniciando... verifique os logs"
}

wait_for_frontend() {
    print_status "Aguardando Frontend..."
    local retries=60
    while [ $retries -gt 0 ]; do
        if curl -s http://localhost:3000 &>/dev/null; then
            print_success "Frontend pronto"
            return 0
        fi
        retries=$((retries - 1))
        sleep 2
    done
    print_warning "Frontend ainda iniciando... verifique os logs"
}

load_fixtures() {
    print_status "Carregando fixtures..."

    for fixture in backend/fixtures/*.sql; do
        if [ -f "$fixture" ]; then
            docker compose exec -T postgres \
                psql -U menudigital -d menudigital -q -f - < "$fixture" 2>/dev/null || true
        fi
    done

    print_success "Fixtures carregados"
}

show_logs() {
    docker compose logs -f
}

start_services() {
    local build_flag=""
    if [ "$1" == "--build" ]; then
        build_flag="--build"
        print_status "Rebuild das imagens habilitado (isso pode demorar)"
    fi

    print_status "Iniciando containers..."
    docker compose up -d $build_flag

    wait_for_postgres

    # Backend roda migrations automaticamente
    print_status "Backend executando migrations..."
    sleep 5

    load_fixtures

    wait_for_backend
    wait_for_frontend

    show_urls
}

show_urls() {
    echo ""
    echo -e "${GREEN}═══════════════════════════════════════════════════════════════${NC}"
    echo -e "${GREEN}  Ambiente de producao iniciado com sucesso!${NC}"
    echo -e "${GREEN}═══════════════════════════════════════════════════════════════${NC}"
    echo ""
    echo -e "  ${CYAN}Frontend:${NC}  http://localhost:3000"
    echo -e "  ${CYAN}Backend:${NC}   http://localhost:3001"
    echo -e "  ${CYAN}Postgres:${NC}  localhost:5432 (interno)"
    echo ""
    echo -e "  ${YELLOW}Comandos uteis:${NC}"
    echo -e "    ./scripts/start-prod.sh --logs    # Ver logs"
    echo -e "    ./scripts/start-prod.sh --stop    # Parar tudo"
    echo -e "    docker compose ps                 # Status dos containers"
    echo ""
}

# Main
print_header
check_docker
check_env

case "${1:-}" in
    --stop)
        stop_containers
        ;;
    --clean)
        clean_all
        start_services --build
        ;;
    --build)
        start_services --build
        ;;
    --logs)
        show_logs
        ;;
    --help|-h)
        echo "Uso: $0 [opcao]"
        echo ""
        echo "Opcoes:"
        echo "  (nenhuma)    Inicia o ambiente de producao"
        echo "  --build      Rebuild das imagens Docker"
        echo "  --clean      Limpa volumes e reinicia do zero"
        echo "  --stop       Para todos os containers"
        echo "  --logs       Mostra logs em tempo real"
        echo "  --help       Mostra esta ajuda"
        ;;
    *)
        start_services
        ;;
esac
