use axum::{
    extract::{Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::state::AppState;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct SearchParams {
    q: String,
    limit: Option<i64>,
    offset: Option<i64>,
}

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct SearchResults {
    entities: Vec<serde_json::Value>,
    iocs: Vec<serde_json::Value>,
    campaigns: Vec<serde_json::Value>,
}

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new().route("/search", get(search))
}

#[utoipa::path(
    get,
    path = "/search",
    tag = "search",
    params(
        ("q" = String, Query, description = "Search query string"),
        ("limit" = Option<i64>, Query, description = "Max results per category"),
        ("offset" = Option<i64>, Query, description = "Pagination offset"),
    ),
    responses(
        (status = 200, description = "Search results across entities, IOCs, and campaigns", body = SearchResults),
        (status = 400, description = "Empty search query"),
    ),
)]
async fn search(
    State(state): State<Arc<Mutex<AppState>>>,
    Query(params): Query<SearchParams>,
) -> (StatusCode, Json<serde_json::Value>) {
    if params.q.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "search query is required"})),
        );
    }

    let limit = params.limit.unwrap_or(10).min(50);
    let offset = params.offset.unwrap_or(0);

    let (entity_repo, ioc_repo, campaign_repo) = {
        let app = state.lock().await;
        (
            app.entity_repo.clone(),
            app.ioc_repo.clone(),
            app.campaign_repo.clone(),
        )
    };

    let (entities, iocs, campaigns) = tokio::join!(
        search_entities(&entity_repo, &params.q, limit, offset),
        search_iocs(&ioc_repo, &params.q, limit, offset),
        search_campaigns(&campaign_repo, &params.q, limit, offset),
    );

    (
        StatusCode::OK,
        Json(serde_json::json!(SearchResults {
            entities: entities.unwrap_or_default(),
            iocs: iocs.unwrap_or_default(),
            campaigns: campaigns.unwrap_or_default(),
        })),
    )
}

async fn search_entities(
    repo: &kohnex_storage::repository::EntityRepository,
    q: &str,
    limit: i64,
    offset: i64,
) -> Result<Vec<serde_json::Value>, String> {
    repo.search(q, limit, offset)
        .await
        .map(|v| {
            v.into_iter()
                .map(|e| serde_json::to_value(e).unwrap_or_default())
                .collect()
        })
        .map_err(|e| format!("entity search: {e}"))
}

async fn search_iocs(
    repo: &kohnex_storage::repository::IocRepository,
    q: &str,
    limit: i64,
    offset: i64,
) -> Result<Vec<serde_json::Value>, String> {
    repo.search(q, limit, offset)
        .await
        .map(|v| {
            v.into_iter()
                .map(|e| serde_json::to_value(e).unwrap_or_default())
                .collect()
        })
        .map_err(|e| format!("ioc search: {e}"))
}

async fn search_campaigns(
    repo: &kohnex_storage::repository::CampaignRepository,
    q: &str,
    limit: i64,
    offset: i64,
) -> Result<Vec<serde_json::Value>, String> {
    repo.search(q, limit, offset)
        .await
        .map(|v| {
            v.into_iter()
                .map(|e| serde_json::to_value(e).unwrap_or_default())
                .collect()
        })
        .map_err(|e| format!("campaign search: {e}"))
}
