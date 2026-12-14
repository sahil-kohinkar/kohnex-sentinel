use axum::{extract::State, http::StatusCode, response::IntoResponse, routing::get, Json, Router};
use serde::Serialize;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::state::AppState;

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct RetentionConfig {
    pub retain_audit_days: i64,
    pub retain_risk_days: i64,
    pub retain_ioc_days: i64,
}

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new().route("/settings/retention", get(get_retention_config))
}

#[utoipa::path(
    get,
    path = "/settings/retention",
    tag = "settings",
    responses(
        (status = 200, description = "Current retention configuration", body = RetentionConfig),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn get_retention_config(State(state): State<Arc<Mutex<AppState>>>) -> impl IntoResponse {
    let pool = {
        let app = state.lock().await;
        app.entity_repo.pool().clone()
    };

    let rows: Vec<(String, String)> =
        match sqlx::query_as("SELECT key, value FROM retention_config")
            .fetch_all(&pool)
            .await
        {
            Ok(r) => r,
            Err(_) => {
                return (
                    StatusCode::OK,
                    Json(serde_json::json!(RetentionConfig {
                        retain_audit_days: 90,
                        retain_risk_days: 365,
                        retain_ioc_days: 180,
                    })),
                )
                    .into_response();
            }
        };

    let mut config = RetentionConfig {
        retain_audit_days: 90,
        retain_risk_days: 365,
        retain_ioc_days: 180,
    };
    for (key, value) in &rows {
        let val = value.parse().unwrap_or(90);
        match key.as_str() {
            "retain_audit_days" => config.retain_audit_days = val,
            "retain_risk_days" => config.retain_risk_days = val,
            "retain_ioc_days" => config.retain_ioc_days = val,
            _ => {}
        }
    }

    (StatusCode::OK, Json(serde_json::json!(config))).into_response()
}
