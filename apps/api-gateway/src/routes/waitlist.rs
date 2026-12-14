use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::state::AppState;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct WaitlistRequest {
    pub email: String,
    pub company: Option<String>,
    pub role: Option<String>,
    pub interests: Option<Vec<String>>,
}

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/waitlist/join", post(join_waitlist))
        .route("/waitlist/count", get(get_waitlist_count))
}

fn is_valid_email(email: &str) -> bool {
    let email = email.trim();
    if email.is_empty() || email.len() > 255 {
        return false;
    }
    let at_count = email.chars().filter(|c| *c == '@').count();
    if at_count != 1 {
        return false;
    }
    let parts: Vec<&str> = email.split('@').collect();
    let local = parts[0];
    let domain = parts[1];
    !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
}

#[utoipa::path(
    post,
    path = "/waitlist/join",
    tag = "waitlist",
    request_body = WaitlistRequest,
    responses(
        (status = 201, description = "Joined waitlist"),
        (status = 400, description = "Invalid request"),
        (status = 409, description = "Email already registered"),
    ),
)]
async fn join_waitlist(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(body): Json<WaitlistRequest>,
) -> impl IntoResponse {
    let email = body.email.trim().to_lowercase();

    if !is_valid_email(&email) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "invalid email address"
            })),
        )
            .into_response();
    }

    if body.interests.as_ref().map_or(false, |i| i.len() > 10) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "too many interests selected"
            })),
        )
            .into_response();
    }

    let repo = {
        let app = state.lock().await;
        app.waitlist_repo.clone()
    };

    let interests = body.interests.unwrap_or_default();

    match repo
        .create(
            &email,
            body.company.as_deref(),
            body.role.as_deref(),
            &interests,
            "website",
        )
        .await
    {
        Ok(Some(id)) => (
            StatusCode::CREATED,
            Json(serde_json::json!({
                "id": id.to_string(),
                "email": email,
                "message": "Successfully joined the waitlist"
            })),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "error": "email already registered"
            })),
        )
            .into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "unable to process request"
            })),
        )
            .into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/waitlist/count",
    tag = "waitlist",
    responses(
        (status = 200, description = "Waitlist count"),
    ),
)]
async fn get_waitlist_count(State(state): State<Arc<Mutex<AppState>>>) -> impl IntoResponse {
    let repo = {
        let app = state.lock().await;
        app.waitlist_repo.clone()
    };

    match repo.count().await {
        Ok(count) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "count": count
            })),
        )
            .into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "unable to process request"
            })),
        )
            .into_response(),
    }
}
