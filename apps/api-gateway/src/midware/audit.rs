use axum::{
    body::Body,
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::midware::auth::UserContext;
use crate::state::AppState;

pub async fn audit_middleware(
    State(state): State<Arc<Mutex<AppState>>>,
    req: Request<Body>,
    next: Next,
) -> Response {
    let method = req.method().to_string();
    let path = req.uri().path().to_string();
    let ip = req
        .headers()
        .get("X-Forwarded-For")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.to_string());
    let user_agent = req
        .headers()
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.to_string());
    let user_id = req
        .extensions()
        .get::<UserContext>()
        .map(|ctx| ctx.user_id.to_string());

    let res = next.run(req).await;

    let status = res.status();
    let repo = {
        let app = state.lock().await;
        app.audit_repo.clone()
    };

    let action = format!("{} {}", method, path);
    tokio::spawn(async move {
        if let Err(e) = repo
            .log(&kohnex_storage::repository::CreateAuditLog {
                entity_id: None,
                action: &action,
                resource: &path,
                details: Some(
                    serde_json::json!({"status": status.as_u16(), "method": method}),
                ),
                ip_address: ip.as_deref(),
                user_agent: user_agent.as_deref(),
                actor_type: "api",
                actor_id: user_id.as_deref(),
            })
            .await
        {
            tracing::warn!("Failed to write audit log: {e}");
        }
    });

    res
}
