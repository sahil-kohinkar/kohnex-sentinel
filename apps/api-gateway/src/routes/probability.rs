use std::sync::Arc;
use tokio::sync::Mutex;

use axum::{extract::State, response::IntoResponse, routing::post, Json, Router};

use crate::state::AppState;
use kohnex_probability::models::{ProbabilityAnalysisRequest, RiskAssessmentRequest};

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/probability/analyze", post(analyze_probability))
        .route("/risk/calculate", post(calculate_risk))
}

#[utoipa::path(
    post,
    path = "/probability/analyze",
    tag = "probability",
    request_body = ProbabilityAnalysisRequest,
    responses(
        (status = 200, description = "Probability analysis result", body = kohnex_probability::models::ProbabilityAnalysisResponse),
        (status = 400, description = "Bad request", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 404, description = "Entity not found", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]
async fn analyze_probability(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(request): Json<ProbabilityAnalysisRequest>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.probability_analyzer.analyze(request).await {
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
    path = "/risk/calculate",
    tag = "probability",
    request_body = RiskAssessmentRequest,
    responses(
        (status = 200, description = "Risk assessment result", body = kohnex_probability::models::RiskAssessmentResponse),
        (status = 400, description = "Bad request", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]
async fn calculate_risk(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(request): Json<RiskAssessmentRequest>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.probability_analyzer.calculate_risk(request).await {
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
