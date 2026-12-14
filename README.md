![Kohnex Sentinel](docs/banner.png)

# Kohnex Sentinel VX

**A five-layer cyber-intelligence engine that reasons about attackers instead of matching rules.**

![License](https://img.shields.io/badge/license-Apache--2.0-blue)
![Rust](https://img.shields.io/badge/rust-1.75%2B-orange)
![Next.js](https://img.shields.io/badge/Next.js-16-black)
![PostgreSQL](https://img.shields.io/badge/PostgreSQL-16-336791)

Kohnex Sentinel is a threat-intelligence platform built in Rust. Instead of firing alerts on
signatures, it builds a persistent identity for every actor it sees, maps the relationships
between them, remembers what they did, estimates what they will do next, and then decides —
with an auditable quorum vote — whether to allow, monitor, rate-limit, challenge, isolate, or
block.

```
Identity → Relationships → Memory → Probability → Decision
```

Not `rules → alerts`. The pipeline is `intelligence → understanding → prediction → action`.

---

## Table of contents

- [How it works](#how-it-works)
- [Architecture](#architecture)
- [Quick start](#quick-start)
- [Local development](#local-development)
- [Configuration](#configuration)
- [API](#api)
- [Dashboard](#dashboard)
- [Crates](#crates)
- [Database](#database)
- [Monitoring](#monitoring)
- [Testing](#testing)
- [Contributing](#contributing)
- [Security](#security)
- [License](#license)

---

## How it works

Each request that reaches the gateway is evaluated by five independent layers. Every layer
emits a score and a vote; the Oracle reconciles them.

| Layer | Question it answers | Output |
|---|---|---|
| **1. Identity** | Who is this? Human, bot, known attacker, known campaign? | `identity_score`, `bot_probability`, `dna_id` |
| **2. Collective** | What is this actor connected to? | `graph_score`, `campaign_id`, `attack_path` |
| **3. Temporal** | What has this actor done, and what comes next? | `future_attack_probability`, `predicted_stage` |
| **4. Probabilistic** | How risky is this, and how sure are we? | `risk_score`, `confidence` |
| **5. Oracle** | What do we do about it? | `decision`, `confidence`, `reason` |

**Threat DNA** is the core idea. Every actor gets a behavioural fingerprint built from request
timing, sequence, headers, TLS characteristics, and API call patterns. Because the fingerprint
is behavioural rather than network-based, an attacker who rotates IP, device, or proxy still
matches their own history.

**Trophallaxis** propagates what one layer learns to the others over NATS, so a credential-stuffing
pattern discovered by the identity layer immediately informs the graph and temporal layers.

**Honeybee quorum** is the decision mechanism. Layers vote independently; consensus wins. Every
decision carries its evidence, so a block is always explainable after the fact.

---

## Architecture

```
┌──────────────────────────────────────────────┐
│                 API Gateway                   │
│  Axum REST API (8080) · SSE Events · OpenAPI │
├──────────────────────────────────────────────┤
│              Oracle (Decision Layer)          │
│  Quorum-based voting · 7+ layer votes         │
├──────────────────────────────────────────────┤
│   Layer 4: Probability · Layer 5: Temporal    │
│   Bayesian risk · Time-series forecasting     │
├──────────────────────────────────────────────┤
│  Layer 2: Graph · Layer 3: Collective (DNA)   │
│  Entity graph · Threat fingerprinting          │
├──────────────────────────────────────────────┤
│           Layer 1: Identity (Core)            │
│  Entity analysis · Session tracking · Audit    │
├──────────────────────────────────────────────┤
│  VX-EP1: Habituation · Threat Vector · Memory  │
│  Noise suppression · Attack path prediction    │
├──────────────────────────────────────────────┤
│                Storage Layer                   │
│  PostgreSQL · Redis · NATS (async messaging)   │
└──────────────────────────────────────────────┘
```

See [ARCHITECTURE.md](ARCHITECTURE.md) for the full breakdown.

---

## Quick start

**Requirements:** Docker with Compose v2.

```bash
git clone https://github.com/sahil-kohinkar/kohnex-sentinel.git
cd kohnex-sentinel

cp .env.example .env
```

Open `.env` and set `JWT_SECRET` and `API_KEY` to two long random strings. The gateway
validates configuration at startup and refuses to boot with either one empty:

```bash
# macOS / Linux — writes both values in place
sed -i "s|^JWT_SECRET=.*|JWT_SECRET=$(openssl rand -hex 32)|" .env
sed -i "s|^API_KEY=.*|API_KEY=$(openssl rand -hex 32)|" .env
```

Then:

```bash
docker compose up --build
```

| Service | URL |
|---|---|
| API gateway | http://localhost:8080 |
| OpenAPI / Swagger UI | http://localhost:8080/swagger-ui |
| Dashboard | http://localhost:3000 |
| Prometheus | http://localhost:9090 |
| Grafana | http://localhost:3001 |
| Loki | http://localhost:3100 |

**First run:** there is no seeded account. Open http://localhost:3000, choose
*Don't have an account?*, and register — the first user is created with the `viewer` role.

Migrations in `infra/postgres/migrations/` are applied automatically on first boot by the
Postgres container, and again by the gateway at startup (a second application is a logged
warning, not a failure). To load demo data:

```bash
docker compose exec -T postgres psql -U kohnex -d kohnex < infra/postgres/seed.sql
```

---

## Local development

**Requirements:** Rust 1.75+, Node 20+, and Postgres 16 / Redis 7 / NATS 2 running locally
(or via `docker compose up postgres redis nats`).

```bash
# Backend
cargo build --workspace
cargo run -p kohnex-api-gateway

# Frontend (separate terminal)
cd apps/dashboard
npm install
npm run dev
```

The gateway reads `.env` from the workspace root via `dotenvy`. Configuration is validated at
startup — the process refuses to boot with an invalid or missing required value.

---

## Configuration

All configuration is environment-based. See [`.env.example`](.env.example).

| Variable | Default | Required | Description |
|---|---|---|---|
| `SERVER_HOST` | `0.0.0.0` | no | Bind address |
| `SERVER_PORT` | `8080` | no | Bind port |
| `DATABASE_URL` | — | **yes** | PostgreSQL connection string |
| `REDIS_URL` | — | **yes** | Redis connection string |
| `NATS_URL` | — | **yes** | NATS connection string |
| `JWT_SECRET` | — | **yes** | Signing key for issued tokens |
| `API_KEY` | — | **yes** | Static key for service-to-service calls |
| `CORS_ALLOWED_ORIGIN` | `http://localhost:3000` | no | Browser origin allowed when `ENVIRONMENT=production` |
| `LOG_LEVEL` | `info` | no | `trace` / `debug` / `info` / `warn` / `error` |
| `ENVIRONMENT` | `development` | no | `development` or `production` |
| `MAX_REQUEST_SIZE` | `1048576` | no | Request body limit, bytes |
| `RATE_LIMIT_PER_MINUTE` | `1000` | no | Per-client request budget |
| `MIGRATIONS_PATH` | `infra/postgres/migrations` | no | Migration directory |

> **Production note.** `JWT_SECRET` and `API_KEY` have no safe defaults. Generate them with
> `openssl rand -hex 32`. The gateway will not start in `production` without them.

---

## API

The gateway exposes a REST API with OpenAPI documentation generated from the handlers
themselves (`utoipa`). Interactive docs are served at `/swagger-ui`; the raw spec is at
`/openapi.json`.

| Area | Routes |
|---|---|
| Identity | `/identity/*` — entity analysis, fingerprinting |
| Graph | `/graph/*` — relationship traversal, centrality |
| Temporal | `/temporal/*` — forecasting, attack-chain prediction |
| Probability | `/probability/*` — Bayesian risk, scenario impact |
| Oracle | `/oracle/*`, `/decision/generate` — quorum decisions |
| Threat intel | `/threat-intel/*` — IOC upsert, lookup, delete |
| MITRE ATT&CK | `/mitre/*` — technique mapping |
| CVE | `/cve/*` — vulnerability correlation |
| Campaigns | `/campaigns/*` — clustering and history |
| Evidence | `/evidence/*` — preserved artefacts |
| Alerts | `/alerts/*` — listing and SSE stream |
| Search | `/search` — cross-entity query |
| Export | `/export/*` — data export |
| Auth | `/auth/*` — login, token issue |
| Webhooks | `/webhooks/*` — outbound notification registration |
| LLM gateway | `/llm/*` — prompt inspection and model routing |
| Waitlist | `/waitlist/*` — signup capture |
| Ops | `/health`, `/metrics` |

Authentication is bearer-token based (`JWT_SECRET`) with a static `API_KEY` accepted for
service-to-service calls.

---

## Dashboard

A Next.js 16 / React 19 app in `apps/dashboard/` with 27 routes:

| Area | Routes |
|---|---|
| Overview | `/` |
| Live | `/live` (SSE) |
| Detection | `/alerts`, `/entities`, `/entities/[id]`, `/search` |
| Analysis | `/graph`, `/temporal`, `/probability`, `/oracle` |
| Intelligence | `/identity`, `/campaigns`, `/evidence`, `/threat-intel` |
| VX-EP1 | `/habituation`, `/vector`, `/association` |
| Enrichment | `/mitre`, `/cve`, `/threats` |
| Operations | `/audit`, `/export`, `/webhooks`, `/settings/data-retention` |
| LLM | `/llm`, `/llm/rules` |
| Auth | `/login` |

The graph view renders the entity relationship network with `vis-network`; time-series panels
use `recharts`. Live data arrives over Server-Sent Events from the gateway.

---

## Crates

| Crate | Role |
|---|---|
| `kohnex-api-gateway` | Axum HTTP server, routing, middleware, OpenAPI |
| `kohnex-identity` | Entity analysis, risk scoring, user-agent fingerprinting |
| `kohnex-graph` | Entity relationship graph, PageRank centrality |
| `kohnex-temporal` | Time-series forecasting, attack-chain prediction |
| `kohnex-probability` | Bayesian risk assessment, scenario impact |
| `kohnex-oracle` | Quorum decision engine, multi-layer voting |
| `kohnex-storage` | PostgreSQL pool, Redis cache, repository pattern |
| `kohnex-messaging` | NATS pub/sub, event streaming |
| `kohnex-models` | Shared domain types |
| `kohnex-common` | Configuration, error types |
| `kohnex-telemetry` | Prometheus metrics, tracing setup |
| `kohnex-prompt-inspector` | Prompt-injection, PII, and harmful-content detection |
| `kohnex-habituation` | VX-EP1: noise suppression via pattern habituation |
| `kohnex-threat-vector` | VX-EP1: attack-path prediction from the graph |
| `kohnex-associative-memory` | VX-EP1: attack-pattern recognition |

---

## Database

18 migrations in `infra/postgres/migrations/` covering entities, threat DNA, sessions,
risk history, campaigns, evidence, campaign events, audit logs, decision cache, habituation
patterns, threat-vector nodes and edges, associative-memory patterns, threat-intel IOCs,
users, webhooks, MITRE ATT&CK, CVE data, retention configuration, LLM gateway state, and
waitlist entries.

Redis holds hot sessions, the risk cache, and the threat cache. NATS carries threat broadcasts,
campaign updates, and risk events between layers.

---

## Monitoring

Prometheus scrapes the gateway's `/metrics` endpoint. Loki aggregates logs via Promtail.
Grafana is provisioned with both datasources on first boot. All configuration lives in
`infra/monitoring/` and is mounted by `docker-compose.yml` — no binaries are vendored into
this repository.

---

## Testing

```bash
cargo test --workspace --lib          # unit tests
cargo test --workspace --test integration
cargo clippy --workspace --all-targets
cargo fmt --check
```

Load tests live in `tests/load/` and target a running gateway with [k6](https://k6.io):

```bash
k6 run tests/load/decision_flow.js
```

CI runs lint, unit and integration tests against real Postgres/Redis/NATS service containers,
a frontend build, and `cargo audit`.

---

## Known limitations

**No seeded account.** The `users` table starts empty. Register through the dashboard or
`POST /auth/register`; the first user gets the `viewer` role.

**Migrations apply twice.** The Postgres container runs `infra/postgres/migrations/` as init
scripts, and the gateway runs `sqlx::migrate` at startup. Both are idempotent, and a second
application logs a warning rather than failing, but it is redundant.

**Integration tests need live services.** `apps/api-gateway/tests/integration.rs` returns
early unless `KOHNEX_INTEGRATION_TEST=1` is set. CI sets it and runs the suite against the
Postgres service container. To run it locally:

```bash
KOHNEX_INTEGRATION_TEST=1 \
KOHNEX_TEST_DATABASE_URL=postgres://kohnex:kohnex@localhost:5432/kohnex \
cargo test --workspace --test integration
```

**Dependency advisories.** `cargo audit` reports 10 vulnerabilities and 2 warnings against the
current lockfile. None are in code paths that process untrusted input:

- **7 × `zip`** — a *build* dependency of `utoipa-swagger-ui`, used to unpack the Swagger UI
  bundle at compile time from a pinned, checksummed archive. Not linked into the binary.
  Clearing these requires `utoipa` 4 → 6 and `utoipa-swagger-ui` 7 → 10, a breaking migration
  across 105 `ToSchema` derives and 60 `#[utoipa::path]` attributes.
- **1 × `curve25519-dalek`** — reached through `async-nats → nkeys → ed25519-dalek`. Pinned
  upstream; `async-nats` 0.53 is the current release and still resolves `nkeys` 0.4.5.
- **1 × `libsqlite3-sys`, 1 × `rsa`** — present in `Cargo.lock` but **not in the build graph**.
  `cargo audit` audits the lockfile, not the resolved dependency tree, so these are phantom
  entries from optional features that are never enabled.

`cargo audit` runs in CI as an advisory step so the count stays visible.

## Contributing

Issues and pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first — it covers
the development setup, commit conventions, and the review bar.

This project follows the [Contributor Covenant](CODE_OF_CONDUCT.md).

---

## Security

Do not open a public issue for a vulnerability. See [SECURITY.md](SECURITY.md) for the private
disclosure process and response targets.

---

## Related

**Kaal** is the hosted product built on Kohnex Sentinel — https://kaal.kohnex.io. The engine
in this repository is the open-source core; Kaal adds managed deployment, multi-tenant
isolation, and support.

## License

Copyright 2026 Sahil Kohinkar.

Licensed under the [Apache License, Version 2.0](LICENSE). You may use, modify, and distribute
this software, including commercially, provided you preserve the license and attribution
notices. The license includes an express patent grant.

The **Kohnex** name and logo are trademarks of the project owner and are **not** covered by the
Apache-2.0 grant. See [TRADEMARK.md](TRADEMARK.md).
