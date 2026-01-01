# Build stage
FROM rust:1.92-alpine AS builder

WORKDIR /app

# Install build dependencies
RUN apk add --no-cache musl-dev openssl-dev openssl-libs-static pkgconfig npm nodejs curl

# Install wasm target and dioxus-cli
RUN rustup target add wasm32-unknown-unknown && \
    cargo install dioxus-cli --locked

# Copy workspace manifests
COPY Cargo.toml Cargo.lock ./
COPY shared ./shared
COPY frontend ./frontend

# Create dummy backend to satisfy workspace
RUN mkdir -p backend/src && \
    printf '[package]\nname = "menudigital-backend"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\n' > backend/Cargo.toml && \
    echo "fn main() {}" > backend/src/main.rs

# Build the frontend
WORKDIR /app/frontend
RUN dx build --release --platform fullstack

# Runtime stage
FROM alpine:3.21

WORKDIR /app

# Install runtime dependencies
RUN apk add --no-cache ca-certificates libgcc

# Copy built files from builder
COPY --from=builder /app/target/dx/menudigital-frontend/release/web /app/dist

# Expose port
EXPOSE 3000

# Set environment
ENV HOST=0.0.0.0
ENV PORT=3000

# Run the application
CMD ["/app/dist/server"]
