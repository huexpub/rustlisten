# Stage 1: Build Vue 3 Frontend
FROM node:22-alpine AS web-builder
WORKDIR /app/web
COPY web/package*.json ./
RUN npm ci
COPY web/ ./
RUN npm run build

# Stage 2: Build Rust Backend
FROM rust:1.85-bookworm AS rust-builder
WORKDIR /app
COPY Cargo.toml ./
COPY backend/ ./backend/
RUN cargo build --release --bin rustlisten-server

# Stage 3: Minimal Runtime
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=rust-builder /app/target/release/rustlisten-server /app/rustlisten-server
COPY --from=web-builder /app/web/dist /app/web/dist

ENV RUSTLISTEN_HOST=0.0.0.0
ENV RUSTLISTEN_PORT=3000
ENV RUSTLISTEN_DB=/app/data/rustlisten.db
ENV RUSTLISTEN_WEB_DIST=/app/web/dist

VOLUME ["/app/data"]
EXPOSE 3000
CMD ["/app/rustlisten-server"]
