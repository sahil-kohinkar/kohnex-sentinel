mod docs;
mod loki_shipper;
mod midware;
mod nats_subscribers;
mod retention;
mod routes;
mod state;
mod webhook_dispatcher;

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Mutex, Semaphore};

use axum::{http::header, middleware, Router};
use tower_http::cors::CorsLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;

use kohnex_associative_memory::AssociativeMemoryAnalyzer;
use kohnex_common::AppConfig;
use kohnex_graph::GraphAnalyzer;
use kohnex_habituation::HabituationAnalyzer;
use kohnex_identity::IdentityAnalyzer;
use kohnex_oracle::OracleAnalyzer;
use kohnex_probability::ProbabilisticAnalyzer;
use kohnex_prompt_inspector::PromptInspector;
use kohnex_storage::postgres;
use kohnex_storage::redis::RedisClient;
use kohnex_storage::repository::*;
use kohnex_temporal::TemporalAnalyzer;
use kohnex_threat_vector::ThreatVectorAnalyzer;
use state::AppState;

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();
    let config = AppConfig::from_env();

    if let Err(errors) = config.validate() {
        for err in &errors {
            tracing::error!("Config validation error: {err}");
        }
        panic!(
            "Configuration validation failed with {} error(s)",
            errors.len()
        );
    }

    kohnex_telemetry::init(&config.log_level, config.is_production());

    tracing::info!("Starting Kohnex Sentinel VX API Gateway");

    let pg_pool = {
        let mut attempt = 0;
        loop {
            match postgres::create_pool(&config.database_url, 20).await {
                Ok(pool) => break pool,
                Err(e) => {
                    attempt += 1;
                    if attempt >= 10 {
                        panic!("Failed to connect to PostgreSQL after 10 attempts: {e}");
                    }
                    tracing::warn!(error = %e, attempt, "PostgreSQL connection failed, retrying in 2s...");
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            }
        }
    };

    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    if let Err(e) = postgres::run_migrations(&pg_pool, &migrations_path).await {
        tracing::warn!("Migrations failed (may be OK if already applied): {e}");
    }

    let redis_client = RedisClient::new(&config.redis_url)
        .await
        .expect("Failed to connect to Redis");

    let nats_client = async_nats::connect(&config.nats_url)
        .await
        .expect("Failed to connect to NATS");

    let entity_repo = EntityRepository::new(pg_pool.clone());
    let dna_repo = ThreatDnaRepository::new(pg_pool.clone());
    let session_repo = SessionRepository::new(pg_pool.clone());
    let campaign_repo = CampaignRepository::new(pg_pool.clone());
    let temporal_repo = TemporalRepository::new(pg_pool.clone());
    let audit_repo = AuditLogRepository::new(pg_pool.clone());
    let ioc_repo = IocRepository::new(pg_pool.clone());
    let user_repo = UserRepository::new(pg_pool.clone());
    let webhook_repo = WebhookRepository::new(pg_pool.clone());
    let mitre_repo = MitreRepository::new(pg_pool.clone());
    let cve_repo = CveRepository::new(pg_pool.clone());
    let llm_prompt_repo = LlmPromptRepository::new(pg_pool.clone());
    let llm_rule_repo = LlmRuleRepository::new(pg_pool.clone());
    let waitlist_repo = WaitlistRepository::new(pg_pool.clone());
    let mut prompt_inspector = PromptInspector::new();
    if let Ok(db_rules) = llm_rule_repo.list_all().await {
        let active: Vec<_> = db_rules.iter().filter(|r| r.enabled).collect();
        let to_patterns =
            |rules: &[&LlmSecurityRuleRow]| -> Vec<kohnex_prompt_inspector::models::RulePattern> {
                rules
                    .iter()
                    .map(|r| {
                        let weight = match r.severity.as_str() {
                            "critical" => 0.95,
                            "high" => 0.8,
                            "medium" => 0.6,
                            _ => 0.3,
                        };
                        kohnex_prompt_inspector::models::RulePattern::new(
                            &r.pattern, &r.pattern, weight,
                        )
                    })
                    .collect()
            };
        let injection: Vec<_> = active
            .iter()
            .filter(|r| r.rule_type == "injection")
            .copied()
            .collect();
        let pii: Vec<_> = active
            .iter()
            .filter(|r| r.rule_type == "pii")
            .copied()
            .collect();
        let harmful: Vec<_> = active
            .iter()
            .filter(|r| r.rule_type == "harmful")
            .copied()
            .collect();
        prompt_inspector.reload_from_rules(
            to_patterns(&injection),
            to_patterns(&pii),
            to_patterns(&harmful),
        );
        tracing::info!("Loaded {} active LLM security rules from DB", active.len());
    }

    let identity_analyzer = IdentityAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        campaign_repo.clone(),
        Some(kohnex_messaging::NatsPublisher::new(nats_client.clone())),
    );

    let graph_analyzer = GraphAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        campaign_repo.clone(),
        Some(kohnex_messaging::NatsPublisher::new(nats_client.clone())),
    );

    let temporal_analyzer = TemporalAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        campaign_repo.clone(),
        Some(kohnex_messaging::NatsPublisher::new(nats_client.clone())),
    );

    let probability_analyzer = ProbabilisticAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        temporal_repo.clone(),
        Some(kohnex_messaging::NatsPublisher::new(nats_client.clone())),
    );

    let habituation_repo = HabituationRepository::new(pg_pool.clone());
    let habituation_analyzer = HabituationAnalyzer::new(habituation_repo);

    let vector_repo = ThreatVectorRepository::new(pg_pool.clone());
    let vector_analyzer = ThreatVectorAnalyzer::new(vector_repo);

    let association_repo = AssociationRepository::new(pg_pool.clone());
    let associative_memory_analyzer = AssociativeMemoryAnalyzer::new(association_repo);

    let nats_client_for_subs = nats_client.clone();

    let oracle_analyzer = OracleAnalyzer::new(
        entity_repo.clone(),
        dna_repo,
        temporal_repo,
        Some(kohnex_messaging::NatsPublisher::new(nats_client.clone())),
    );

    let audit_repo_arc = Arc::new(Mutex::new(audit_repo.clone()));
    nats_subscribers::spawn_subscribers(nats_client_for_subs, audit_repo_arc.clone()).await;

    tokio::spawn(loki_shipper::run(
        audit_repo.clone(),
        std::env::var("LOKI_URL").ok(),
    ));
    retention::run(pg_pool.clone()).await;

    let rate_limiter = midware::rate_limit::RateLimiter::new(
        redis_client.clone(),
        "general",
        config.rate_limit_per_minute,
        60,
    );
    let auth_rate_limiter =
        midware::rate_limit::RateLimiter::new(redis_client.clone(), "auth", 20, 60);
    let identity_rate_limiter =
        midware::rate_limit::RateLimiter::new(redis_client.clone(), "identity", 30, 60);
    let llm_rate_limiter = midware::rate_limit::RateLimiter::new(
        redis_client.clone(),
        "llm",
        config.llm_rate_limit_per_minute,
        60,
    );
    let waitlist_rate_limiter =
        midware::rate_limit::RateLimiter::new(redis_client.clone(), "waitlist", 5, 60);

    let llm_semaphore = Arc::new(Semaphore::new(config.llm_max_concurrent as usize));
    let llm_circuit_breaker = midware::circuit_breaker::CircuitBreaker::new(
        config.llm_cb_failure_threshold,
        config.llm_cb_cooldown_secs,
    );

    let state = Arc::new(Mutex::new(AppState {
        config: config.clone(),
        analyzer: identity_analyzer,
        graph_analyzer,
        temporal_analyzer,
        campaign_repo,
        entity_repo: entity_repo.clone(),
        probability_analyzer,
        oracle_analyzer,
        habituation_analyzer,
        vector_analyzer,
        associative_memory_analyzer,
        redis_client,
        session_repo,
        audit_repo,
        ioc_repo,
        user_repo,
        webhook_repo,
        mitre_repo,
        cve_repo,
        llm_prompt_repo,
        llm_rule_repo,
        waitlist_repo,
        prompt_inspector,
        rate_limiter,
        auth_rate_limiter,
        identity_rate_limiter,
        llm_rate_limiter,
        waitlist_rate_limiter,
        prompt_cache: std::collections::HashMap::new(),
        llm_semaphore,
        llm_circuit_breaker,
        nats_client: nats_client.clone(),
    }));

    webhook_dispatcher::spawn(state.clone()).await;

    let app = Router::new()
        .merge(routes::auth::routes())
        .merge(routes::identity::routes())
        .merge(routes::graph::routes())
        .merge(routes::temporal::routes())
        .merge(routes::probability::routes())
        .merge(routes::oracle::routes())
        .merge(routes::habituation::routes())
        .merge(routes::vector::routes())
        .merge(routes::association::routes())
        .merge(routes::alerts::routes())
        .merge(routes::events::routes())
        .merge(routes::threat_intel::routes())
        .merge(routes::webhooks::routes())
        .merge(routes::mitre::routes())
        .merge(routes::search::routes())
        .merge(routes::cve::routes())
        .merge(routes::llm_gateway::routes())
        .merge(routes::export::routes())
        .merge(routes::retention_settings::routes())
        .merge(routes::waitlist::routes())
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            midware::rate_limit::rate_limit_middleware,
        ))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            midware::auth::auth_middleware,
        ))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            midware::audit::audit_middleware,
        ))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            midware::telemetry::telemetry_middleware,
        ))
        .merge(routes::metrics::routes())
        .merge(
            utoipa_swagger_ui::SwaggerUi::new("/swagger-ui")
                .url("/openapi.json", docs::ApiDoc::openapi()),
        )
        .layer(TraceLayer::new_for_http())
        .layer({
            let cors = if config.is_production() {
                CorsLayer::new()
                    .allow_origin(
                        config
                            .cors_allowed_origin
                            .parse::<axum::http::HeaderValue>()
                            .unwrap(),
                    )
                    .allow_methods([
                        axum::http::Method::GET,
                        axum::http::Method::POST,
                        axum::http::Method::OPTIONS,
                    ])
                    .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
            } else {
                CorsLayer::permissive()
            };
            cors
        })
        .layer(RequestBodyLimitLayer::new(config.max_request_size))
        .with_state(state);

    let addr = format!("{}:{}", config.server_host, config.server_port);
    tracing::info!("Listening on {addr}");

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind address");

    let shutdown_signal = async {
        let ctrl_c = async {
            tokio::signal::ctrl_c()
                .await
                .expect("Failed to install Ctrl+C handler");
        };

        #[cfg(unix)]
        let terminate = async {
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                .expect("Failed to install SIGTERM handler")
                .recv()
                .await;
        };

        #[cfg(not(unix))]
        let terminate = std::future::pending::<()>();

        tokio::select! {
            _ = ctrl_c => {},
            _ = terminate => {},
        }

        tracing::info!("Shutdown signal received, starting graceful shutdown...");
    };

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal)
        .await
        .expect("Server failed");

    tracing::info!("Closing database pool...");
    pg_pool.close().await;

    tracing::info!("Graceful shutdown complete.");
}
