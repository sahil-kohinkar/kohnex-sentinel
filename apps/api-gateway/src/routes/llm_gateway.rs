use std::sync::Arc;
use std::time::Instant;

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::state::AppState;

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/llm/analyze", post(analyze_prompt))
        .route("/llm/chat/completions", post(chat_completions))
        .route("/llm/logs", get(list_logs))
        .route("/llm/stats", get(get_stats))
        .route("/llm/rules", get(list_rules).post(create_rule))
        .route("/llm/rules/{id}", delete(delete_rule))
        .route("/llm/rules/{id}/toggle", post(toggle_rule))
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct AnalyzeRequest {
    pub prompt: String,
    pub user_id: Option<Uuid>,
    pub model: Option<String>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct AnalyzeResponse {
    pub risk_score: f64,
    pub decision: String,
    pub confidence: f64,
    pub findings: Vec<Value>,
    pub latency_ms: u64,
}

#[derive(Deserialize, utoipa::IntoParams)]
pub struct LogQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct CreateRuleRequest {
    pub rule_type: String,
    pub pattern: String,
    pub action: String,
    pub severity: String,
    pub description: Option<String>,
}

#[derive(Deserialize, Serialize, utoipa::ToSchema)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ChatCompletionRequest {
    pub model: Option<String>,
    pub messages: Vec<ChatMessage>,
    pub temperature: Option<f64>,
    pub max_tokens: Option<u32>,
    /// Accepted for OpenAI-compatible clients. Streaming responses are not
    /// implemented — the field is parsed and ignored.
    #[allow(dead_code)]
    pub stream: Option<bool>,
    pub user: Option<String>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ChatCompletionResponse {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<ChatChoice>,
    pub usage: Option<ChatUsage>,
    pub security: Option<SecurityScanResult>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ChatChoice {
    pub index: u32,
    pub message: ChatResponseMessage,
    pub finish_reason: String,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ChatResponseMessage {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ChatUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct SecurityScanResult {
    pub risk_score: f64,
    pub decision: String,
    pub confidence: f64,
    pub findings: Vec<Value>,
    pub latency_ms: u64,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct BlockedResponse {
    pub error: String,
    pub security: SecurityScanResult,
}

fn run_scan(app: &AppState, text: &str, start: Instant) -> (f64, String, f64, Vec<Value>, u64) {
    let results = app.prompt_inspector.analyze(text);
    let findings: Vec<Value> = results
        .iter()
        .flat_map(|r| {
            r.findings
                .iter()
                .map(|f| {
                    json!({
                        "detector": r.layer,
                        "pattern": f.pattern,
                        "severity": f.severity,
                        "confidence": r.confidence,
                        "snippet": f.snippet,
                    })
                })
                .collect::<Vec<_>>()
        })
        .collect();

    let risk_score = results.iter().map(|r| r.risk_score).fold(0.0_f64, f64::max);
    let confidence = results.iter().map(|r| r.confidence).fold(0.0_f64, f64::max);

    let decision = if risk_score >= 0.8 {
        "block"
    } else if risk_score >= 0.5 {
        "escalate"
    } else {
        "allow"
    };

    let latency_ms = start.elapsed().as_millis() as u64;

    (
        risk_score,
        decision.to_string(),
        confidence,
        findings,
        latency_ms,
    )
}

fn extract_prompt_text(messages: &[ChatMessage]) -> String {
    messages
        .iter()
        .map(|m| format!("{}: {}", m.role, m.content))
        .collect::<Vec<_>>()
        .join("\n")
}

#[utoipa::path(
    post,
    path = "/llm/analyze",
    tag = "llm-gateway",
    request_body = AnalyzeRequest,
    responses(
        (status = 200, description = "Prompt analysis result"),
    ),
)]
async fn analyze_prompt(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(body): Json<AnalyzeRequest>,
) -> impl IntoResponse {
    if body.prompt.len() > crate::state::MAX_PROMPT_LENGTH {
        return (StatusCode::BAD_REQUEST, Json(json!({
            "error": format!("prompt exceeds maximum length of {} characters", crate::state::MAX_PROMPT_LENGTH)
        }))).into_response();
    }

    let start = Instant::now();
    let mut app = state.lock().await;

    let prompt_hash = {
        use sha2::Digest;
        use sha2::Sha256;
        format!("{:x}", Sha256::digest(body.prompt.as_bytes()))
    };

    if app.check_prompt_cache(&prompt_hash) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({
                "error": "duplicate prompt detected, please wait before re-submitting"
            })),
        )
            .into_response();
    }

    let (risk_score, decision, confidence, findings, latency_ms) =
        run_scan(&app, &body.prompt, start);

    let preview: String = body.prompt.chars().take(500).collect();

    let _ = app
        .llm_prompt_repo
        .log(&kohnex_storage::repository::CreateLlmPromptLog {
            user_id: body.user_id,
            prompt_hash,
            prompt_preview: Some(preview.clone()),
            risk_score,
            decision: decision.clone(),
            confidence,
            findings: Some(json!(findings.clone())),
            latency_ms: latency_ms as i32,
            model: body.model.clone(),
            token_count: None,
        })
        .await;

    let _ = app
        .nats_client
        .publish(
            "llm.prompt.analyzed",
            json!({
                "event": "prompt.analyzed",
                "risk_score": risk_score,
                "decision": decision,
                "confidence": confidence,
                "findings": findings.clone(),
                "latency_ms": latency_ms,
                "prompt_preview": preview,
                "model": body.model,
                "user_id": body.user_id,
                "timestamp": chrono::Utc::now().to_rfc3339(),
            })
            .to_string()
            .into(),
        )
        .await;

    (
        StatusCode::OK,
        Json(json!(AnalyzeResponse {
            risk_score,
            decision,
            confidence,
            findings,
            latency_ms,
        })),
    )
        .into_response()
}

