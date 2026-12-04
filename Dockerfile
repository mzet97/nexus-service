# syntax=docker/dockerfile:1
# Production image (SPEC-030): Rust backend + built frontend assets,
# non-root runtime, Cloud Run contract (0.0.0.0:$PORT, SIGTERM graceful).

FROM node:24-slim AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY resources ./resources
COPY vite.config.ts tsconfig.json ./
COPY public ./public
# Vite embeds VITE_REVERB_* from .env.example defaults at build time.
COPY .env.example ./.env.example
RUN cp .env.example .env && npm run build

FROM rust:1.99-slim AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY database ./database
COPY build.rs ./
COPY resources/views ./resources/views
RUN cargo build --release --locked

FROM debian:trixie-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 1001 app
WORKDIR /app
COPY --from=builder /app/target/release/laravel-rust-saas-kit /usr/local/bin/app
COPY --from=frontend /app/public/build ./public/build
COPY resources/views ./resources/views
COPY docker/entrypoint.sh /usr/local/bin/entrypoint
RUN chmod +x /usr/local/bin/entrypoint \
    && mkdir -p storage bootstrap/cache \
    && chown -R app:app /app
USER app
EXPOSE 8080
# Cloud Run ignores HEALTHCHECK; kept for local docker runs.
HEALTHCHECK --interval=30s --timeout=3s --retries=3 CMD curl -fsS "http://127.0.0.1:${PORT:-8080}/up" || exit 1
ENTRYPOINT ["entrypoint"]
CMD ["app"]
