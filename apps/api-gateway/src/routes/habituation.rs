use std::sync::Arc;
use tokio::sync::Mutex;

use axum::{
    extract::{Path, State},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};

use crate::state::AppState;
use kohnex_habituation::models::{HabituationInput, RegisterPatternRequest};

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/habituation/evaluate", post(evaluate_noise))
        .route("/habituation/register", post(register_pattern))
        .route("/habituation/{pattern_hash}", get(pattern_stats))
}

#[utoipa::path(
    post,
    path = "/habituation/evaluate",
    tag = "habituation",
    request_body = HabituationInput,
    responses(
        (status = 200, description = "Noise evaluation result", body = kohnex_habituation::models::NoiseResult),
        (status = 400, description = "Bad request", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]
async fn evaluate_noise(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(request): Json<HabituationInput>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.habituation_analyzer.evaluate(request).await {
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
    path = "/habituation/register",
    tag = "habituation",
    request_body = RegisterPatternRequest,
    responses(
        (status = 200, description = "Pattern registered", body = kohnex_habituation::models::RegisterPatternResponse),
        (status = 400, description = "Bad request", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]
async fn register_pattern(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(request): Json<RegisterPatternRequest>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.habituation_analyzer.register(request).await {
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
    path = "/habituation/{pattern_hash}",
    tag = "habituation",
    params(
        ("pattern_hash" = String, Path, description = "Pattern hash"),
    ),
    responses(
        (status = 200, description = "Pattern statistics", body = kohnex_habituation::models::PatternStatsResponse),
        (status = 404, description = "Pattern not found", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]
async fn pattern_stats(
    State(state): State<Arc<Mutex<AppState>>>,
    Path(pattern_hash): Path<String>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.habituation_analyzer.get_stats(&pattern_hash).await {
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
