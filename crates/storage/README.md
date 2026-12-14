# Kohnex Storage

PostgreSQL and Redis storage layer for the Kohnex Sentinel VX platform.

Provides repositories for all entities, threat DNA, sessions, campaigns, IOCs, CVEs, audit logs, webhooks, MITRE mappings, and users. Uses `sqlx` for async PostgreSQL and `redis-rs` for Redis caching.

Key exports: `create_pool`, `run_migrations`, `PgPool`, and all repository types under `repository::*`.
