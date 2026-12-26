# ==========================================
# Stage 1: Prepare cargo-chef dependency recipe
# ==========================================
FROM lukemathwalker/cargo-chef:latest-rust-1-bookworm AS chef
WORKDIR /app

FROM chef AS planner
COPY Cargo.toml Cargo.lock Dioxus.toml ./
COPY src ./src
COPY assets ./assets
RUN cargo chef prepare --recipe-path recipe.json

# ==========================================
# Stage 2: Build the Dioxus 0.7 WASM bundle
# ==========================================
FROM chef AS builder

ARG DIOXUS_VERSION=0.7.10

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

RUN rustup target add wasm32-unknown-unknown

# Install cargo-binstall and Dioxus CLI matching Cargo.lock
RUN curl -fsSL https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | sh \
    && cargo binstall --no-confirm --locked "dioxus-cli@${DIOXUS_VERSION}"

# Cache and compile dependencies independently of source changes
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --target wasm32-unknown-unknown --recipe-path recipe.json

# Copy application source and assets, then bundle for production web
COPY Cargo.toml Cargo.lock Dioxus.toml ./
COPY src ./src
COPY assets ./assets
RUN dx bundle --platform web --release --debug-symbols false --locked

# ==========================================
# Stage 3: Serve SPA & proxy /api to BACKEND_URL
# ==========================================
FROM nginx:1.27-alpine AS runtime

# Default backend URL (override at container startup with -e BACKEND_URL=...)
ENV BACKEND_URL=http://backend:3000 \
    NGINX_ENVSUBST_FILTER=^BACKEND_URL$

COPY --from=builder /app/target/dx/crm-frontend/release/web/public /usr/share/nginx/html
COPY nginx/default.conf.template /etc/nginx/templates/default.conf.template
COPY nginx/15-normalize-backend-url.envsh /docker-entrypoint.d/15-normalize-backend-url.envsh
RUN chmod +x /docker-entrypoint.d/15-normalize-backend-url.envsh

EXPOSE 80

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD wget -qO- http://127.0.0.1/healthz > /dev/null || exit 1

CMD ["nginx", "-g", "daemon off;"]
