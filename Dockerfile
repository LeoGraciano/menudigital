# =============================================================================
# Menu Digital - Multi-stage Dockerfile (Alpine)
# Dioxus Fullstack - Servidor Web + API unificados
# =============================================================================
# Targets disponíveis:
#   - production: Imagem mínima para produção (default)
#   - development: Imagem com hot reload (dx serve)
#   - migrations: Apenas executa migrations (sqlx-cli)
#   - test: Executa testes
# =============================================================================

# -----------------------------------------------------------------------------
# Base: Imagem com dependências de build
# -----------------------------------------------------------------------------
FROM rust:1.92-alpine AS base

WORKDIR /app

# Dependências de build
RUN apk add --no-cache \
    musl-dev \
    openssl-dev \
    openssl-libs-static \
    pkgconfig \
    postgresql-dev \
    postgresql-client \
    curl \
    libpq \
    bash \
    nodejs \
    npm

# Target WASM
RUN rustup target add wasm32-unknown-unknown

# -----------------------------------------------------------------------------
# Tools: Instalar ferramentas CLI
# -----------------------------------------------------------------------------
FROM base AS tools

# Argumento para número de jobs de compilação (default: 4)
ARG CARGO_BUILD_JOBS=4

# Instalar dioxus-cli e sqlx-cli (compilação necessária para musl)
RUN cargo install dioxus-cli@0.7.2 --locked --jobs ${CARGO_BUILD_JOBS} && \
    cargo install sqlx-cli --no-default-features --features rustls,postgres --jobs ${CARGO_BUILD_JOBS}

# -----------------------------------------------------------------------------
# Development: Hot reload com dx serve
# -----------------------------------------------------------------------------
FROM tools AS development

EXPOSE 8080

ENV HOST=0.0.0.0
ENV PORT=8080

CMD ["dx", "serve", "--addr", "0.0.0.0", "--port", "8080"]

# -----------------------------------------------------------------------------
# Migrations: Executa migrations com sqlx
# -----------------------------------------------------------------------------
FROM tools AS migrations

COPY migrations ./migrations

CMD ["sqlx", "migrate", "run"]

# -----------------------------------------------------------------------------
# Test: Executa testes
# -----------------------------------------------------------------------------
FROM tools AS test

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
COPY assets ./assets
COPY public ./public
COPY Dioxus.toml ./

ENV SQLX_OFFLINE=true

RUN cargo test --no-run 2>&1 || true

RUN mkdir -p /app/logs

COPY <<'EOF' /app/run-tests.sh
#!/bin/bash
set -o pipefail

echo "Waiting for database..."
until pg_isready -h postgres -U menudigital_test -d menudigital_test; do
  sleep 1
done

echo "Running sqlx migrations..."
sqlx migrate run --source migrations

echo "Loading test fixtures..."
for fixture in /app/fixtures/*.sql; do
  if [ -f "$fixture" ]; then
    echo "  Loading $fixture..."
    PGPASSWORD=menudigital_test psql -h postgres -U menudigital_test -d menudigital_test -f "$fixture"
  fi
done

echo "Running tests..."
cargo test 2>&1 | tee /app/logs/test-output.log
TEST_EXIT_CODE=${PIPESTATUS[0]}

if [ $TEST_EXIT_CODE -ne 0 ]; then
  echo ""
  echo "=== TEST ERRORS ==="
  grep -E "error\[E|FAILED|panicked" /app/logs/test-output.log || true
fi

exit $TEST_EXIT_CODE
EOF

RUN chmod +x /app/run-tests.sh

CMD ["/app/run-tests.sh"]

# -----------------------------------------------------------------------------
# Builder: Compila o projeto para produção
# -----------------------------------------------------------------------------
FROM tools AS builder

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
COPY assets ./assets
COPY public ./public
COPY Dioxus.toml ./

RUN dx build --release --platform fullstack

# -----------------------------------------------------------------------------
# Production: Imagem mínima para produção (DEFAULT)
# -----------------------------------------------------------------------------
FROM alpine:3.21 AS production

WORKDIR /app

# Install runtime dependencies
RUN apk add --no-cache ca-certificates libgcc libpq curl

# Create non-root user for security
RUN addgroup -g 1000 menudigital && \
    adduser -u 1000 -G menudigital -s /bin/sh -D menudigital

# Copy built artifacts
COPY --from=builder /app/target/dx/menudigital/release/web /app/dist
COPY --from=builder /app/migrations /app/migrations

# Set ownership to non-root user
RUN chown -R menudigital:menudigital /app

# Switch to non-root user
USER menudigital

EXPOSE 3000

ENV HOST=0.0.0.0
ENV PORT=3000

# Health check for container orchestrators
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:3000/api/health || exit 1

# Labels for container metadata
LABEL org.opencontainers.image.title="Menu Digital" \
    org.opencontainers.image.description="Restaurant/Bar Digital Menu System" \
    org.opencontainers.image.vendor="Menu Digital" \
    org.opencontainers.image.source="https://github.com/menudigital/menudigital"

CMD ["/app/dist/server"]
