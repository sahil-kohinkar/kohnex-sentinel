use std::sync::Arc;
use tokio::sync::Mutex;

use axum::{
    extract::State,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};

use crate::state::AppState;
use kohnex_graph::models::GraphBuildRequest;

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/graph/build", post(build_graph))
        .route("/graph/analyze", get(analyze_graph))
}

#[utoipa::path(
    post,
    path = "/graph/build",
    tag = "graph",
    request_body = GraphBuildRequest,
    responses(
        (status = 200, description = "Graph built and analyzed", body = kohnex_graph::models::GraphAnalysisResponse),
        (status = 400, description = "Bad request", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 404, description = "Entity not found", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]

async fn build_graph(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(mut request): Json<GraphBuildRequest>,
) -> impl IntoResponse {
    const MAX_DEPTH: usize = 5;
    if let Some(d) = request.depth {
        request.depth = Some(d.min(MAX_DEPTH));
    }
    let app = state.lock().await;
    match app.graph_analyzer.analyze(request).await {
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
    path = "/graph/analyze",
    tag = "graph",
    responses(
        (status = 200, description = "Default graph analysis", body = kohnex_graph::models::GraphAnalysisResponse),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]
async fn analyze_graph(State(state): State<Arc<Mutex<AppState>>>) -> impl IntoResponse {
    let app = state.lock().await;
    let request = GraphBuildRequest {
        entity_id: None,
        session_id: None,
        campaign_id: None,
        depth: Some(3),
    };
    match app.graph_analyzer.analyze(request).await {
        Ok(response) => (
            axum::http::StatusCode::OK,
            Json(serde_json::json!(response)),
        )
            .into_response(),
        Err(e) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}
