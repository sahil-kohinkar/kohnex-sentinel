FROM rust:1.79-slim-bookworm AS builder

WORKDIR /app
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY crates/ crates/
COPY apps/ apps/

RUN cargo build --release -p kohnex-api-gateway && \
    cp target/release/kohnex-api-gateway /app/api-gateway

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/api-gateway /usr/local/bin/kohnex-api-gateway

EXPOSE 8080

ENV DATABASE_URL=postgres://kohnex:kohnex@localhost:5432/kohnex
ENV REDIS_URL=redis://localhost:6379
ENV NATS_URL=nats://localhost:4222
ENV API_KEY=kohnex-dev-key
ENV JWT_SECRET=change-me-in-production
ENV SERVER_HOST=0.0.0.0
ENV SERVER_PORT=8080
ENV RATE_LIMIT_PER_MINUTE=120
ENV ENVIRONMENT=production
ENV LLM_PROVIDER=openai
ENV LLM_MODEL=gpt-4

CMD ["kohnex-api-gateway"]
