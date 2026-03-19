#!/bin/bash
set -e

echo "=============================================="
echo "   Menu Digital - Test Runner (Container)"
echo "=============================================="
echo ""

# Aguardar banco estar pronto
echo "Aguardando banco de dados estar pronto..."
until pg_isready -h postgres -U menudigital_test -d menudigital_test > /dev/null 2>&1; do
  echo "  Aguardando PostgreSQL..."
  sleep 1
done
echo "[OK] Banco de dados está pronto"
echo ""

# Executar migrations (já executado pelo serviço migrations, mas garantir)
echo "Verificando migrations..."
sqlx migrate run --source migrations || echo "[AVISO] Migrations podem já estar aplicadas"
echo ""

# Carregar fixtures se existirem
if [ -d "/app/fixtures" ] && [ "$(ls -A /app/fixtures/*.sql 2>/dev/null)" ]; then
  echo "Carregando fixtures de teste..."
  for fixture in /app/fixtures/*.sql; do
    if [ -f "$fixture" ]; then
      echo "  Loading $(basename $fixture)..."
      PGPASSWORD=menudigital_test psql -h postgres -U menudigital_test -d menudigital_test -f "$fixture" || echo "  [AVISO] Erro ao carregar $fixture"
    fi
  done
  echo "[OK] Fixtures carregadas"
else
  echo "[INFO] Nenhum fixture encontrado"
fi
echo ""

# Executar testes
echo "Executando testes..."
echo ""

# Executar testes unitários (sempre)
echo "--- Testes Unitários ---"
cargo test --lib --features server 2>&1 | tee /app/logs/unit-tests.log
UNIT_EXIT_CODE=${PIPESTATUS[0]}

# Executar testes de componentes
echo ""
echo "--- Testes de Componentes ---"
cargo test --test components_tests 2>&1 | tee /app/logs/components-tests.log
COMPONENTS_EXIT_CODE=${PIPESTATUS[0]}

# Executar testes de integração
echo ""
echo "--- Testes de Integração ---"
# Executar todos os testes de integração (incluindo os com #[ignore])
cargo test --test integration_tests --features server -- --ignored 2>&1 | tee /app/logs/integration-tests.log
INTEGRATION_EXIT_CODE=${PIPESTATUS[0]}

# Resumo
echo ""
echo "=============================================="
echo "   Resumo dos Testes"
echo "=============================================="
echo ""

if [ $UNIT_EXIT_CODE -eq 0 ]; then
  echo "[OK] Testes unitários: PASSARAM"
else
  echo "[ERRO] Testes unitários: FALHARAM"
fi

if [ $COMPONENTS_EXIT_CODE -eq 0 ]; then
  echo "[OK] Testes de componentes: PASSARAM"
else
  echo "[ERRO] Testes de componentes: FALHARAM"
fi

if [ $INTEGRATION_EXIT_CODE -eq 0 ]; then
  echo "[OK] Testes de integração: PASSARAM"
else
  echo "[ERRO] Testes de integração: FALHARAM"
fi

# Sair com código de erro se algum teste falhou
if [ $UNIT_EXIT_CODE -ne 0 ] || [ $COMPONENTS_EXIT_CODE -ne 0 ] || [ $INTEGRATION_EXIT_CODE -ne 0 ]; then
  echo ""
  echo "=== ERROS ENCONTRADOS ==="
  grep -E "error\[E|FAILED|panicked" /app/logs/*.log 2>/dev/null || true
  exit 1
fi

echo ""
echo "[OK] Todos os testes passaram!"
exit 0
