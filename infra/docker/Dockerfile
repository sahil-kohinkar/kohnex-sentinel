# syntax=docker/dockerfile:1

# ---------------------------------------------------------------------------
# Builder
# ---------------------------------------------------------------------------
FROM rust:1.100-slim-bookworm AS builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config libssl-dev curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy manifests first so dependency compilation is cached independently of
# source changes. Stub sources let cargo resolve the workspace without the
# real code present.
COPY Cargo.toml Cargo.lock ./
COPY apps/api-gateway/Cargo.toml apps/api-gateway/
COPY crates/common/Cargo.toml crates/common/
COPY crates/models/Cargo.toml crates/models/
COPY crates/storage/Cargo.toml crates/storage/
COPY crates/messaging/Cargo.toml crates/messaging/
COPY crates/telemetry/Cargo.toml crates/telemetry/
COPY crates/identity/Cargo.toml crates/identity/
COPY crates/graph/Cargo.toml crates/graph/
COPY crates/temporal/Cargo.toml crates/temporal/
COPY crates/probability/Cargo.toml crates/probability/
COPY crates/oracle/Cargo.toml crates/oracle/
COPY crates/prompt-inspector/Cargo.toml crates/prompt-inspector/
COPY enhancements/habituation/Cargo.toml enhancements/habituation/
COPY enhancements/threat_vector/Cargo.toml enhancements/threat_vector/
COPY enhancements/associative_memory/Cargo.toml enhancements/associative_memory/

RUN set -eux; \
    for d in apps/api-gateway crates/common crates/models crates/storage \
             crates/messaging crates/telemetry crates/identity crates/graph \
             crates/temporal crates/probability crates/oracle \
             crates/prompt-inspector enhancements/habituation \
             enhancements/threat_vector enhancements/associative_memory; do \
        mkdir -p "$d/src"; \
        echo "" > "$d/src/lib.rs"; \
    done; \
    echo "fn main() {}" > apps/api-gateway/src/main.rs

RUN cargo build --release --locked -p kohnex-api-gateway || true

# Real sources
COPY . .

# Touch the entry points so cargo rebuilds them against the real code.
RUN touch apps/api-gateway/src/main.rs crates/*/src/lib.rs enhancements/*/src/lib.rs

RUN cargo build --release --locked -p kohnex-api-gateway

# ---------------------------------------------------------------------------
# Runtime
# ---------------------------------------------------------------------------
FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates wget \
    && rm -rf /var/lib/apt/lists/*

RUN useradd --system --create-home --uid 10001 kohnex

COPY --from=builder /app/target/release/kohnex-api-gateway /usr/local/bin/kohnex-api-gateway
COPY --from=builder /app/infra/postgres/migrations /app/infra/postgres/migrations

ENV MIGRATIONS_PATH=/app/infra/postgres/migrations

USER kohnex

EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=5s --start-period=30s --retries=3 \
  CMD wget -qO- http://localhost:8080/health || exit 1

CMD ["kohnex-api-gateway"]
