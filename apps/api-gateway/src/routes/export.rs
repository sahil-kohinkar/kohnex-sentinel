use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::state::AppState;

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new().route("/export/{resource}", get(export_csv))
}

#[utoipa::path(
    get,
    path = "/export/{resource}",
    tag = "export",
    params(
        ("resource" = String, Path, description = "Resource type to export: entities, iocs, campaigns, audit-logs"),
    ),
    responses(
        (status = 200, description = "CSV file download", content_type = "text/csv"),
        (status = 404, description = "Unknown resource type"),
    ),
)]
async fn export_csv(
    State(state): State<Arc<Mutex<AppState>>>,
    Path(resource): Path<String>,
) -> axum::response::Response {
    let (entity_repo, ioc_repo, campaign_repo, audit_repo) = {
        let app = state.lock().await;
        (
            app.entity_repo.clone(),
            app.ioc_repo.clone(),
            app.campaign_repo.clone(),
            app.audit_repo.clone(),
        )
    };

    let (csv, filename) = match resource.as_str() {
        "entities" => {
            let entities = entity_repo.list(10000, 0).await.unwrap_or_default();
            let mut csv =
                String::from("id,ip_address,risk_score,first_seen,last_seen,user_agent\n");
            for e in &entities {
                csv.push_str(&format!(
                    "{},{},{},{},{},{}\n",
                    e.id,
                    e.ip_address,
                    e.risk_score,
                    e.first_seen,
                    e.last_seen,
                    csv_escape(e.user_agent.as_deref().unwrap_or(""))
                ));
            }
            (csv, "entities.csv")
        }
        "iocs" => {
            let iocs = ioc_repo.list_active(10000, 0).await.unwrap_or_default();
            let mut csv = String::from("id,type,value,confidence,severity,source,description\n");
            for i in &iocs {
                csv.push_str(&format!(
                    "{},{},{},{},{},{},{}\n",
                    i.id,
                    i.indicator_type,
                    i.indicator_value,
                    i.confidence,
                    i.severity,
                    i.source,
                    csv_escape(i.description.as_deref().unwrap_or(""))
                ));
            }
            (csv, "iocs.csv")
        }
        "campaigns" => {
            let campaigns = campaign_repo.find_active().await.unwrap_or_default();
            let mut csv =
                String::from("id,name,type,risk_score,entity_count,first_detected,last_detected\n");
            for c in &campaigns {
                csv.push_str(&format!(
                    "{},{},{},{},{},{},{}\n",
                    c.id,
                    csv_escape(c.name.as_deref().unwrap_or("")),
                    csv_escape(c.campaign_type.as_deref().unwrap_or("")),
                    c.risk_score,
                    c.entity_count,
                    c.first_detected,
                    c.last_detected
                ));
            }
            (csv, "campaigns.csv")
        }
        "audit-logs" => {
            let logs = audit_repo.list_recent(10000).await.unwrap_or_default();
            let mut csv = String::from("id,entity_id,action,resource,ip_address,created_at\n");
            for log in &logs {
                csv.push_str(&format!(
                    "{},{},{},{},{},{}\n",
                    log.id,
                    log.entity_id.map(|u| u.to_string()).unwrap_or_default(),
                    csv_escape(&log.action),
                    csv_escape(&log.resource),
                    csv_escape(log.ip_address.as_deref().unwrap_or("")),
                    log.created_at
                ));
            }
            (csv, "audit-logs.csv")
        }
        _ => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({"error": "unknown resource type"})),
            )
                .into_response();
        }
    };

    (
        [
            (axum::http::header::CONTENT_TYPE, "text/csv".to_string()),
            (
                axum::http::header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{filename}\""),
            ),
        ],
        csv,
    )
        .into_response()
}
