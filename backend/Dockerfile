# Build stage
FROM rust:1.88-alpine AS builder

WORKDIR /app

# Install build dependencies
RUN apk add --no-cache musl-dev openssl-dev openssl-libs-static pkgconfig

# Copy workspace manifests
COPY Cargo.toml Cargo.lock ./
COPY shared ./shared
COPY backend ./backend

# Create dummy frontend to satisfy workspace
RUN mkdir -p frontend/src && \
    printf '[package]\nname = "menudigital-frontend"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\n' > frontend/Cargo.toml && \
    echo "fn main() {}" > frontend/src/main.rs

# Build the backend
RUN cargo build --release --package menudigital-backend

# Runtime stage
FROM alpine:3.21

WORKDIR /app

# Install runtime dependencies
RUN apk add --no-cache ca-certificates libgcc

# Copy binary from builder
COPY --from=builder /app/target/release/menudigital-backend /app/menudigital-backend

# Copy migrations
COPY --from=builder /app/backend/migrations /app/migrations

# Create storage directory
RUN mkdir -p /app/storage

# Expose port
EXPOSE 3001

# Run the application
CMD ["/app/menudigital-backend"]
