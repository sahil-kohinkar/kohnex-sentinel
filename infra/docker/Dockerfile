FROM rust:1.77-slim-bookworm AS builder

RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY . .

RUN cargo build --release -p kohnex-api-gateway

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates wget && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/kohnex-api-gateway /usr/local/bin/kohnex-api-gateway
COPY --from=builder /app/infra/postgres/migrations /app/infra/postgres/migrations

ENV MIGRATIONS_PATH=/app/infra/postgres/migrations

EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=5s --start-period=30s --retries=3 \
  CMD wget -qO- http://localhost:8080/health || exit 1

CMD ["kohnex-api-gateway"]
