use std::sync::Arc;
use tokio::sync::Mutex;

use axum::{
    extract::State,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};

use crate::state::AppState;
use kohnex_temporal::models::TemporalAnalysisRequest;

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/temporal/analyze", post(analyze_temporal))
        .route("/temporal/predictions", get(get_predictions))
}

#[utoipa::path(
    post,
    path = "/temporal/analyze",
    tag = "temporal",
    request_body = TemporalAnalysisRequest,
    responses(
        (status = 200, description = "Temporal analysis result", body = kohnex_temporal::models::TemporalAnalysisResponse),
        (status = 400, description = "Bad request", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 404, description = "Entity not found", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]
async fn analyze_temporal(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(request): Json<TemporalAnalysisRequest>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.temporal_analyzer.analyze(request).await {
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
    path = "/temporal/predictions",
    tag = "temporal",
    responses(
        (status = 200, description = "Current predictions (stub)"),
    ),
)]
async fn get_predictions(State(state): State<Arc<Mutex<AppState>>>) -> impl IntoResponse {
    let _app = state.lock().await;
    Json(serde_json::json!({"predictions": [], "message": "Endpoint available"}))
}
