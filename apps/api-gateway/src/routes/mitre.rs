use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::state::AppState;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct MapRequest {
    pub mitre_id: Uuid,
    pub entity_id: Option<Uuid>,
    pub campaign_id: Option<Uuid>,
    pub confidence: Option<f64>,
    pub source: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct EntityQuery {
    pub entity_id: Option<Uuid>,
    pub campaign_id: Option<Uuid>,
}

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/mitre/ttps", get(list_ttps))
        .route("/mitre/mappings", get(list_mappings))
        .route("/mitre/map", post(create_mapping))
        .route("/mitre/mappings/{id}", delete(delete_mapping))
}

#[utoipa::path(
    get,
    path = "/mitre/ttps",
    tag = "mitre",
    responses(
        (status = 200, description = "List of MITRE ATT&CK TTPs"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn list_ttps(State(state): State<Arc<Mutex<AppState>>>) -> impl IntoResponse {
    let app = state.lock().await;
    match app.mitre_repo.list_ttps().await {
        Ok(ttps) => Json(ttps).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("{e}")})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/mitre/mappings",
    tag = "mitre",
    params(
        ("entity_id" = Option<Uuid>, Query, description = "Filter by entity ID"),
        ("campaign_id" = Option<Uuid>, Query, description = "Filter by campaign ID"),
    ),
    responses(
        (status = 200, description = "List of MITRE mappings"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn list_mappings(
    State(state): State<Arc<Mutex<AppState>>>,
    Query(q): Query<EntityQuery>,
) -> impl IntoResponse {
    let app = state.lock().await;
    let result = if let Some(eid) = q.entity_id {
        app.mitre_repo.get_mappings_for_entity(eid).await
    } else if let Some(cid) = q.campaign_id {
        app.mitre_repo.get_mappings_for_campaign(cid).await
    } else {
        app.mitre_repo.get_all_mappings().await
    };
    match result {
        Ok(m) => Json(m).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("{e}")})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/mitre/map",
    tag = "mitre",
    request_body = MapRequest,
    responses(
        (status = 201, description = "MITRE mapping created"),
        (status = 400, description = "Missing entity_id or campaign_id"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn create_mapping(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(req): Json<MapRequest>,
) -> impl IntoResponse {
    if req.entity_id.is_none() && req.campaign_id.is_none() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "entity_id or campaign_id required"})),
        )
            .into_response();
    }
    let app = state.lock().await;
    match app
        .mitre_repo
        .create_mapping(
            req.mitre_id,
            req.entity_id,
            req.campaign_id,
            req.confidence.unwrap_or(0.5),
            &req.source.unwrap_or_else(|| "manual".into()),
        )
        .await
    {
        Ok(m) => (StatusCode::CREATED, Json(serde_json::json!(m))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("{e}")})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    delete,
    path = "/mitre/mappings/{id}",
    tag = "mitre",
    params(
        ("id" = Uuid, Path, description = "Mapping ID to delete"),
    ),
    responses(
        (status = 204, description = "Mapping deleted"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn delete_mapping(
    State(state): State<Arc<Mutex<AppState>>>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.mitre_repo.delete_mapping(id).await {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("{e}")})),
        )
            .into_response(),
    }
}
