use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use serde::Deserialize;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::state::AppState;
use kohnex_storage::repository::CreateIoc;

#[derive(Deserialize)]
pub struct IocQuery {
    limit: Option<i64>,
    offset: Option<i64>,
}

#[derive(Deserialize)]
pub struct BulkIocRequest {
    indicators: Vec<CreateIoc>,
}

#[derive(Deserialize)]
pub struct LookupQuery {
    r#type: String,
    value: String,
}

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/threat-intel/iocs", get(list_iocs).post(ingest_ioc))
        .route("/threat-intel/iocs/bulk", post(ingest_iocs_bulk))
        .route("/threat-intel/iocs/{id}", delete(delete_ioc))
        .route("/threat-intel/lookup", get(lookup_ioc))
        .route("/threat-intel/matches", get(list_matches))
}

#[utoipa::path(
    get,
    path = "/threat-intel/iocs",
    tag = "threat-intel",
    params(
        ("limit" = Option<i64>, Query, description = "Max rows"),
        ("offset" = Option<i64>, Query, description = "Pagination offset"),
    ),
    responses(
        (status = 200, description = "List of active IOCs", body = Vec<kohnex_storage::repository::ThreatIntelIocRow>),
    ),
)]
async fn list_iocs(
    State(state): State<Arc<Mutex<AppState>>>,
    Query(query): Query<IocQuery>,
) -> impl IntoResponse {
    let app = state.lock().await;
    let limit = query.limit.unwrap_or(50).max(1).min(200);
    let offset = query.offset.unwrap_or(0).max(0);
    match app.ioc_repo.list_active(limit, offset).await {
        Ok(rows) => Json(serde_json::json!(rows)).into_response(),
        Err(e) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/threat-intel/iocs",
    tag = "threat-intel",
    request_body = kohnex_storage::repository::CreateIoc,
    responses(
        (status = 201, description = "IOC ingested", body = kohnex_storage::repository::ThreatIntelIocRow),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn ingest_ioc(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(ioc): Json<CreateIoc>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.ioc_repo.upsert(&ioc).await {
        Ok(row) => {
            tracing::info!(indicator_type = %row.indicator_type, value = %row.indicator_value, "ioc ingested");
            (
                axum::http::StatusCode::CREATED,
                Json(serde_json::json!(row)),
            )
                .into_response()
        }
        Err(e) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/threat-intel/iocs/bulk",
    tag = "threat-intel",
    request_body = BulkIocRequest,
    responses(
        (status = 201, description = "Bulk IOCs ingested"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn ingest_iocs_bulk(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(bulk): Json<BulkIocRequest>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.ioc_repo.bulk_upsert(&bulk.indicators).await {
        Ok(rows) => {
            tracing::info!(count = rows.len(), "bulk iocs ingested");
            (
                axum::http::StatusCode::CREATED,
                Json(serde_json::json!({"ingested": rows.len()})),
            )
                .into_response()
        }
        Err(e) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    delete,
    path = "/threat-intel/iocs/{id}",
    tag = "threat-intel",
    params(
        ("id" = Uuid, Path, description = "IOC ID to deactivate"),
    ),
    responses(
        (status = 200, description = "IOC deactivated"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn delete_ioc(
    State(state): State<Arc<Mutex<AppState>>>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.ioc_repo.deactivate(id).await {
        Ok(()) => Json(serde_json::json!({"status": "deactivated"})).into_response(),
        Err(e) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/threat-intel/lookup",
    tag = "threat-intel",
    params(
        ("type" = String, Query, description = "IOC type (ip, domain, hash, url)"),
        ("value" = String, Query, description = "IOC value"),
    ),
    responses(
        (status = 200, description = "Matching IOC found", body = kohnex_storage::repository::ThreatIntelIocRow),
        (status = 404, description = "IOC not found"),
    ),
)]
async fn lookup_ioc(
    State(state): State<Arc<Mutex<AppState>>>,
    Query(query): Query<LookupQuery>,
) -> impl IntoResponse {
    let app = state.lock().await;
    tracing::debug!(ioc_type = %query.r#type, ioc_value = %query.value, "lookup_ioc called");
    match app.ioc_repo.lookup(&query.r#type, &query.value).await {
        Ok(Some(row)) => Json(serde_json::json!(row)).into_response(),
        Ok(None) => (
            axum::http::StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "IOC not found or expired"})),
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
    get,
    path = "/threat-intel/matches",
    tag = "threat-intel",
    responses(
        (status = 200, description = "Recent IOC matches", body = Vec<kohnex_storage::repository::ThreatIntelMatchRow>),
    ),
)]
async fn list_matches(State(state): State<Arc<Mutex<AppState>>>) -> impl IntoResponse {
    let app = state.lock().await;
    match app.ioc_repo.recent_matches(50).await {
        Ok(rows) => Json(serde_json::json!(rows)).into_response(),
        Err(e) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}
