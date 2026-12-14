use std::sync::Arc;
use tokio::sync::Mutex;

use axum::{extract::State, response::IntoResponse, routing::post, Json, Router};
use uuid::Uuid;

use crate::state::AppState;
use kohnex_oracle::models::{DecisionRequest, EvidenceRequest};

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/decision/generate", post(generate_decision))
        .route("/evidence/preserve", post(preserve_evidence))
}

async fn check_ioc_for_entity(
    app: &tokio::sync::MutexGuard<'_, AppState>,
    entity_id: Uuid,
) -> Option<f64> {
    let entity = app.entity_repo.find_by_id(entity_id).await.ok()?;
    let matches = app
        .ioc_repo
        .lookup_by_entity_ip(&entity.ip_address)
        .await
        .ok()?;
    if matches.is_empty() {
        return None;
    }

    // Score based on highest IOC severity
    let max_severity = matches
        .iter()
        .map(|ioc| match ioc.severity.as_str() {
            "critical" => 0.95,
            "high" => 0.85,
            "medium" => 0.65,
            _ => 0.45,
        })
        .fold(0.0f64, f64::max);

    Some(max_severity)
}

#[utoipa::path(
    post,
    path = "/decision/generate",
    tag = "oracle",
    request_body = DecisionRequest,
    responses(
        (status = 200, description = "Decision generated", body = kohnex_oracle::models::DecisionResponse),
        (status = 400, description = "Bad request", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 404, description = "Entity not found", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]
async fn generate_decision(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(mut request): Json<DecisionRequest>,
) -> impl IntoResponse {
    let app = state.lock().await;

    // Check IOC matches for the entity and inject score
    if request.ioc_score.is_none() {
        request.ioc_score = check_ioc_for_entity(&app, request.entity_id).await;
    }

    match app.oracle_analyzer.generate_decision(request).await {
        Ok(ref response) => {
            crate::midware::telemetry::oracle_decisions()
                .with_label_values(&[&response.decision.as_str(), "oracle"])
                .inc();
            for vote in &response.quorum_summary.votes {
                crate::midware::telemetry::oracle_decisions()
                    .with_label_values(&[&vote.action, &vote.layer])
                    .inc();
            }
            (
                axum::http::StatusCode::OK,
                Json(serde_json::json!(response)),
            )
                .into_response()
        }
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
    path = "/evidence/preserve",
    tag = "oracle",
    request_body = EvidenceRequest,
    responses(
        (status = 201, description = "Evidence preserved", body = kohnex_oracle::models::EvidenceResponse),
        (status = 400, description = "Bad request", body = inline(crate::routes::identity::ErrorResponse)),
        (status = 500, description = "Internal server error", body = inline(crate::routes::identity::ErrorResponse)),
    ),
)]
async fn preserve_evidence(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(request): Json<EvidenceRequest>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.oracle_analyzer.preserve_evidence(request).await {
        Ok(response) => (
            axum::http::StatusCode::CREATED,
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
