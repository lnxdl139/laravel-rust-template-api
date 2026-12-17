# Stage 1: Build
FROM rust:1.99-bookworm AS builder

WORKDIR /app

# Copy manifests
COPY Cargo.toml Cargo.lock ./

# Copy application source and required resources
COPY src ./src
COPY database ./database
COPY resources ./resources
COPY public ./public

# Build release binary
RUN cargo build --release

# Stage 2: Runtime
FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binary và các thư mục runtime bắt buộc
COPY --from=builder /app/target/release/laravel-rust-template-api ./server
COPY --from=builder /app/resources ./resources
COPY --from=builder /app/public ./public

ENV APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000

EXPOSE 8000

CMD ["./server"]
