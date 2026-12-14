use std::sync::Arc;

use axum::{
    extract::{Query, State},
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::Mutex;

use crate::state::AppState;

#[derive(Deserialize)]
pub struct AlertsQuery {
    limit: Option<i64>,
    offset: Option<i64>,
    action: Option<String>,
}

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/alerts", get(list_alerts))
        .route("/alerts/recent", get(recent_alerts))
        .route("/alerts/count", get(count_alerts))
}

#[utoipa::path(
    get,
    path = "/alerts/count",
    tag = "alerts",
    params(
        ("action" = Option<String>, Query, description = "Optional action filter"),
    ),
    responses(
        (status = 200, description = "Total count of matching audit logs"),
    ),
)]
async fn count_alerts(
    State(state): State<Arc<Mutex<AppState>>>,
    Query(query): Query<AlertsQuery>,
) -> impl IntoResponse {
    let app = state.lock().await;
    let action = query.action.as_deref();
    match app.audit_repo.count_total(action).await {
        Ok(count) => Json(json!({"count": count})).into_response(),
        Err(e) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/alerts",
    tag = "alerts",
    params(
        ("limit" = Option<i64>, Query, description = "Max rows"),
        ("offset" = Option<i64>, Query, description = "Pagination offset"),
        ("action" = Option<String>, Query, description = "Optional action filter"),
    ),
    responses(
        (status = 200, description = "List of audit logs with pagination"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn list_alerts(
    State(state): State<Arc<Mutex<AppState>>>,
    Query(query): Query<AlertsQuery>,
) -> impl IntoResponse {
    let app = state.lock().await;
    let limit = query.limit.unwrap_or(50).max(1).min(200);
    let offset = query.offset.unwrap_or(0).max(0);
    let action = query.action.as_deref();

    match app.audit_repo.list_paginated(limit, offset, action).await {
        Ok(rows) => Json(json!(rows)).into_response(),
        Err(e) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/alerts/recent",
    tag = "alerts",
    responses(
        (status = 200, description = "Recent alerts"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn recent_alerts(
    State(state): State<Arc<Mutex<AppState>>>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.audit_repo.list_recent(20).await {
        Ok(rows) => Json(json!(rows)).into_response(),
        Err(e) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}
