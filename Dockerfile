# syntax=docker/dockerfile:1
# Production image (SPEC-030, SPEC-033 / upstream 6fa4bfb): Rust backend +
# built frontend assets, distroless non-root runtime, Cloud Run contract
# (0.0.0.0:$PORT, SIGTERM graceful).

FROM node:24-slim@sha256:f3690d9da7fcdea20facb2f14f08cbd0f6e442164d8b4bae44f11e850597b48f AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY resources ./resources
COPY vite.config.ts tsconfig.json ./
COPY public ./public
# Vite embeds VITE_REVERB_* from .env.example defaults at build time.
COPY .env.example ./.env.example
RUN cp .env.example .env && npm run build

FROM rust:1.99-slim@sha256:f6c4a35d21dbb3c89d7a8d056c193e94fc09037f2b58dd858b09c39a47dd02d7 AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY database ./database
COPY build.rs ./
COPY resources/views ./resources/views
COPY public ./public
RUN cargo build --release --locked

FROM gcr.io/distroless/cc-debian13:nonroot@sha256:29ee70762214fe8190cea04ef1c0a84a8365879e047ce8f911ae5a5ab2355fa2 AS runtime
# Minimal distroless runtime: no shell, no curl, no package manager.
# Cloud Run injects SERVER_HOST/SERVER_PORT via service env.
WORKDIR /app
COPY --from=builder /app/target/release/nexus-service /usr/local/bin/app
COPY --from=frontend /app/public/build ./public/build
COPY public/favicon.ico public/og.png public/manifest.webmanifest public/sw.js ./public/
COPY public/icons ./public/icons
COPY resources/views ./resources/views
COPY --chown=65532:65532 docker/empty-storage/ ./storage/
USER nonroot
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/app"]
