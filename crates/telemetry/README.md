# kohnex-telemetry

Centralized tracing and logging initialisation. Exposes `init(log_level, is_production)` which configures `tracing-subscriber` with JSON formatting in production and human-readable output in development.
