#!/bin/bash
# =============================================================================
# Menu Digital - Deploy CLI
# Executa build, testes e deploy via Docker
# =============================================================================

set -e

# Cores para output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Diretório do projeto
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_DIR"

# =============================================================================
# Funções de utilidade
# =============================================================================

log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

show_help() {
    cat << EOF
Menu Digital - Deploy CLI

Uso: ./scripts/deploy.sh [comando] [opções]

Comandos:
  build         Faz build da imagem de produção
  test          Executa os testes em container isolado
  deploy        Executa build, testes e inicia produção
  start         Inicia a aplicação em produção (sem rebuild)
  stop          Para todos os containers
  logs          Mostra logs da aplicação
  status        Mostra status dos containers
  clean         Remove containers, imagens e volumes

Opções:
  --skip-tests  Pula os testes (apenas para deploy)
  --no-cache    Build sem cache do Docker
  -h, --help    Mostra esta ajuda

Exemplos:
  ./scripts/deploy.sh deploy              # Build + Testes + Start
  ./scripts/deploy.sh deploy --skip-tests # Build + Start (sem testes)
  ./scripts/deploy.sh test                # Apenas testes
  ./scripts/deploy.sh build --no-cache    # Build sem cache
EOF
}

# =============================================================================
# Comandos
# =============================================================================

cmd_build() {
    local no_cache=""

    if [[ "$1" == "--no-cache" ]]; then
        no_cache="--no-cache"
        log_info "Building sem cache..."
    fi

    log_info "Iniciando build de produção..."

    # Build da imagem de produção
    docker compose -f docker-compose.yml build $no_cache

    if [ $? -eq 0 ]; then
        log_success "Build de produção concluído!"
    else
        log_error "Falha no build de produção"
        exit 1
    fi
}

cmd_test() {
    log_info "Iniciando ambiente de testes..."

    # Limpar containers de teste anteriores
    docker compose -f docker-compose.test.yml down -v 2>/dev/null || true

    log_info "Executando build de teste..."
    docker compose -f docker-compose.test.yml build

    log_info "Iniciando banco de dados de teste..."
    docker compose -f docker-compose.test.yml up -d postgres

    log_info "Aguardando banco ficar pronto..."
    sleep 5

    log_info "Executando migrations de teste..."
    docker compose -f docker-compose.test.yml up migrations

    log_info "Executando testes..."
    docker compose -f docker-compose.test.yml up --abort-on-container-exit --exit-code-from test test
    TEST_EXIT=$?

    # Cleanup
    log_info "Limpando ambiente de testes..."
    docker compose -f docker-compose.test.yml down -v

    if [ $TEST_EXIT -eq 0 ]; then
        log_success "Todos os testes passaram!"
        return 0
    else
        log_error "Alguns testes falharam (exit code: $TEST_EXIT)"
        return 1
    fi
}

cmd_deploy() {
    local skip_tests=false
    local no_cache=""

    for arg in "$@"; do
        case $arg in
            --skip-tests)
                skip_tests=true
                ;;
            --no-cache)
                no_cache="--no-cache"
                ;;
        esac
    done

    echo ""
    echo "=============================================="
    echo "  Menu Digital - Deploy Pipeline"
    echo "=============================================="
    echo ""

    # Step 1: Build
    log_info "Step 1/3: Build de produção"
    cmd_build $no_cache

    # Step 2: Tests
    if [ "$skip_tests" = true ]; then
        log_warning "Step 2/3: Testes PULADOS (--skip-tests)"
    else
        log_info "Step 2/3: Executando testes"
        if ! cmd_test; then
            log_error "Deploy abortado: testes falharam"
            exit 1
        fi
    fi

    # Step 3: Start
    log_info "Step 3/3: Iniciando aplicação"
    cmd_start

    echo ""
    echo "=============================================="
    log_success "Deploy concluído com sucesso!"
    echo "=============================================="
    echo ""
    log_info "Aplicação disponível em: http://localhost:3000"
    echo ""
}

cmd_start() {
    log_info "Parando containers existentes..."
    docker compose -f docker-compose.yml down 2>/dev/null || true

    log_info "Iniciando aplicação em produção..."
    docker compose -f docker-compose.yml up -d

    log_info "Aguardando aplicação iniciar..."

    # Aguardar até 60 segundos pela aplicação
    local max_attempts=30
    local attempt=0

    while [ $attempt -lt $max_attempts ]; do
        if curl -s http://localhost:3000 > /dev/null 2>&1; then
            log_success "Aplicação iniciada com sucesso!"
            log_info "Disponível em: http://localhost:3000"
            return 0
        fi

        attempt=$((attempt + 1))
        echo -n "."
        sleep 2
    done

    echo ""
    log_warning "Aplicação pode ainda estar iniciando..."
    log_info "Use './scripts/deploy.sh logs' para verificar"
}

cmd_stop() {
    log_info "Parando todos os containers..."
    docker compose -f docker-compose.yml down
    docker compose -f docker-compose.dev.yml down 2>/dev/null || true
    docker compose -f docker-compose.test.yml down -v 2>/dev/null || true
    log_success "Containers parados!"
}

cmd_logs() {
    log_info "Mostrando logs da aplicação (Ctrl+C para sair)..."
    docker compose -f docker-compose.yml logs -f app
}

cmd_status() {
    echo ""
    echo "=== Containers de Produção ==="
    docker compose -f docker-compose.yml ps

    echo ""
    echo "=== Containers de Desenvolvimento ==="
    docker compose -f docker-compose.dev.yml ps 2>/dev/null || echo "Nenhum container de desenvolvimento"

    echo ""
    echo "=== Imagens do Projeto ==="
    docker images | grep -E "menudigital|REPOSITORY" || echo "Nenhuma imagem encontrada"

    echo ""
    echo "=== Volumes do Projeto ==="
    docker volume ls | grep -E "menudigital|VOLUME" || echo "Nenhum volume encontrado"
}

cmd_clean() {
    log_warning "Isso irá remover todos os containers, imagens e volumes do projeto!"
    read -p "Tem certeza? (y/N): " confirm

    if [[ "$confirm" != "y" && "$confirm" != "Y" ]]; then
        log_info "Operação cancelada"
        exit 0
    fi

    log_info "Parando containers..."
    docker compose -f docker-compose.yml down -v 2>/dev/null || true
    docker compose -f docker-compose.dev.yml down -v 2>/dev/null || true
    docker compose -f docker-compose.test.yml down -v 2>/dev/null || true

    log_info "Removendo imagens..."
    docker images | grep menudigital | awk '{print $3}' | xargs -r docker rmi -f 2>/dev/null || true

    log_info "Removendo volumes órfãos..."
    docker volume prune -f 2>/dev/null || true

    log_success "Limpeza concluída!"
}

# =============================================================================
# Main
# =============================================================================

case "${1:-}" in
    build)
        shift
        cmd_build "$@"
        ;;
    test)
        cmd_test
        ;;
    deploy)
        shift
        cmd_deploy "$@"
        ;;
    start)
        cmd_start
        ;;
    stop)
        cmd_stop
        ;;
    logs)
        cmd_logs
        ;;
    status)
        cmd_status
        ;;
    clean)
        cmd_clean
        ;;
    -h|--help|help)
        show_help
        ;;
    "")
        show_help
        ;;
    *)
        log_error "Comando desconhecido: $1"
        echo ""
        show_help
        exit 1
        ;;
esac
