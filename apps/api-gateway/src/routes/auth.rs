use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::midware::auth::{create_token, UserContext};
use crate::state::AppState;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    #[serde(default = "default_display_name")]
    pub display_name: String,
    #[serde(default = "default_role")]
    pub role: String,
}

fn default_display_name() -> String {
    String::new()
}
fn default_role() -> String {
    "viewer".into()
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AuthResponse {
    pub token: String,
    pub user: UserProfile,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct UserProfile {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub role: String,
}

#[allow(dead_code)]
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .route("/auth/me", get(me))
}

#[utoipa::path(
    post,
    path = "/auth/register",
    tag = "auth",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered successfully", body = AuthResponse),
        (status = 400, description = "Validation error"),
        (status = 409, description = "Email already registered"),
    ),
)]
async fn register(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(req): Json<RegisterRequest>,
) -> impl IntoResponse {
    if req.email.is_empty() || req.password.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "email and password are required"})),
        );
    }

    if req.password.len() < 6 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "password must be at least 6 characters"})),
        );
    }

    if !["admin", "analyst", "viewer"].contains(&req.role.as_str()) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "role must be admin, analyst, or viewer"})),
        );
    }

    let (user_repo, jwt_secret, bcrypt_cost, jwt_expiry) = {
        let app = state.lock().await;
        (
            app.user_repo.clone(),
            app.config.jwt_secret.clone(),
            app.config.bcrypt_cost,
            app.config.jwt_expiry_hours,
        )
    };

    if user_repo
        .find_by_email(&req.email)
        .await
        .unwrap_or(None)
        .is_some()
    {
        return (
            StatusCode::CONFLICT,
            Json(serde_json::json!({"error": "email already registered"})),
        );
    }

    let password_hash = match bcrypt::hash(&req.password, bcrypt_cost) {
        Ok(h) => h,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "failed to hash password"})),
            );
        }
    };

    let user = match user_repo
        .create(&kohnex_storage::repository::CreateUser {
            email: req.email.clone(),
            password_hash,
            display_name: req.display_name.clone(),
            role: req.role.clone(),
        })
        .await
    {
        Ok(u) => u,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": format!("failed to create user: {e}")})),
            );
        }
    };

    let token = match create_token(&user.id.to_string(), &user.role, &jwt_secret, jwt_expiry) {
        Ok(t) => t,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "failed to generate token"})),
            );
        }
    };

    (
        StatusCode::CREATED,
        Json(serde_json::json!(AuthResponse {
            token,
            user: UserProfile {
                id: user.id.to_string(),
                email: user.email,
                display_name: user.display_name,
                role: user.role,
            },
        })),
    )
}

#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = AuthResponse),
        (status = 401, description = "Invalid credentials"),
    ),
)]
async fn login(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(req): Json<LoginRequest>,
) -> impl IntoResponse {
    let (user_repo, jwt_secret, jwt_expiry) = {
        let app = state.lock().await;
        (
            app.user_repo.clone(),
            app.config.jwt_secret.clone(),
            app.config.jwt_expiry_hours,
        )
    };

    let user = match user_repo.find_by_email(&req.email).await {
        Ok(Some(u)) => Some(u),
        Ok(None) => None,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": format!("database error: {e}")})),
            );
        }
    };

    let valid = match &user {
        Some(u) => bcrypt::verify(&req.password, &u.password_hash).unwrap_or(false),
        None => {
            bcrypt::verify(
                &req.password,
                "$2b$12$dummyhashdummyhashdummyhashdummyhashdummyhashdu",
            )
            .unwrap_or(false);
            false
        }
    };

    if !valid {
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error": "invalid email or password"})),
        );
    }

    let user = match user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": "invalid email or password"})),
            );
        }
    };

    let token = match create_token(&user.id.to_string(), &user.role, &jwt_secret, jwt_expiry) {
        Ok(t) => t,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "failed to generate token"})),
            );
        }
    };

    (
        StatusCode::OK,
        Json(serde_json::json!(AuthResponse {
            token,
            user: UserProfile {
                id: user.id.to_string(),
                email: user.email,
                display_name: user.display_name,
                role: user.role,
            },
        })),
    )
}

#[utoipa::path(
    get,
    path = "/auth/me",
    tag = "auth",
    responses(
        (status = 200, description = "Current user profile", body = UserProfile),
        (status = 404, description = "User not found"),
    ),
)]
async fn me(
    State(state): State<Arc<Mutex<AppState>>>,
    axum::Extension(ctx): axum::Extension<UserContext>,
) -> impl IntoResponse {
    let app = state.lock().await;

    let user = match app.user_repo.find_by_id(ctx.user_id).await {
        Ok(Some(u)) => u,
        _ => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({"error": "user not found"})),
            );
        }
    };

    (
        StatusCode::OK,
        Json(serde_json::json!(UserProfile {
            id: user.id.to_string(),
            email: user.email,
            display_name: user.display_name,
            role: user.role,
        })),
    )
}
