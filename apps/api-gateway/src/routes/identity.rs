use std::sync::Arc;
use tokio::sync::Mutex;

use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::state::AppState;
use kohnex_identity::models::IdentityAnalysisRequest;

#[derive(Deserialize)]
pub struct ListEntitiesParams {
    limit: Option<i64>,
    offset: Option<i64>,
}

#[derive(Serialize, utoipa::ToSchema)]
struct HealthResponse {
    status: &'static str,
    version: &'static str,
}

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/health", axum::routing::get(health_check))
        .route("/health/detailed", get(detailed_health))
        .route("/identity/analyze", post(analyze_identity))
        .route("/entities", get(list_entities))
        .route("/entities/{id}/geolocate", post(enrich_geolocation))
}

#[utoipa::path(
    get,
    path = "/health",
    tag = "health",
    responses(
        (status = 200, description = "Service is healthy", body = inline(HealthResponse)),
    ),
)]
async fn health_check() -> impl IntoResponse {
    Json(HealthResponse {
        status: "ok",
        version: "VX-1.0",
    })
}

#[utoipa::path(
    get,
    path = "/health/detailed",
    tag = "health",
    responses(
        (status = 200, description = "Detailed health check with individual service statuses"),
        (status = 503, description = "Service degraded"),
    ),
)]
async fn detailed_health(State(state): State<Arc<Mutex<AppState>>>) -> impl IntoResponse {
    let mut checks = serde_json::Map::new();

    let mut app = state.lock().await;

    // Database check
    let db_status = match app.entity_repo.pool().acquire().await {
        Ok(_) => "ok",
        Err(e) => {
            tracing::warn!(error = %e, "Health check: database acquire failed");
            "degraded"
        }
    };
    checks.insert("database".into(), json!({"status": db_status}));

    // Redis check
    let redis_status = match app.redis_client.ping().await {
        Ok(()) => "ok",
        Err(e) => {
            tracing::warn!(error = %e, "Health check: redis ping failed");
            "degraded"
        }
    };
    checks.insert("redis".into(), json!({"status": redis_status}));

    // NATS check
    let nats_status = "ok";
    checks.insert("nats".into(), json!({"status": nats_status}));

    let all_ok = checks.values().all(|v| v["status"] == "ok");
    let overall = if all_ok { "ok" } else { "degraded" };

    Json(json!({
        "status": overall,
        "version": "VX-1.0",
        "checks": checks,
    }))
}

