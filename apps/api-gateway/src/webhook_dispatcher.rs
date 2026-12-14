use futures_util::StreamExt;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::state::AppState;

pub async fn spawn(state: Arc<Mutex<AppState>>) {
    let nats_client = {
        let app = state.lock().await;
        app.nats_client.clone()
    };
    let webhook_timeout = {
        let app = state.lock().await;
        app.config.webhook_timeout_secs
    };

    let state_clone = state.clone();
    tokio::spawn(async move {
        let mut subscriber = match nats_client.subscribe("oracle.decisions".to_string()).await {
            Ok(s) => s,
            Err(e) => {
                tracing::error!(error = %e, "Failed to subscribe to oracle.decisions for webhook dispatcher");
                return;
            }
        };

        tracing::info!("Webhook dispatcher listening on oracle.decisions");

        while let Some(msg) = subscriber.next().await {
            let payload: serde_json::Value = match serde_json::from_slice(&msg.payload) {
                Ok(v) => v,
                Err(_) => continue,
            };

            let decision = payload
                .get("decision")
                .and_then(|d| d.as_str())
                .unwrap_or("");
            let entity_id = payload
                .get("entity_id")
                .and_then(|d| d.as_str())
                .unwrap_or("");
            let confidence = payload
                .get("confidence")
                .and_then(|d| d.as_f64())
                .unwrap_or(0.0);
            let reasoning = payload
                .get("reasoning")
                .and_then(|d| d.as_str())
                .unwrap_or("");

            let trigger_decision = matches!(decision, "block" | "escalate");

            let webhooks = {
                let app = state_clone.lock().await;
                match app.webhook_repo.list_enabled().await {
                    Ok(list) => list,
                    Err(e) => {
                        tracing::warn!(error = %e, "Failed to list webhooks");
                        continue;
                    }
                }
            };

            if !trigger_decision || webhooks.is_empty() {
                continue;
            }

            let body = serde_json::json!({
                "event": "decision_generated",
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "entity_id": entity_id,
                "decision": decision,
                "confidence": confidence,
                "reasoning": reasoning,
                "risk_scores": payload.get("risk_scores"),
            });

            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(webhook_timeout))
                .build();

            let client = match client {
                Ok(c) => c,
                Err(_) => continue,
            };

            for wh in &webhooks {
                let event_matches = wh.event_type == "all" || wh.event_type == "decision_generated";
                if !event_matches {
                    continue;
                }

                let mut req = client.post(&wh.url).json(&body);
                if let Some(ref secret) = wh.secret {
                    req = req.header("X-Webhook-Secret", secret);
                }

                match req.send().await {
                    Ok(resp) => {
                        let status = resp.status();
                        if status.is_success() {
                            tracing::info!(name = %wh.name, status = %status, "Webhook delivered");
                        } else {
                            tracing::warn!(name = %wh.name, status = %status, "Webhook returned error");
                        }
                    }
                    Err(e) => {
                        tracing::warn!(name = %wh.name, error = %e, "Webhook delivery failed");
                    }
                }
            }
        }
    });
}