#[utoipa::path(
    post,
    path = "/llm/chat/completions",
    tag = "llm-gateway",
    request_body = ChatCompletionRequest,
    responses(
        (status = 200, description = "Chat completion with security scan"),
        (status = 403, description = "Prompt blocked by security policy"),
    ),
)]
async fn chat_completions(
    State(state): State<Arc<Mutex<AppState>>>,
    _headers: HeaderMap,
    Json(body): Json<ChatCompletionRequest>,
) -> impl IntoResponse {
    let semaphore = {
        let app = state.lock().await;
        app.llm_semaphore.clone()
    };

    let _permit = match semaphore.try_acquire() {
        Ok(p) => p,
        Err(_) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({"error": "too many concurrent LLM requests, please retry later"})),
            )
                .into_response();
        }
    };

    let combined_text = extract_prompt_text(&body.messages);

    if combined_text.len() > crate::state::MAX_PROMPT_LENGTH {
        return (StatusCode::BAD_REQUEST, Json(json!({
            "error": format!("prompt exceeds maximum length of {} characters", crate::state::MAX_PROMPT_LENGTH)
        }))).into_response();
    }

    let start = Instant::now();
    let mut app = state.lock().await;

    let preview: String = combined_text.chars().take(500).collect();

    let prompt_hash = {
        use sha2::{Digest, Sha256};
        format!("{:x}", Sha256::digest(combined_text.as_bytes()))
    };

    if app.check_prompt_cache(&prompt_hash) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({
                "error": "duplicate prompt detected, please wait before re-submitting"
            })),
        )
            .into_response();
    }

    let (risk_score, decision, confidence, findings, latency_ms) =
        run_scan(&app, &combined_text, start);

    let security = SecurityScanResult {
        risk_score,
        decision: decision.clone(),
        confidence,
        findings: findings.clone(),
        latency_ms,
    };

    let model = body
        .model
        .clone()
        .unwrap_or_else(|| app.config.llm_model.clone());
    let user_id = body.user.as_ref().and_then(|u| Uuid::parse_str(u).ok());

    if decision == "block" {
        let _ = app
            .llm_prompt_repo
            .log(&kohnex_storage::repository::CreateLlmPromptLog {
                user_id,
                prompt_hash: prompt_hash.clone(),
                prompt_preview: Some(preview.clone()),
                risk_score,
                decision: "block".into(),
                confidence,
                findings: Some(json!(findings.clone())),
                latency_ms: latency_ms as i32,
                model: Some(model.clone()),
                token_count: None,
            })
            .await;

        let _ = app
            .nats_client
            .publish(
                "llm.prompt.analyzed",
                json!({
                    "event": "prompt.blocked",
                    "risk_score": risk_score,
                    "decision": "block",
                    "confidence": confidence,
                    "findings": findings,
                    "latency_ms": latency_ms,
                    "prompt_preview": preview,
                    "model": model,
                    "user_id": user_id,
                    "timestamp": chrono::Utc::now().to_rfc3339(),
                })
                .to_string()
                .into(),
            )
            .await;

        return (
            StatusCode::FORBIDDEN,
            Json(json!(BlockedResponse {
                error: "Prompt blocked by security policy".into(),
                security,
            })),
        )
            .into_response();
    }

    if !app.llm_circuit_breaker.is_available().await {
        let _ = app
            .llm_prompt_repo
            .log(&kohnex_storage::repository::CreateLlmPromptLog {
                user_id,
                prompt_hash,
                prompt_preview: Some(preview.clone()),
                risk_score,
                decision: "circuit_open".into(),
                confidence,
                findings: Some(json!(findings.clone())),
                latency_ms: latency_ms as i32,
                model: Some(model.clone()),
                token_count: None,
            })
            .await;

        let _ = app
            .nats_client
            .publish(
                "llm.prompt.analyzed",
                json!({
                    "event": "proxy.circuit_open",
                    "risk_score": risk_score,
                    "decision": "circuit_open",
                    "confidence": confidence,
                    "findings": findings,
                    "latency_ms": latency_ms,
                    "prompt_preview": preview,
                    "model": model,
                    "user_id": user_id,
                    "timestamp": chrono::Utc::now().to_rfc3339(),
                })
                .to_string()
                .into(),
            )
            .await;

        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({
                "error": "LLM provider temporarily unavailable (circuit open)"
            })),
        )
            .into_response();
    }

    let provider_url = match app.config.llm_provider.as_str() {
        "anthropic" => "https://api.anthropic.com/v1/messages",
        _ => "https://api.openai.com/v1/chat/completions",
    };

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(app.config.llm_timeout_secs))
        .build()
        .unwrap();

    let mut req_headers = reqwest::header::HeaderMap::new();

    if app.config.llm_provider == "anthropic" {
        let _ = req_headers.insert(
            "x-api-key",
            reqwest::header::HeaderValue::from_str(&app.config.llm_api_key).unwrap(),
        );
        let _ = req_headers.insert(
            "anthropic-version",
            reqwest::header::HeaderValue::from_static("2023-06-01"),
        );
    } else {
        let auth_val = format!("Bearer {}", app.config.llm_api_key);
        let _ = req_headers.insert(
            reqwest::header::AUTHORIZATION,
            reqwest::header::HeaderValue::from_str(&auth_val).unwrap(),
        );
    }

    if decision == "escalate" {
        let _ = req_headers.insert(
            "X-Kohnex-Security-Warning",
            reqwest::header::HeaderValue::from_static("true"),
        );
    }

    let proxy_body = json!({
        "model": model,
        "messages": body.messages.iter().map(|m| json!({"role": m.role, "content": m.content})).collect::<Vec<_>>(),
        "temperature": body.temperature.unwrap_or(1.0),
        "max_tokens": body.max_tokens.unwrap_or(1024),
        "stream": false,
    });

    let nats_subject = "llm.prompt.analyzed";
    let nats_timestamp = chrono::Utc::now().to_rfc3339();
    let nats_payload =
        |event: &str, decision_val: &str, resp_model: Option<&str>, tokens: Option<i32>| {
            json!({
                "event": event,
                "risk_score": risk_score,
                "decision": decision_val,
                "confidence": confidence,
                "findings": findings,
                "latency_ms": latency_ms,
                "prompt_preview": preview,
                "model": resp_model,
                "user_id": user_id,
                "token_count": tokens,
                "timestamp": &nats_timestamp,
            })
            .to_string()
            .into()
        };

    match client
        .post(provider_url)
        .headers(req_headers)
        .json(&proxy_body)
        .send()
        .await
    {
        Ok(resp) => {
            let status = resp.status();
            let resp_body: Value = resp
                .json()
                .await
                .unwrap_or(json!({"error": "failed to parse response"}));

            let prompt_tokens = resp_body["usage"]["prompt_tokens"].as_u64().unwrap_or(0) as i32;
            let completion_tokens = resp_body["usage"]["completion_tokens"]
                .as_u64()
                .unwrap_or(0) as i32;

            let _ = app
                .llm_prompt_repo
                .log(&kohnex_storage::repository::CreateLlmPromptLog {
                    user_id,
                    prompt_hash,
                    prompt_preview: Some(preview.clone()),
                    risk_score,
                    decision: decision.clone(),
                    confidence,
                    findings: Some(json!(findings.clone())),
                    latency_ms: latency_ms as i32,
                    model: Some(model.clone()),
                    token_count: Some(prompt_tokens),
                })
                .await;

            if !status.is_success() {
                app.llm_circuit_breaker.record_failure().await;
                let _ = app
                    .nats_client
                    .publish(
                        nats_subject,
                        nats_payload("proxy.upstream_error", &decision, None, None),
                    )
                    .await;
                return (
                    StatusCode::BAD_GATEWAY,
                    Json(json!({
                        "error": "upstream provider error",
                        "status": status.as_u16(),
                        "details": resp_body,
                    })),
                )
                    .into_response();
            }

            app.llm_circuit_breaker.record_success().await;
            let _ = app
                .nats_client
                .publish(
                    nats_subject,
                    nats_payload(
                        "proxy.completed",
                        &decision,
                        Some(&model),
                        Some(prompt_tokens),
                    ),
                )
                .await;

            let response = ChatCompletionResponse {
                id: resp_body["id"].as_str().unwrap_or("unknown").into(),
                object: resp_body["object"]
                    .as_str()
                    .unwrap_or("chat.completion")
                    .into(),
                created: resp_body["created"].as_u64().unwrap_or(0),
                model: resp_body["model"].as_str().unwrap_or("").into(),
                choices: resp_body["choices"]
                    .as_array()
                    .map(|choices| {
                        choices
                            .iter()
                            .map(|c| ChatChoice {
                                index: c["index"].as_u64().unwrap_or(0) as u32,
                                message: ChatResponseMessage {
                                    role: c["message"]["role"]
                                        .as_str()
                                        .unwrap_or("assistant")
                                        .into(),
                                    content: c["message"]["content"].as_str().unwrap_or("").into(),
                                },
                                finish_reason: c["finish_reason"].as_str().unwrap_or("stop").into(),
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                usage: resp_body["usage"].as_object().map(|_| ChatUsage {
                    prompt_tokens: prompt_tokens as u32,
                    completion_tokens: completion_tokens as u32,
                    total_tokens: (prompt_tokens + completion_tokens) as u32,
                }),
                security: Some(security),
            };

            (StatusCode::OK, Json(json!(response))).into_response()
        }
        Err(e) => {
            app.llm_circuit_breaker.record_failure().await;
            let _ = app
                .llm_prompt_repo
                .log(&kohnex_storage::repository::CreateLlmPromptLog {
                    user_id,
                    prompt_hash,
                    prompt_preview: Some(preview.clone()),
                    risk_score,
                    decision: "error".into(),
                    confidence,
                    findings: Some(json!(findings.clone())),
                    latency_ms: latency_ms as i32,
                    model: Some(model.clone()),
                    token_count: None,
                })
                .await;

            let _ = app
                .nats_client
                .publish(
                    nats_subject,
                    nats_payload("proxy.error", "error", None, None),
                )
                .await;

            (
                StatusCode::BAD_GATEWAY,
                Json(json!({
                    "error": format!("upstream request failed: {}", e),
                })),
            )
                .into_response()
        }
    }
}

#[utoipa::path(
    get,
    path = "/llm/logs",
    tag = "llm-gateway",
    params(
        ("limit" = Option<i64>, Query, description = "Page size"),
        ("offset" = Option<i64>, Query, description = "Offset"),
    ),
    responses(
        (status = 200, description = "List of prompt logs"),
    ),
)]
async fn list_logs(
    State(state): State<Arc<Mutex<AppState>>>,
    Query(query): Query<LogQuery>,
) -> impl IntoResponse {
    let app = state.lock().await;
    let limit = query.limit.unwrap_or(50).min(200);
    let offset = query.offset.unwrap_or(0);
    match app.llm_prompt_repo.list_recent(limit, offset).await {
        Ok(logs) => Json(json!({"logs": logs})).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/llm/stats",
    tag = "llm-gateway",
    responses(
        (status = 200, description = "LLM gateway statistics"),
    ),
)]
async fn get_stats(State(state): State<Arc<Mutex<AppState>>>) -> impl IntoResponse {
    let app = state.lock().await;
    match app.llm_prompt_repo.stats().await {
        Ok(stats) => Json(json!(stats)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/llm/rules",
    tag = "llm-gateway",
    responses(
        (status = 200, description = "List of security rules"),
    ),
)]
async fn list_rules(State(state): State<Arc<Mutex<AppState>>>) -> impl IntoResponse {
    let app = state.lock().await;
    match app.llm_rule_repo.list_all().await {
        Ok(rules) => Json(json!({"rules": rules})).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

async fn reload_inspector_from_db(app: &mut AppState) {
    if let Ok(db_rules) = app.llm_rule_repo.list_all().await {
        let active: Vec<_> = db_rules.iter().filter(|r| r.enabled).collect();
        let to_patterns = |rules: &[&kohnex_storage::repository::LlmSecurityRuleRow]| -> Vec<kohnex_prompt_inspector::models::RulePattern> {
            rules.iter().map(|r| {
                let weight = match r.severity.as_str() {
                    "critical" => 0.95,
                    "high" => 0.8,
                    "medium" => 0.6,
                    _ => 0.3,
                };
                kohnex_prompt_inspector::models::RulePattern::new(&r.pattern, &r.pattern, weight)
            }).collect()
        };
        let injection: Vec<_> = active
            .iter()
            .filter(|r| r.rule_type == "injection")
            .copied()
            .collect();
        let pii: Vec<_> = active
            .iter()
            .filter(|r| r.rule_type == "pii")
            .copied()
            .collect();
        let harmful: Vec<_> = active
            .iter()
            .filter(|r| r.rule_type == "harmful")
            .copied()
            .collect();
        app.prompt_inspector.reload_from_rules(
            to_patterns(&injection),
            to_patterns(&pii),
            to_patterns(&harmful),
        );
    }
}

#[utoipa::path(
    post,
    path = "/llm/rules",
    tag = "llm-gateway",
    request_body = CreateRuleRequest,
    responses(
        (status = 201, description = "Rule created"),
    ),
)]
async fn create_rule(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(body): Json<CreateRuleRequest>,
) -> impl IntoResponse {
    let mut app = state.lock().await;
    match app
        .llm_rule_repo
        .create(&kohnex_storage::repository::CreateLlmSecurityRule {
            rule_type: body.rule_type,
            pattern: body.pattern,
            action: body.action,
            severity: body.severity,
            description: body.description,
        })
        .await
    {
        Ok(rule) => {
            reload_inspector_from_db(&mut app).await;
            (StatusCode::CREATED, Json(json!(rule))).into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    delete,
    path = "/llm/rules/{id}",
    tag = "llm-gateway",
    params(
        ("id" = Uuid, Path, description = "Rule ID"),
    ),
    responses(
        (status = 200, description = "Rule deleted"),
    ),
)]
async fn delete_rule(
    State(state): State<Arc<Mutex<AppState>>>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    let mut app = state.lock().await;
    match app.llm_rule_repo.delete(id).await {
        Ok(_) => {
            reload_inspector_from_db(&mut app).await;
            Json(json!({"deleted": true})).into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/llm/rules/{id}/toggle",
    tag = "llm-gateway",
    params(
        ("id" = Uuid, Path, description = "Rule ID"),
    ),
    responses(
        (status = 200, description = "Rule toggled"),
    ),
)]
async fn toggle_rule(
    State(state): State<Arc<Mutex<AppState>>>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    let mut app = state.lock().await;
    match app.llm_rule_repo.toggle(id).await {
        Ok(rule) => {
            reload_inspector_from_db(&mut app).await;
            Json(json!(rule)).into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}
