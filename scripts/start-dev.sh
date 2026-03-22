#!/bin/bash

#
# Menu Digital - Development Startup Script
#
# Arquitetura Dioxus Fullstack conforme documentacao oficial
# Inicia todo o ambiente de desenvolvimento via Docker com hot reload.
#
# Uso:
#   ./scripts/start-dev.sh                      # Inicia tudo (sem fixtures)
#   ./scripts/start-dev.sh --with-fixtures      # Inicia tudo + carrega fixtures
#   ./scripts/start-dev.sh --load-fixtures      # Alias para --with-fixtures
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
    echo -e "${CYAN}â•”â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•—${NC}"
    echo -e "${CYAN}â•‘${NC}   ${GREEN}Menu Digital - Dioxus Fullstack${NC}                         ${CYAN}â•‘${NC}"
    echo -e "${CYAN}â•šâ•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•${NC}"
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
    docker rmi menudigital-app 2>/dev/null || true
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

run_migrations() {
    print_status "Executando migrations (sqlx)..."
    docker compose -f "$COMPOSE_FILE" run --rm -T migrations
    if [ $? -eq 0 ]; then
        print_success "Migrations executadas"
    else
        print_error "Falha ao executar migrations"
        exit 1
    fi
}

wait_for_app() {
    print_status "Aguardando App (compilacao)..."
    local retries=300  # 5 minutos max (primeira compilacao demora)
    while [ $retries -gt 0 ]; do
        if curl -s http://localhost:8080/ &>/dev/null; then
            print_success "App pronto"
            return 0
        fi
        retries=$((retries - 1))
        sleep 1
    done
    print_warning "App ainda iniciando (verifique os logs)"
}

load_fixtures() {
    print_status "Carregando fixtures..."

    # Fixtures estao montados em /fixtures no container postgres
    for fixture in fixtures/*.sql; do
        if [ -f "$fixture" ]; then
            filename=$(basename "$fixture")
            echo "  Carregando: $filename"
            docker compose -f "$COMPOSE_FILE" exec -T postgres \
                psql -U menudigital -d menudigital -q -f "/fixtures/$filename" 2>/dev/null || true
        fi
    done

    print_success "Fixtures carregados"
}

show_logs() {
    docker compose -f "$COMPOSE_FILE" logs -f
}

start_db_only() {
    local with_fixtures="$1"
    print_status "Iniciando PostgreSQL + Migrations..."
    # Iniciar migrations que depende do postgres
    docker compose -f "$COMPOSE_FILE" up -d migrations
    wait_for_postgres

    # Aguardar migrations completar
    print_status "Aguardando migrations..."
    docker compose -f "$COMPOSE_FILE" up migrations
    print_success "Migrations executadas"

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
        # Garantir que app seja construÃ­do com target correto
        print_status "Construindo imagem app com target development..."
        docker compose -f "$COMPOSE_FILE" build app
    fi

    # Iniciar todos os servicos (postgres -> migrations -> app)
    # O docker-compose cuida da orquestracao via depends_on
    print_status "Iniciando servicos (postgres -> migrations -> app)..."
    docker compose -f "$COMPOSE_FILE" up -d $build_flag app

    # Aguardar postgres ficar pronto (para fixtures)
    wait_for_postgres

    # Carregar fixtures apos migrations
    if [ "$with_fixtures" == "true" ]; then
        load_fixtures
    fi

    echo ""
    echo -e "  ${YELLOW}Compilando...${NC} (primeira vez demora alguns minutos)"
    echo ""
    echo -e "  Acompanhe os logs: ${CYAN}./scripts/start-dev.sh --logs${NC}"
    echo ""

    # Aguardar app ficar pronto
    wait_for_app

    show_urls
}

show_urls() {
    echo ""
    echo -e "${GREEN}â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•${NC}"
    echo -e "${GREEN}  Ambiente de desenvolvimento iniciado!${NC}"
    echo -e "${GREEN}â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•${NC}"
    echo ""
    echo -e "  ${CYAN}App:${NC}       http://localhost:8080"
    echo -e "  ${CYAN}Postgres:${NC}  localhost:5432"
    echo ""
    echo -e "  ${YELLOW}Arquitetura:${NC} Dioxus Fullstack (Server Functions)"
    echo -e "  ${YELLOW}Hot Reload:${NC}  Edite arquivos em packages/web/src/ e veja as mudancas"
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
        --with-fixtures|--load-fixtures|-f)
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
        echo "  (nenhuma)        Inicia PostgreSQL + App (Dioxus Fullstack)"
        echo "  --with-fixtures, --load-fixtures, -f  Carrega fixtures de desenvolvimento"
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
        echo "  $0 --load-fixtures          # Alias para --with-fixtures"
        echo "  $0 -f                       # Alias curto para --load-fixtures"
        echo "  $0 --build --with-fixtures  # Rebuild + fixtures"
        ;;
    *)
        start_services "" "$WITH_FIXTURES"
        ;;
esac
