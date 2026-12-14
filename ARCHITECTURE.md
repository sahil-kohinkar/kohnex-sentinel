# Kohnex Sentinel VX — Architecture

## Layered Architecture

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

## Crates

| Crate | Role |
|---|---|
| `kohnex-api-gateway` | Axum HTTP server, routing, middleware, OpenAPI |
| `kohnex-identity` | Entity analysis, risk scoring, user-agent fingerprinting |
| `kohnex-graph` | Entity relationship graph, PageRank centrality |
| `kohnex-temporal` | Time-series forecasting, attack chain prediction |
| `kohnex-probability` | Bayesian risk assessment, scenario impact |
| `kohnex-oracle` | Quorum decision engine, 5+ layer voting |
| `kohnex-storage` | PostgreSQL pool, Redis cache, repository pattern |
| `kohnex-messaging` | NATS pub/sub, event streaming |
| `kohnex-models` | Shared domain types |
| `kohnex-common` | Config, error types |
| `kohnex-telemetry` | Prometheus metrics |
| `kohnex-prompt-inspector` | Prompt-injection, PII, and harmful-content detection |
| `kohnex-habituation` | VX-EP1: Noise suppression via pattern habituation |
| `kohnex-threat-vector` | VX-EP1: Attack path prediction from graph |
| `kohnex-associative-memory` | VX-EP1: Attack pattern recognition |

## Database

18 migrations in `infra/postgres/migrations/`:

| Migration | Contents |
|---|---|
| `001_initial` | Entities, threat DNA, sessions, risk history |
| `002_graph` | Entity relationships, edges |
| `003_temporal` | Predictions, forecasting state |
| `004_probability` | Risk scores, scenario impact |
| `005_oracle` | Decisions, decision cache |
| `006_audit_logs` | Audit trail |
| `007_habituation` | Habituation patterns |
| `008_threat_vector` | Threat vector nodes and edges |
| `009_association_memory` | Associative memory patterns |
| `010_threat_intel` | Threat intel IOCs |
| `011_users` | Users and credentials |
| `012_webhooks` | Webhook registrations |
| `013_mitre_attack` | MITRE ATT&CK techniques and mappings |
| `014_cve` | CVE records and correlation |
| `015_retention_config` | Data retention policy |
| `016_llm_gateway` | LLM gateway routing and inspection state |
| `017_waitlist` | Waitlist signups |
| `018_waitlist_soft_delete` | Soft-delete for waitlist entries |

## Dashboard

Next.js 16 app (`apps/dashboard/`) with 27 routes:
- Overview, Live (SSE)
- Alerts, Entities, Entity detail, Search
- Graph, Temporal, Probability, Oracle
- Identity, Campaigns, Evidence, Threat Intel
- Habituation, Vector, Association
- MITRE ATT&CK, CVE, Threats
- Audit, Export, Webhooks, Data retention settings
- LLM gateway, LLM rules
- Login

## Monitoring

| Tool | Port | Purpose |
|---|---|---|
| Prometheus | 9090 | Metrics collection |
| Grafana | 3001 | Dashboards (Loki + Prometheus) |
| Loki | 3100 | Log aggregation |

## Threat Intel

IOC management with auto-detection in `/decision/generate`:
- IOC upsert/lookup/delete via REST API
- IOC match detection during decision generation
- Threat intel layer vote in Oracle quorum

## MITRE ATT&CK

Technique catalogue seeded by `013_mitre_attack.sql`, with routes in `routes/mitre.rs` for
mapping observed behaviour onto techniques. Mappings feed the temporal layer's attack-chain
prediction.

## CVE Correlation

`014_cve.sql` plus `routes/cve.rs` correlate observed request patterns against known
vulnerability signatures, so a probe against a known-vulnerable path raises the probability
layer's score before exploitation succeeds.

## LLM Gateway

`routes/llm_gateway.rs` fronts model calls made by the platform. Every prompt passes through
`kohnex-prompt-inspector` first, which screens for prompt injection, PII, and harmful content.
Routing and inspection state persist in `016_llm_gateway.sql`.

## Webhooks

`routes/webhooks.rs` plus `webhook_dispatcher.rs` deliver decision and alert events to
registered endpoints. Registrations live in `012_webhooks.sql`; delivery is dispatched
asynchronously so a slow receiver cannot stall the decision path.

## Authentication

`routes/auth.rs` issues and validates bearer tokens signed with `JWT_SECRET` (`jsonwebtoken`).
Passwords are hashed with `bcrypt`. A static `API_KEY` is accepted for service-to-service calls.
Users are stored in `011_users.sql`.

## Production Hardening

- Graceful shutdown (SIGTERM/SIGINT)
- DB pool retry with backoff (10 attempts, 2s delay)
- Config validation at startup (7 checks)
- Health endpoint (DB/Redis/NATS ping)
- Body limit (256KB), rate limit (120/min), graph depth cap (5)
- Connection pooling: `min_connections(2)`, `acquire_timeout(3s)`, `max_lifetime(30min)`, `test_before_acquire(true)`
