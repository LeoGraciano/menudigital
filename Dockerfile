# ============================================================
# Menu Digital — Production Dockerfile
# Dioxus 0.7 Fullstack (server + WASM bundle)
#
# Build: docker build -t menudigital-app .
# ============================================================

# ============ Stage 1: Build ============
FROM rust:nightly-slim AS builder

# System dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    curl \
    && rm -rf /var/lib/apt/lists/*

# WASM target + dioxus-cli
RUN rustup target add wasm32-unknown-unknown
RUN cargo install dioxus-cli --locked

WORKDIR /app

# Cache dependencies: copy Cargo files first
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY packages/api/Cargo.toml   packages/api/Cargo.toml
COPY packages/ui/Cargo.toml    packages/ui/Cargo.toml
COPY packages/web/Cargo.toml   packages/web/Cargo.toml
COPY packages/mobile/Cargo.toml packages/mobile/Cargo.toml
COPY packages/desktop/Cargo.toml packages/desktop/Cargo.toml

# Copy full source
COPY packages/ packages/
COPY migrations/ migrations/

# Build the fullstack app (server binary + WASM bundle)
WORKDIR /app/packages/web
RUN dx build --release

# ============ Stage 2: Runtime ============
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy server binary and web assets from dx build output
# dx build --release outputs to target/dx/{app-name}/release/server/
COPY --from=builder /app/packages/web/target/dx/menudigital/release/server/menudigital ./menudigital
COPY --from=builder /app/packages/web/target/dx/menudigital/release/server/public ./public

# Migrations are run automatically by init_pool() at startup
COPY --from=builder /app/migrations ./migrations

EXPOSE 8080

ENV RUST_LOG=info
ENV DIOXUS_ADDRESS=0.0.0.0
ENV DIOXUS_PORT=8080

CMD ["./menudigital"]
