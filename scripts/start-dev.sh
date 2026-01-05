#!/bin/bash

#
# Menu Digital - Development Startup Script
#
# Inicia todo o ambiente de desenvolvimento via Docker com hot reload.
# Nao precisa instalar Rust, Dioxus ou qualquer dependencia localmente.
#
# Uso:
#   ./scripts/start-dev.sh                      # Inicia tudo (sem fixtures)
#   ./scripts/start-dev.sh --with-fixtures      # Inicia tudo + carrega fixtures
#   ./scripts/start-dev.sh --build              # Rebuild das imagens
#   ./scripts/start-dev.sh --clean              # Limpa tudo e reinicia
#   ./scripts/start-dev.sh --stop               # Para tudo
#   ./scripts/start-dev.sh --logs               # Mostra logs
#   ./scripts/start-dev.sh --db-only            # Apenas PostgreSQL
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

# Compose file
COMPOSE_FILE="docker-compose.dev.yml"

# Functions
print_header() {
    echo ""
    echo -e "${CYAN}╔════════════════════════════════════════════════════════════╗${NC}"
    echo -e "${CYAN}║${NC}       ${GREEN}Menu Digital - Development (Docker)${NC}                 ${CYAN}║${NC}"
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
        print_error "Docker nao encontrado."
        echo "Instale: https://docs.docker.com/get-docker/"
        exit 1
    fi

    if ! docker info &> /dev/null; then
        print_error "Docker nao esta rodando. Inicie o Docker Desktop."
        exit 1
    fi

    print_success "Docker disponivel"
}

stop_containers() {
    print_status "Parando containers..."
    docker compose -f "$COMPOSE_FILE" down --remove-orphans 2>/dev/null || true
    print_success "Containers parados"
}

clean_all() {
    print_status "Limpando volumes e imagens..."
    docker compose -f "$COMPOSE_FILE" down -v --remove-orphans 2>/dev/null || true
    docker rmi menudigital-backend-dev menudigital-frontend-dev 2>/dev/null || true
    print_success "Limpeza concluida"
}

wait_for_postgres() {
    print_status "Aguardando PostgreSQL..."
    local retries=30
    while [ $retries -gt 0 ]; do
        if docker compose -f "$COMPOSE_FILE" exec -T postgres pg_isready -U menudigital -d menudigital &>/dev/null; then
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
    print_status "Aguardando Backend (migrations + compilacao)..."
    local retries=120  # 2 minutos max
    while [ $retries -gt 0 ]; do
        if curl -s http://localhost:3001/api/v1/health &>/dev/null; then
            print_success "Backend pronto"
            return 0
        fi
        retries=$((retries - 1))
        sleep 1
    done
    print_warning "Backend ainda iniciando (verifique os logs)"
}

