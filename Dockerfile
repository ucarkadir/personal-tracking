# Multi-stage Dockerfile for Render Free Web Service (Backend)
FROM rust:1.85-slim-bookworm AS builder

WORKDIR /app

# Copy cargo files and source code
COPY Cargo.toml Cargo.lock ./
COPY shared ./shared
COPY backend ./backend

# Build release binary for backend
RUN cargo build --release --package backend

# Runtime image (ultra-lightweight)
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/backend /app/backend

# Default port
ENV PORT=8080
ENV HOST=0.0.0.0
EXPOSE 8080

CMD ["/app/backend"]
