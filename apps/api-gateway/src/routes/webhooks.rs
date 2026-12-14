use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, patch, post},
    Json, Router,
};
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::state::AppState;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateWebhookRequest {
    pub name: String,
    pub url: String,
    pub event_type: Option<String>,
    pub secret: Option<String>,
}

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/webhooks", get(list_webhooks))
        .route("/webhooks", post(create_webhook))
        .route("/webhooks/{id}", delete(delete_webhook))
        .route("/webhooks/{id}/toggle", patch(toggle_webhook))
}

#[utoipa::path(
    get,
    path = "/webhooks",
    tag = "webhooks",
    responses(
        (status = 200, description = "List of webhooks"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn list_webhooks(State(state): State<Arc<Mutex<AppState>>>) -> impl IntoResponse {
    let app = state.lock().await;
    match app.webhook_repo.list_all().await {
        Ok(list) => Json(list).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": "unable to list webhooks"})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/webhooks",
    tag = "webhooks",
    request_body = CreateWebhookRequest,
    responses(
        (status = 201, description = "Webhook created"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn create_webhook(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(req): Json<CreateWebhookRequest>,
) -> impl IntoResponse {
    if req.name.trim().is_empty() || req.name.len() > 255 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "name must be 1-255 characters"})),
        )
            .into_response();
    }

    let url_str = req.url.trim();
    if url_str.is_empty() || url_str.len() > 2048 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "url must be 1-2048 characters"})),
        )
            .into_response();
    }

    let parsed_url = match url::Url::parse(url_str) {
        Ok(u) => u,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "invalid url format"})),
            )
                .into_response()
        }
    };

    match parsed_url.scheme() {
        "https" => {}
        "http" => {}
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "url must use http or https scheme"})),
            )
                .into_response()
        }
    }

    if let Some(host) = parsed_url.host_str() {
        let blocked = [
            "localhost",
            "127.0.0.1",
            "0.0.0.0",
            "::1",
            "169.254.169.254",
        ];
        if blocked.contains(&host) {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "url cannot point to internal addresses"})),
            )
                .into_response();
        }
        if host.starts_with("10.") || host.starts_with("192.168.") || host.starts_with("169.254.") {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "url cannot point to private addresses"})),
            )
                .into_response();
        }
        if let Some(second) = host.split('.').nth(1).and_then(|o| o.parse::<u8>().ok()) {
            if let Some(first) = host.split('.').next().and_then(|o| o.parse::<u8>().ok()) {
                if first == 172 && second >= 16 && second <= 31 {
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(serde_json::json!({"error": "url cannot point to private addresses"})),
                    )
                        .into_response();
                }
            }
        }
    }

    let app = state.lock().await;
    match app
        .webhook_repo
        .create(&kohnex_storage::repository::CreateWebhook {
            name: req.name,
            url: url_str.to_string(),
            event_type: req.event_type,
            secret: req.secret,
        })
        .await
    {
        Ok(wh) => (StatusCode::CREATED, Json(serde_json::json!(wh))).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": "unable to create webhook"})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    delete,
    path = "/webhooks/{id}",
    tag = "webhooks",
    params(
        ("id" = Uuid, Path, description = "Webhook ID to delete"),
    ),
    responses(
        (status = 204, description = "Webhook deleted"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn delete_webhook(
    State(state): State<Arc<Mutex<AppState>>>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    let app = state.lock().await;
    match app.webhook_repo.delete(id).await {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": "unable to delete webhook"})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    patch,
    path = "/webhooks/{id}/toggle",
    tag = "webhooks",
    params(
        ("id" = Uuid, Path, description = "Webhook ID to toggle"),
    ),
    responses(
        (status = 200, description = "Webhook toggled"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn toggle_webhook(
    State(state): State<Arc<Mutex<AppState>>>,
    Path(id): Path<Uuid>,
    Json(body): Json<serde_json::Value>,
) -> impl IntoResponse {
    let enabled = body
        .get("enabled")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let app = state.lock().await;
    match app.webhook_repo.toggle(id, enabled).await {
        Ok(_) => Json(serde_json::json!({"status": "updated"})).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": "unable to toggle webhook"})),
        )
            .into_response(),
    }
}