load_fixtures() {
    print_status "Carregando fixtures..."

    for fixture in backend/fixtures/*.sql; do
        if [ -f "$fixture" ]; then
            filename=$(basename "$fixture")
            echo "  Carregando: $filename"
            docker compose -f "$COMPOSE_FILE" exec -T postgres \
                psql -U menudigital -d menudigital -q < "$fixture" 2>/dev/null || true
        fi
    done

    print_success "Fixtures carregados"
}

show_logs() {
    docker compose -f "$COMPOSE_FILE" logs -f
}

start_db_only() {
    local with_fixtures="$1"
    print_status "Iniciando apenas PostgreSQL..."
    docker compose -f "$COMPOSE_FILE" up -d postgres
    wait_for_postgres

    if [ "$with_fixtures" == "true" ]; then
        load_fixtures
    fi

    echo ""
    print_success "PostgreSQL rodando em localhost:5432"
    echo ""
    echo -e "  ${CYAN}Conexao:${NC} postgres://menudigital:menudigital@localhost:5432/menudigital"
    echo ""
    echo -e "  ${YELLOW}Para parar:${NC} ./scripts/start-dev.sh --stop"
}

start_services() {
    local build_flag=""
    local with_fixtures="$2"

    if [ "$1" == "--build" ]; then
        build_flag="--build"
        print_status "Rebuild das imagens habilitado (primeira vez demora ~5-10min)"
    fi

    # Iniciar containers sequencialmente para evitar problemas no Windows
    print_status "Iniciando PostgreSQL..."
    docker compose -f "$COMPOSE_FILE" up -d $build_flag postgres
    wait_for_postgres

    print_status "Iniciando Backend..."
    docker compose -f "$COMPOSE_FILE" up -d $build_flag backend

    # Aguardar backend aplicar migrations antes de carregar fixtures
    wait_for_backend

    if [ "$with_fixtures" == "true" ]; then
        load_fixtures
    fi

    print_status "Iniciando Frontend..."
    docker compose -f "$COMPOSE_FILE" up -d $build_flag frontend

    print_status "Aguardando servicos iniciarem..."
    echo ""
    echo -e "  ${YELLOW}Frontend compilando...${NC} (primeira vez demora alguns minutos)"
    echo ""
    echo -e "  Acompanhe os logs: ${CYAN}./scripts/start-dev.sh --logs${NC}"
    echo ""

    show_urls
}

show_urls() {
    echo ""
    echo -e "${GREEN}═══════════════════════════════════════════════════════════════${NC}"
    echo -e "${GREEN}  Ambiente de desenvolvimento iniciado!${NC}"
    echo -e "${GREEN}═══════════════════════════════════════════════════════════════${NC}"
    echo ""
    echo -e "  ${CYAN}Frontend:${NC}  http://localhost:8080"
    echo -e "  ${CYAN}Backend:${NC}   http://localhost:3001"
    echo -e "  ${CYAN}Postgres:${NC}  localhost:5432"
    echo ""
    echo -e "  ${YELLOW}Hot Reload:${NC} Edite arquivos em src/ e veja as mudancas automaticamente"
    echo ""
    echo -e "  ${YELLOW}Usuarios de teste:${NC}"
    echo -e "    Super Admin:  admin@menudigital.com / Test@123"
    echo -e "    Restaurante:  joao@bomsabor.com / Test@123"
    echo -e "    Pub:          patrick@pubirlandes.com / Test@123"
    echo ""
    echo -e "  ${YELLOW}Comandos:${NC}"
    echo -e "    ./scripts/start-dev.sh --logs    # Ver logs"
    echo -e "    ./scripts/start-dev.sh --stop    # Parar tudo"
    echo ""
}

# Main
print_header
check_docker

# Parse arguments
WITH_FIXTURES="false"
ACTION=""

for arg in "$@"; do
    case "$arg" in
        --with-fixtures)
            WITH_FIXTURES="true"
            ;;
        --stop|--clean|--build|--logs|--db-only|--help|-h)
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
    --db-only)
        start_db_only "$WITH_FIXTURES"
        ;;
    --help|-h)
        echo "Uso: $0 [opcao]"
        echo ""
        echo "Opcoes:"
        echo "  (nenhuma)        Inicia PostgreSQL + Backend + Frontend"
        echo "  --with-fixtures  Carrega fixtures de desenvolvimento"
        echo "  --build          Rebuild das imagens Docker"
        echo "  --clean          Limpa volumes e reinicia do zero"
        echo "  --stop           Para todos os containers"
        echo "  --logs           Mostra logs em tempo real"
        echo "  --db-only        Apenas PostgreSQL"
        echo "  --help           Mostra esta ajuda"
        echo ""
        echo "Exemplos:"
        echo "  $0                          # Inicia sem fixtures"
        echo "  $0 --with-fixtures          # Inicia com fixtures"
        echo "  $0 --build --with-fixtures  # Rebuild + fixtures"
        ;;
    *)
        start_services "" "$WITH_FIXTURES"
        ;;
esac
