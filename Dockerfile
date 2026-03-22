# ============================================================
# Menu Digital — Production Dockerfile
# Dioxus 0.7 Fullstack (server + WASM bundle)
#
# Build: docker build -t menudigital-app .
# ============================================================

# ============ Stage 1: Dependencies cache (cargo-chef) ============
FROM rust:nightly-slim AS chef

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    curl \
    && rm -rf /var/lib/apt/lists/*

RUN rustup target add wasm32-unknown-unknown
RUN cargo install cargo-chef --locked
RUN cargo install dioxus-cli --locked

WORKDIR /app

# ============ Stage 2: Compute recipe ============
FROM chef AS planner

COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY packages/ packages/

RUN cargo chef prepare --recipe-path recipe.json

# ============ Stage 3: Build dependencies (cached layer) ============
FROM chef AS builder

COPY --from=planner /app/recipe.json recipe.json

# Cache dependencies — only rebuilds when Cargo.toml/lock changes
RUN cargo chef cook --release --recipe-path recipe.json

# Copy full source and migrations
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY packages/ packages/
COPY migrations/ migrations/

# Build fullstack app — outputs to packages/web/dist/
# dist/server  = server binary
# dist/public/ = WASM bundle + static assets
WORKDIR /app/packages/web
RUN dx build --release

# ============ Stage 4: Runtime ============
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# dx build --release outputs to packages/web/dist/
COPY --from=builder /app/packages/web/dist/server ./server
COPY --from=builder /app/packages/web/dist/public ./public

# Migrations run automatically via init_pool() at startup
COPY --from=builder /app/migrations ./migrations

EXPOSE 8080

ENV RUST_LOG=info
# Dioxus 0.7 reads IP and PORT (not DIOXUS_ADDRESS/DIOXUS_PORT)
ENV IP=0.0.0.0
ENV PORT=8080

CMD ["./server"]