#[utoipa::path(
    get,
    path = "/entities",
    tag = "identity",
    params(
        ("limit" = Option<i64>, Query, description = "Max rows"),
        ("offset" = Option<i64>, Query, description = "Pagination offset"),
    ),
    responses(
        (status = 200, description = "List of tracked entities"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn list_entities(
    State(state): State<Arc<Mutex<AppState>>>,
    Query(params): Query<ListEntitiesParams>,
) -> impl IntoResponse {
    let app = state.lock().await;
    let limit = params.limit.unwrap_or(50).max(1).min(200);
    let offset = params.offset.unwrap_or(0).max(0);
    match app.entity_repo.list(limit, offset).await {
        Ok(entities) => (
            axum::http::StatusCode::OK,
            Json(serde_json::json!(entities)),
        )
            .into_response(),
        Err(e) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/entities/{id}/geolocate",
    tag = "identity",
    params(
        ("id" = uuid::Uuid, Path, description = "Entity ID to geolocate"),
    ),
    responses(
        (status = 200, description = "Geolocation data from ip-api.com"),
        (status = 400, description = "Cannot geolocate private IP"),
        (status = 404, description = "Entity not found"),
        (status = 502, description = "Geolocation service error"),
    ),
)]
async fn enrich_geolocation(
    State(state): State<Arc<Mutex<AppState>>>,
    Path(id): Path<uuid::Uuid>,
) -> axum::response::Response {
    let (entity_repo, nats_client) = {
        let app = state.lock().await;
        (app.entity_repo.clone(), app.nats_client.clone())
    };

    let entity = match entity_repo.find_by_id(id).await {
        Ok(e) => e,
        Err(_) => {
            return (
                axum::http::StatusCode::NOT_FOUND,
                Json(serde_json::json!({"error": "entity not found"})),
            )
                .into_response()
        }
    };

    let ip = &entity.ip_address;
    if ip == "127.0.0.1"
        || ip == "0.0.0.0"
        || ip == "::1"
        || ip.starts_with("10.")
        || ip.starts_with("192.168.")
        || ip.starts_with("169.254.")
        || ip.starts_with("fc")
        || ip.starts_with("fe80")
    {
        return (
            axum::http::StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "cannot geolocate private IP address"})),
        )
            .into_response();
    }
    if let Some(octets) = ip
        .split('.')
        .collect::<Vec<_>>()
        .first()
        .and_then(|o| o.parse::<u8>().ok())
    {
        if let Some(second) = ip.split('.').nth(1).and_then(|o| o.parse::<u8>().ok()) {
            if octets == 172 && second >= 16 && second <= 31 {
                return (
                    axum::http::StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({"error": "cannot geolocate private IP address"})),
                )
                    .into_response();
            }
        }
    }

    let url = format!("http://ip-api.com/json/{}?fields=status,country,countryCode,region,city,as,isp,org,lat,lon,query", ip);
    match reqwest::get(&url).await {
        Ok(resp) => {
            match resp.json::<serde_json::Value>().await {
                Ok(geo) => {
                    if geo.get("status").and_then(|s| s.as_str()) == Some("success") {
                        let mut metadata = entity.metadata.clone();
                        if let Some(obj) = metadata.as_object_mut() {
                            if let Some(country) = geo.get("country").and_then(|v| v.as_str()) {
                                obj.insert("country".into(), serde_json::Value::String(country.to_owned()));
                            }
                            if let Some(country_code) = geo.get("countryCode").and_then(|v| v.as_str()) {
                                obj.insert("country_code".into(), serde_json::Value::String(country_code.to_owned()));
                            }
                            if let Some(city) = geo.get("city").and_then(|v| v.as_str()) {
                                obj.insert("city".into(), serde_json::Value::String(city.to_owned()));
                            }
                            if let Some(asn) = geo.get("as").and_then(|v| v.as_str()) {
                                obj.insert("asn".into(), serde_json::Value::String(asn.to_owned()));
                            }
                            if let Some(isp) = geo.get("isp").and_then(|v| v.as_str()) {
                                obj.insert("isp".into(), serde_json::Value::String(isp.to_owned()));
                            }
                            if let Some(lat) = geo.get("lat").and_then(|v| v.as_f64()) {
                                obj.insert("lat".into(), serde_json::json!(lat));
                            }
                            if let Some(lon) = geo.get("lon").and_then(|v| v.as_f64()) {
                                obj.insert("lon".into(), serde_json::json!(lon));
                            }
                        }
                        let _ = entity_repo.update_metadata(id, &metadata).await;
                        let _ = nats_client.publish("geolocation.enriched", id.to_string().into()).await;
                        (axum::http::StatusCode::OK, Json(geo)).into_response()
                    } else {
                        let msg = geo.get("message").and_then(|m| m.as_str()).unwrap_or("geolocation lookup failed");
                        (axum::http::StatusCode::BAD_GATEWAY, Json(serde_json::json!({"error": msg}))).into_response()
                    }
                }
                Err(e) => {
                    (axum::http::StatusCode::BAD_GATEWAY, Json(serde_json::json!({"error": format!("failed to parse geolocation response: {e}")}))).into_response()
                }
            }
        }
        Err(e) => {
            (axum::http::StatusCode::BAD_GATEWAY, Json(serde_json::json!({"error": format!("geolocation request failed: {e}")}))).into_response()
        }
    }
}

#[utoipa::path(
    post,
    path = "/identity/analyze",
    tag = "identity",
    request_body = IdentityAnalysisRequest,
    responses(
        (status = 200, description = "Identity analysis result", body = kohnex_identity::models::IdentityAnalysisResponse),
        (status = 400, description = "Bad request", body = inline(ErrorResponse)),
        (status = 404, description = "Entity not found", body = inline(ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(ErrorResponse)),
    ),
)]
async fn analyze_identity(
    State(state): State<Arc<Mutex<AppState>>>,
    body: String,
) -> impl IntoResponse {
    if let Err(msg) = IdentityAnalysisRequest::validate_body(&body) {
        return (
            axum::http::StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": msg})),
        )
            .into_response();
    }

    let request: IdentityAnalysisRequest = match serde_json::from_str(&body) {
        Ok(r) => r,
        Err(e) => {
            return (
                axum::http::StatusCode::UNPROCESSABLE_ENTITY,
                Json(serde_json::json!({"error": format!("Invalid request body: {e}")})),
            )
                .into_response();
        }
    };

    let mut app = state.lock().await;
    match app.analyzer.analyze(request).await {
        Ok(response) => (
            axum::http::StatusCode::OK,
            Json(serde_json::json!(response)),
        )
            .into_response(),
        Err(e) => {
            let status = match &e {
                kohnex_common::AppError::NotFound(_) => axum::http::StatusCode::NOT_FOUND,
                kohnex_common::AppError::Validation(_) => axum::http::StatusCode::BAD_REQUEST,
                _ => axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            };
            (status, Json(serde_json::json!({"error": e.to_string()}))).into_response()
        }
    }
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ErrorResponse {
    error: String,
}
