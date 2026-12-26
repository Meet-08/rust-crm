# syntax=docker/dockerfile:1

# ==========================================
# Stage 1: Prepare cargo-chef dependency recipe
# ==========================================
FROM lukemathwalker/cargo-chef:latest-rust-1-bookworm AS chef
WORKDIR /app

FROM chef AS planner
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
RUN cargo chef prepare --recipe-path recipe.json

# ==========================================
# Stage 2: Build the release binary
# ==========================================
FROM chef AS builder

# Cache and compile dependencies independently of source changes
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

# Copy source and migrations (sqlx::migrate! embeds migrations at compile time)
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
RUN cargo build --release --locked --bin crm-backend

# ==========================================
# Stage 3: Minimal runtime image
# ==========================================
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --shell /usr/sbin/nologin appuser

COPY --from=builder /app/target/release/crm-backend /usr/local/bin/crm-backend

USER appuser

ENV PORT=3000 \
    RUST_LOG=info

EXPOSE 3000

HEALTHCHECK --interval=15s --timeout=5s --start-period=10s --retries=5 \
    CMD sh -c 'curl -fsS "http://127.0.0.1:${PORT}/api/health" > /dev/null || exit 1'

ENTRYPOINT ["/usr/local/bin/crm-backend"]
