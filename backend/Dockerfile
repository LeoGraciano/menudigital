# Build stage
FROM rust:1.92-alpine AS builder

WORKDIR /app

# Install build dependencies
RUN apk add --no-cache musl-dev openssl-dev openssl-libs-static pkgconfig

# Copy manifests
COPY Cargo.toml Cargo.lock ./

# Create dummy main.rs to cache dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs

# Build dependencies only
RUN cargo build --release && rm -rf src

# Copy source code
COPY src ./src
COPY migrations ./migrations

# Build the application
RUN touch src/main.rs && cargo build --release

# Runtime stage
FROM alpine:3.21

WORKDIR /app

# Install runtime dependencies
RUN apk add --no-cache ca-certificates libgcc

# Copy binary from builder
COPY --from=builder /app/target/release/menudigital-backend /app/menudigital-backend

# Copy migrations
COPY --from=builder /app/migrations /app/migrations

# Create storage directory
RUN mkdir -p /app/storage

# Expose port
EXPOSE 3001

# Run the application
CMD ["/app/menudigital-backend"]
