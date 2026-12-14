use std::time::Duration;

use kohnex_storage::repository::audit_repo::{AuditLogRepository, AuditLogRow};

const LOKI_URL: &str = "http://localhost:3100/loki/api/v1/push";

pub async fn run(repo: AuditLogRepository, loki_url: Option<String>) {
    let client = reqwest::Client::new();
    let url = loki_url.unwrap_or_else(|| LOKI_URL.to_string());
    let mut last_id: Option<uuid::Uuid> = None;

    let mut backoff: u64 = 1;
    loop {
        tokio::time::sleep(Duration::from_secs(backoff)).await;

        let rows = match fetch_new_rows(&repo, last_id).await {
            Ok(rows) => rows,
            Err(e) => {
                tracing::warn!(error = %e, "loki_shipper: failed to fetch audit rows");
                backoff = (backoff * 2).min(60);
                continue;
            }
        };

        if rows.is_empty() {
            backoff = 10;
            continue;
        }

        if let Err(e) = push_to_loki(&client, &url, &rows).await {
            tracing::warn!(error = %e, "loki_shipper: failed to push to Loki");
            backoff = (backoff * 2).min(60);
            continue;
        }

        if let Some(last) = rows.last() {
            last_id = Some(last.id);
        }

        backoff = 10;
        tracing::debug!(
            count = rows.len(),
            "loki_shipper: pushed audit logs to Loki"
        );
    }
}

async fn fetch_new_rows(
    repo: &AuditLogRepository,
    last_id: Option<uuid::Uuid>,
) -> Result<Vec<AuditLogRow>, String> {
    match last_id {
        Some(id) => repo.list_since(id).await.map_err(|e| e.to_string()),
        None => repo.list_recent(100).await.map_err(|e| e.to_string()),
    }
}

#[derive(serde::Serialize)]
struct LokiStream {
    stream: std::collections::HashMap<String, String>,
    values: Vec<[String; 2]>,
}

#[derive(serde::Serialize)]
struct LokiPayload {
    streams: Vec<LokiStream>,
}

fn format_for_loki(rows: &[AuditLogRow]) -> LokiPayload {
    let mut entries: Vec<[String; 2]> = Vec::with_capacity(rows.len());

    for row in rows {
        let ts_ns = row
            .created_at
            .timestamp_nanos_opt()
            .unwrap_or(0)
            .to_string();
        let details_json = row
            .details
            .as_ref()
            .map(|d| d.to_string())
            .unwrap_or_default();

        let log_line = serde_json::json!({
            "id": row.id,
            "action": row.action,
            "resource": row.resource,
            "entity_id": row.entity_id,
            "ip_address": row.ip_address,
            "actor_type": row.actor_type,
            "actor_id": row.actor_id,
            "details": details_json,
        })
        .to_string();

        entries.push([ts_ns, log_line]);
    }

    let mut labels = std::collections::HashMap::new();
    labels.insert("job".to_string(), "kohnex-api".to_string());
    labels.insert("service".to_string(), "api-gateway".to_string());

    LokiPayload {
        streams: vec![LokiStream {
            stream: labels,
            values: entries,
        }],
    }
}

async fn push_to_loki(
    client: &reqwest::Client,
    url: &str,
    rows: &[AuditLogRow],
) -> Result<(), String> {
    let payload = format_for_loki(rows);

    let resp = client
        .post(url)
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("request failed: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("Loki returned {status}: {body}"));
    }

    Ok(())
}
