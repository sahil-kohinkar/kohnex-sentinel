use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::state::AppState;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct CveSearchParams {
    pub q: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct CreateCveMappingParams {
    pub ioc_id: Option<Uuid>,
    pub cve_id: String,
    pub description: Option<String>,
    pub cvss_score: Option<f64>,
    pub severity: Option<String>,
    pub affected_product: Option<String>,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ListParams {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/cve/search", get(search_cve))
        .route("/cve/mappings", get(list_cve_mappings))
        .route("/cve/mappings", post(create_cve_mapping))
        .route("/cve/mappings/{id}", delete(delete_cve_mapping))
        .route("/cve/ioc/{ioc_id}", get(list_cve_by_ioc))
}

#[utoipa::path(
    get,
    path = "/cve/search",
    tag = "cve",
    params(
        ("q" = String, Query, description = "Keyword to search CVEs against NVD database"),
    ),
    responses(
        (status = 200, description = "NVD search results"),
        (status = 502, description = "NVD API request failed"),
    ),
)]
async fn search_cve(Query(params): Query<CveSearchParams>) -> impl IntoResponse {
    let url = format!(
        "https://services.nvd.nist.gov/rest/json/cves/2.0?keywordSearch={}",
        urlencoding(&params.q)
    );
    match reqwest::get(&url).await {
        Ok(resp) => match resp.json::<serde_json::Value>().await {
            Ok(json) => (StatusCode::OK, Json(json)).into_response(),
            Err(e) => (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({"error": format!("failed to parse NVD response: {e}")})),
            )
                .into_response(),
        },
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({"error": format!("NVD API request failed: {e}")})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/cve/mappings",
    tag = "cve",
    params(
        ("limit" = Option<i64>, Query, description = "Maximum number of rows"),
        ("offset" = Option<i64>, Query, description = "Offset for pagination"),
    ),
    responses(
        (status = 200, description = "List of CVE mappings"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn list_cve_mappings(
    State(state): State<Arc<Mutex<AppState>>>,
    Query(params): Query<ListParams>,
) -> impl IntoResponse {
    let repo = {
        let app = state.lock().await;
        app.cve_repo.clone()
    };
    let limit = params.limit.unwrap_or(50).min(200);
    let offset = params.offset.unwrap_or(0);
    match repo.list_all(limit, offset).await {
        Ok(rows) => (StatusCode::OK, Json(serde_json::json!(rows))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/cve/mappings",
    tag = "cve",
    request_body = CreateCveMappingParams,
    responses(
        (status = 201, description = "CVE mapping created"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn create_cve_mapping(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(req): Json<CreateCveMappingParams>,
) -> impl IntoResponse {
    let repo = {
        let app = state.lock().await;
        app.cve_repo.clone()
    };
    match repo
        .create(
            req.ioc_id,
            &req.cve_id,
            req.description.as_deref(),
            req.cvss_score,
            req.severity.as_deref(),
            req.affected_product.as_deref(),
        )
        .await
    {
        Ok(row) => (StatusCode::CREATED, Json(serde_json::json!(row))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    delete,
    path = "/cve/mappings/{id}",
    tag = "cve",
    params(
        ("id" = Uuid, Path, description = "Mapping ID to delete"),
    ),
    responses(
        (status = 200, description = "CVE mapping deleted"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn delete_cve_mapping(
    State(state): State<Arc<Mutex<AppState>>>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    let repo = {
        let app = state.lock().await;
        app.cve_repo.clone()
    };
    match repo.delete(id).await {
        Ok(_) => (
            StatusCode::OK,
            Json(serde_json::json!({"status": "deleted"})),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/cve/ioc/{ioc_id}",
    tag = "cve",
    params(
        ("ioc_id" = Uuid, Path, description = "IOC ID to list CVE mappings for"),
    ),
    responses(
        (status = 200, description = "CVE mappings for the given IOC"),
        (status = 500, description = "Internal server error"),
    ),
)]
async fn list_cve_by_ioc(
    State(state): State<Arc<Mutex<AppState>>>,
    Path(ioc_id): Path<Uuid>,
) -> impl IntoResponse {
    let repo = {
        let app = state.lock().await;
        app.cve_repo.clone()
    };
    match repo.list_by_ioc(ioc_id).await {
        Ok(rows) => (StatusCode::OK, Json(serde_json::json!(rows))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

fn urlencoding(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' | '~' => c.to_string(),
            ' ' => "+".to_string(),
            _ => format!("%{:02X}", c as u8),
        })
        .collect()
}
