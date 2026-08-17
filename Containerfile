# ================================================================================= WEB Section
FROM node:22-alpine AS web
WORKDIR /app
COPY web/package.json web/package-lock.json ./
RUN npm ci
COPY web/ .
RUN npm run build

# ================================================================================= RUST Section
FROM clux/muslrust:stable AS chef
ARG TARGETARCH
RUN case "$TARGETARCH" in \
  amd64)  echo "x86_64-unknown-linux-musl" > /tmp/target ;; \
  arm64)  echo "aarch64-unknown-linux-musl" > /tmp/target ;; \
  *) echo "unsupported arch: $TARGETARCH" && exit 1 ;; \
esac
RUN rustup target add "$(cat /tmp/target)"
USER root
RUN cargo install cargo-chef
WORKDIR /app

# ================================================================================= CHEF PREPARE
FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ================================================================================= BUILD APP
FROM chef AS builder
ARG TARGETARCH

ENV SQLX_OFFLINE=true

COPY --from=planner /app/recipe.json recipe.json

RUN --mount=type=cache,id=cargo-registry-${TARGETARCH},target=/usr/local/cargo/registry \
    --mount=type=cache,id=cargo-git-${TARGETARCH},target=/usr/local/cargo/git \
    cargo chef cook --release --target "$(cat /tmp/target)" --recipe-path recipe.json

COPY . .

# Embed the built SPA into the binary (web/dist must exist before cargo build;
# build.rs falls back to a stub when it is missing).
COPY --from=web /app/dist /app/web/dist

RUN --mount=type=cache,id=cargo-registry-${TARGETARCH},target=/usr/local/cargo/registry \
    --mount=type=cache,id=cargo-git-${TARGETARCH},target=/usr/local/cargo/git \
    cargo build --release --target "$(cat /tmp/target)" && \
    cp "/app/target/$(cat /tmp/target)/release/rustatsu-sync" "/app/rustatsu-sync"

# ================================================================================= RUNTIME
FROM gcr.io/distroless/static-debian13:nonroot AS runtime

LABEL org.opencontainers.image.title=rustatsu-sync \
  org.opencontainers.image.description="Kotatsu sync server alternative written in Rust. Used for personal project." \
  org.opencontainers.image.url=https://github.com/kido1611/rustatsu-sync-server \
  org.opencontainers.image.source=https://github.com/kido1611/rustatsu-sync-server \
  org.opencontainers.image.licenses=GPL-3.0 \
  org.opencontainers.image.vendor="Muhammad Abdusy Syukur"

WORKDIR /app

COPY --from=builder /app/rustatsu-sync /app/
COPY configuration/config.yaml /app/configuration/config.yaml
COPY migrations ./migrations

USER nonroot

# The app listens on 8000 (see configuration/config.yaml), not 8080.
EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=60s CMD ["./rustatsu-sync", "healthcheck"]

ENTRYPOINT ["./rustatsu-sync"]
