use axum::{
    body::Body,
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex;

use kohnex_storage::redis::RedisClient;

use super::auth::UserContext;
use crate::state::AppState;

#[derive(Clone)]
pub struct RateLimiter {
    redis: RedisClient,
    key_prefix: String,
    max_requests: u64,
    window_secs: u64,
}

impl RateLimiter {
    pub fn new(redis: RedisClient, key_prefix: &str, max_requests: u64, window_secs: u64) -> Self {
        Self {
            redis,
            key_prefix: format!("ratelimit:{}", key_prefix),
            max_requests,
            window_secs,
        }
    }

    pub async fn check_ip(&self, ip: IpAddr) -> bool {
        self.check(&format!("{}:{}", self.key_prefix, ip)).await
    }

    pub async fn check_user(&self, user_id: &str) -> bool {
        self.check(&format!("{}:user:{}", self.key_prefix, user_id))
            .await
    }

    async fn check(&self, key: &str) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64();
        let window_start = now - self.window_secs as f64;

        let mut client = self.redis.clone();

        let _ = client
            .zremrangebyscore(key, f64::NEG_INFINITY, window_start)
            .await;
        let count: u64 = client.zcard(key).await.unwrap_or(0);

        if count >= self.max_requests {
            return false;
        }

        let _ = client.zadd(key, now, &now.to_string()).await;
        let _ = client.expire(key, self.window_secs + 5).await;

        true
    }
}

fn extract_ip(req: &Request<Body>) -> IpAddr {
    req.headers()
        .get("X-Forwarded-For")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .and_then(|v| v.trim().parse::<IpAddr>().ok())
        .or_else(|| req.extensions().get::<IpAddr>().copied())
        .unwrap_or_else(|| "127.0.0.1".parse().unwrap())
}

fn resolve_endpoint_limits<'a>(
    path: &str,
    general: &'a RateLimiter,
    auth: &'a RateLimiter,
    identity: &'a RateLimiter,
    llm: &'a RateLimiter,
    waitlist: &'a RateLimiter,
) -> &'a RateLimiter {
    if path.starts_with("/auth/") {
        return auth;
    }
    if path.starts_with("/identity/analyze") {
        return identity;
    }
    if path.starts_with("/llm/") {
        return llm;
    }
    if path.starts_with("/waitlist/") {
        return waitlist;
    }
    general
}

pub async fn rate_limit_middleware(
    State(state): State<Arc<Mutex<AppState>>>,
    req: Request<Body>,
    next: Next,
) -> Response {
    let (general, auth, identity, llm, waitlist) = {
        let app = state.lock().await;
        (
            app.rate_limiter.clone(),
            app.auth_rate_limiter.clone(),
            app.identity_rate_limiter.clone(),
            app.llm_rate_limiter.clone(),
            app.waitlist_rate_limiter.clone(),
        )
    };

    let ip = extract_ip(&req);
    let path = req.uri().path();
    let limiter = resolve_endpoint_limits(path, &general, &auth, &identity, &llm, &waitlist);

    let allowed = if let Some(ctx) = req.extensions().get::<UserContext>() {
        limiter.check_user(&ctx.user_id.to_string()).await && limiter.check_ip(ip).await
    } else {
        limiter.check_ip(ip).await
    };

    if !allowed {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(serde_json::json!({"error": "rate limit exceeded"})),
        )
            .into_response();
    }

    next.run(req).await
}
