use axum::{
    body::Body,
    extract::{Request, State},
    http::{header, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub role: String,
    pub exp: usize,
    pub iat: usize,
}

#[derive(Debug, Clone)]
pub struct UserContext {
    pub user_id: Uuid,
    #[allow(dead_code)]
    pub role: String,
}

#[allow(dead_code)]
pub fn create_token(
    subject: &str,
    role: &str,
    secret: &str,
    expiry_hours: i64,
) -> Result<String, jsonwebtoken::errors::Error> {
    let now = chrono::Utc::now();
    let claims = Claims {
        sub: subject.into(),
        role: role.into(),
        iat: now.timestamp() as usize,
        exp: (now + chrono::Duration::hours(expiry_hours)).timestamp() as usize,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
}

pub async fn auth_middleware(
    State(state): State<Arc<Mutex<AppState>>>,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    let config = {
        let app = state.lock().await;
        app.config.clone()
    };

    let path = req.uri().path();

    let public_paths = [
        "/health",
        "/swagger-ui",
        "/openapi.json",
        "/events/health",
        "/auth/register",
        "/auth/login",
        "/waitlist",
    ];
    if public_paths.iter().any(|p| path.starts_with(p)) {
        return next.run(req).await;
    }

    let auth_header = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|s| s.to_owned());

    let api_key_header = req
        .headers()
        .get("X-API-Key")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_owned());

    if let Some(token) = auth_header {
        match decode::<Claims>(
            &token,
            &DecodingKey::from_secret(config.jwt_secret.as_bytes()),
            &Validation::default(),
        ) {
            Ok(data) => {
                    let ctx = UserContext {
                        user_id: Uuid::parse_str(&data.claims.sub).unwrap_or_default(),
                        role: data.claims.role,
                    };
                req.extensions_mut().insert(ctx);
                return next.run(req).await;
            }
            Err(_) => {
                return (
                    StatusCode::UNAUTHORIZED,
                    Json(serde_json::json!({"error": "invalid token"})),
                )
                    .into_response();
            }
        }
    }

    if let Some(api_key) = api_key_header {
        if config.api_key.as_deref() == Some(&api_key) {
            let mut hasher = DefaultHasher::new();
            api_key.hash(&mut hasher);
            let hash = hasher.finish();
            let ctx = UserContext {
                user_id: Uuid::from_u128(hash as u128),
                role: "api".into(),
            };
            req.extensions_mut().insert(ctx);
            return next.run(req).await;
        }
    }

    (
        StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({"error": "missing or invalid authentication"})),
    )
        .into_response()
}
