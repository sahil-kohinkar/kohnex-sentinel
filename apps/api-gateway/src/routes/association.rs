use std::sync::Arc;
use tokio::sync::Mutex;

use axum::{
    extract::{Path, State},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use uuid::Uuid;

use crate::state::AppState;
use kohnex_associative_memory::models::{LearnPatternRequest, QueryPatternRequest};

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/association/learn", post(learn_pattern))
        .route("/association/query", post(query_pattern))
        .route("/association/{pattern_id}", get(get_association_stats))
}

#[utoipa::path(
    post,
    path = "/association/learn",
    tag = "association",
    request_body = LearnPatternRequest,
    responses(
        (status = 200, description = "Pattern learned", body = kohnex_associative_memory::models::LearnPatternResponse),
        (status = 400, description = "Bad request", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]
async fn learn_pattern(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(request): Json<LearnPatternRequest>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.associative_memory_analyzer.learn(request).await {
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

#[utoipa::path(
    post,
    path = "/association/query",
    tag = "association",
    request_body = QueryPatternRequest,
    responses(
        (status = 200, description = "Association query result", body = kohnex_associative_memory::models::AssociationResult),
        (status = 400, description = "Bad request", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]
async fn query_pattern(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(request): Json<QueryPatternRequest>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.associative_memory_analyzer.query(request).await {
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

#[utoipa::path(
    get,
    path = "/association/{pattern_id}",
    tag = "association",
    params(
        ("pattern_id" = Uuid, Path, description = "Pattern ID"),
    ),
    responses(
        (status = 200, description = "Association statistics", body = kohnex_associative_memory::models::AssociationStatsResponse),
        (status = 404, description = "Pattern not found", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]
async fn get_association_stats(
    State(state): State<Arc<Mutex<AppState>>>,
    Path(pattern_id): Path<Uuid>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.associative_memory_analyzer.get_stats(pattern_id).await {
        Ok(response) => (
            axum::http::StatusCode::OK,
            Json(serde_json::json!(response)),
        )
            .into_response(),
        Err(e) => {
            let status = match &e {
                kohnex_common::AppError::NotFound(_) => axum::http::StatusCode::NOT_FOUND,
                _ => axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            };
            (status, Json(serde_json::json!({"error": e.to_string()}))).into_response()
        }
    }
}
