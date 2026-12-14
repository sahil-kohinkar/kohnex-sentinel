use std::sync::OnceLock;
use std::time::Instant;

use axum::{
    body::Body,
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use prometheus::{register_counter_vec, register_histogram_vec, CounterVec, HistogramVec};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::state::AppState;

static REQUEST_COUNTER: OnceLock<CounterVec> = OnceLock::new();
static REQUEST_DURATION: OnceLock<HistogramVec> = OnceLock::new();
static ORACLE_DECISIONS: OnceLock<CounterVec> = OnceLock::new();

fn request_counter() -> &'static CounterVec {
    REQUEST_COUNTER.get_or_init(|| {
        register_counter_vec!(
            "kohnex_requests_total",
            "Total number of API requests",
            &["method", "path", "status"]
        )
        .expect("Failed to register kohnex_requests_total")
    })
}

fn request_duration() -> &'static HistogramVec {
    REQUEST_DURATION.get_or_init(|| {
        register_histogram_vec!(
            "kohnex_request_duration_seconds",
            "Request duration in seconds",
            &["method", "path"]
        )
        .expect("Failed to register kohnex_request_duration_seconds")
    })
}

pub fn oracle_decisions() -> &'static CounterVec {
    ORACLE_DECISIONS.get_or_init(|| {
        register_counter_vec!(
            "kohnex_oracle_decisions_total",
            "Oracle decision count by action",
            &["action", "layer"]
        )
        .expect("Failed to register kohnex_oracle_decisions_total")
    })
}

fn normalize_path(path: &str) -> &str {
    if path.starts_with("/health") {
        "/health"
    } else if path.starts_with("/auth/") {
        "/auth/*"
    } else if path.starts_with("/entities") {
        "/entities"
    } else if path.starts_with("/identity") {
        "/identity/*"
    } else if path.starts_with("/graph") {
        "/graph/*"
    } else if path.starts_with("/temporal") {
        "/temporal/*"
    } else if path.starts_with("/probability") {
        "/probability/*"
    } else if path.starts_with("/oracle") {
        "/oracle/*"
    } else if path.starts_with("/decision") {
        "/decision/*"
    } else if path.starts_with("/evidence") {
        "/evidence/*"
    } else if path.starts_with("/habituation") {
        "/habituation/*"
    } else if path.starts_with("/vector") {
        "/vector/*"
    } else if path.starts_with("/association") {
        "/association/*"
    } else if path.starts_with("/alerts") {
        "/alerts/*"
    } else if path.starts_with("/events") {
        "/events/*"
    } else if path.starts_with("/threat-intel") {
        "/threat-intel/*"
    } else if path.starts_with("/webhooks") {
        "/webhooks/*"
    } else if path.starts_with("/mitre") {
        "/mitre/*"
    } else if path.starts_with("/search") {
        "/search"
    } else if path.starts_with("/cve") {
        "/cve/*"
    } else if path.starts_with("/llm") {
        "/llm/*"
    } else if path.starts_with("/export") {
        "/export/*"
    } else if path.starts_with("/settings") {
        "/settings/*"
    } else if path.starts_with("/waitlist") {
        "/waitlist/*"
    } else if path.starts_with("/metrics") {
        "/metrics"
    } else if path.starts_with("/swagger-ui") {
        "/swagger-ui"
    } else if path.starts_with("/openapi.json") {
        "/openapi.json"
    } else {
        "/other"
    }
}

pub async fn telemetry_middleware(
    State(_state): State<Arc<Mutex<AppState>>>,
    req: Request<Body>,
    next: Next,
) -> Response {
    let method = req.method().to_string();
    let path = normalize_path(req.uri().path()).to_string();
    let start = Instant::now();

    let response = next.run(req).await;

    let duration = start.elapsed().as_secs_f64();
    let status = response.status().as_u16().to_string();

    request_counter()
        .with_label_values(&[&method, &path, &status])
        .inc();
    request_duration()
        .with_label_values(&[&method, &path])
        .observe(duration);

    response
}
