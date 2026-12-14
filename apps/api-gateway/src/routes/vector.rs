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
use kohnex_threat_vector::models::VectorPredictRequest;

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/vector/predict", post(predict_vector))
        .route("/vector/path/{node_id}", get(get_vector_path))
        .route("/vector/neighbors/{node_id}", get(get_neighbors))
}

#[utoipa::path(
    post,
    path = "/vector/predict",
    tag = "vector",
    request_body = VectorPredictRequest,
    responses(
        (status = 200, description = "Threat vector prediction", body = kohnex_threat_vector::models::VectorPrediction),
        (status = 400, description = "Bad request", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 404, description = "Node not found", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]
async fn predict_vector(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(request): Json<VectorPredictRequest>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.vector_analyzer.predict(request).await {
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
    path = "/vector/path/{node_id}",
    tag = "vector",
    params(
        ("node_id" = Uuid, Path, description = "Node ID"),
    ),
    responses(
        (status = 200, description = "Threat path", body = kohnex_threat_vector::models::VectorPathResponse),
        (status = 404, description = "Node not found", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]
async fn get_vector_path(
    State(state): State<Arc<Mutex<AppState>>>,
    Path(node_id): Path<Uuid>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.vector_analyzer.get_path(node_id).await {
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

#[utoipa::path(
    get,
    path = "/vector/neighbors/{node_id}",
    tag = "vector",
    params(
        ("node_id" = Uuid, Path, description = "Node ID"),
    ),
    responses(
        (status = 200, description = "Neighbor nodes", body = kohnex_threat_vector::models::NeighborsResponse),
        (status = 404, description = "Node not found", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]
async fn get_neighbors(
    State(state): State<Arc<Mutex<AppState>>>,
    Path(node_id): Path<Uuid>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.vector_analyzer.get_neighbors(node_id).await {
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
