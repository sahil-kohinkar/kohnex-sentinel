use async_nats::Client;
use futures_util::StreamExt;
use kohnex_messaging::NatsTopics;
use kohnex_storage::repository::AuditLogRepository;
use std::sync::Arc;
use tokio::sync::Mutex;

pub async fn spawn_subscribers(
    nats_client: Client,
    audit_repo: Arc<Mutex<AuditLogRepository>>,
) {
    let subscriptions: Vec<(&str, &str)> = vec![
        (NatsTopics::THREAT_CREATED, "threat"),
        (NatsTopics::RISK_UPDATED, "risk"),
        (NatsTopics::CAMPAIGN_DETECTED, "campaign"),
        (NatsTopics::IDENTITY_ANALYZED, "identity"),
        (NatsTopics::DECISION_GENERATED, "decision"),
        (NatsTopics::EVIDENCE_CREATED, "evidence"),
    ];

    for (subject, label) in subscriptions {
        let client = nats_client.clone();
        let repo = audit_repo.clone();
        tokio::spawn(async move {
            let mut subscriber = match client.subscribe(subject.to_string()).await {
                Ok(s) => s,
                Err(e) => {
                    tracing::error!("Failed to subscribe to {subject}: {e}");
                    return;
                }
            };
            tracing::info!("Subscribed to {subject}");

            while let Some(msg) = subscriber.next().await {
                let len = msg.payload.len();
                tracing::info!("NATS event [{label}] on {subject}: {len} bytes");

                let preview = String::from_utf8_lossy(&msg.payload[..len.min(512)]);
                if let Ok(event) = serde_json::from_str::<serde_json::Value>(&preview) {
                    let action = format!("nats.{label}");
                    let entity_id = event
                        .get("entity_id")
                        .or_else(|| event.get("entity"))
                        .and_then(|v| v.as_str())
                        .and_then(|s| uuid::Uuid::parse_str(s).ok());

                    let repo = repo.lock().await;
                    let _ = repo
                        .log(&kohnex_storage::repository::CreateAuditLog {
                            entity_id,
                            action: &action,
                            resource: subject,
                            details: Some(event),
                            ip_address: None,
                            user_agent: None,
                            actor_type: "nats",
                            actor_id: Some(label),
                        })
                        .await;
                }
            }

            tracing::warn!("NATS subscriber for {subject} exited");
        });
    }

    tracing::info!("NATS subscribers spawned for 6 topics");
}
