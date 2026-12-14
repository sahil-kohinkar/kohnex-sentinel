use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use axum::{
    extract::{Query, State},
    response::sse::{Event, Sse},
    routing::get,
    Router,
};
use futures_util::StreamExt;
use kohnex_messaging::NatsTopics;
use serde::Deserialize;
use tokio::sync::Mutex;
use tokio_stream::wrappers::ReceiverStream;
use tokio_stream::Stream;

use crate::state::AppState;

#[derive(Deserialize)]
pub struct EventsQuery {
    api_key: Option<String>,
}

pub fn routes() -> Router<Arc<Mutex<AppState>>> {
    Router::new()
        .route("/events", get(stream_events))
        .route("/events/health", get(|| async { "ok" }))
}

async fn stream_events(
    State(state): State<Arc<Mutex<AppState>>>,
    Query(query): Query<EventsQuery>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let config = {
        let app = state.lock().await;
        app.config.clone()
    };
    let valid_key = match (&query.api_key, &config.api_key) {
        (Some(k), Some(expected)) => k == expected,
        _ => false,
    };

    let nats_client = {
        let app = state.lock().await;
        app.nats_client.clone()
    };
    drop(state);

    let (tx, rx) = tokio::sync::mpsc::channel::<String>(256);

    if !valid_key {
        let tx_clone = tx.clone();
        tokio::spawn(async move {
            let _ = tx_clone
                .send(r#"{"subject":"error","data":{"error":"invalid api_key"},"raw":"","timestamp":""}"#.into())
                .await;
        });
    } else {
        let topics = vec![
            NatsTopics::THREAT_CREATED,
            NatsTopics::RISK_UPDATED,
            NatsTopics::CAMPAIGN_DETECTED,
            NatsTopics::DECISION_GENERATED,
            NatsTopics::EVIDENCE_CREATED,
            NatsTopics::IDENTITY_ANALYZED,
        ];

        for subject in topics {
            let client = nats_client.clone();
            let sender = tx.clone();
            let subj = subject.to_string();
            tokio::spawn(async move {
                let mut subscriber = match client.subscribe(subj.clone()).await {
                    Ok(s) => s,
                    Err(e) => {
                        tracing::error!("SSE: failed to subscribe to {subj}: {e}");
                        return;
                    }
                };
                while let Some(msg) = subscriber.next().await {
                    let payload = String::from_utf8_lossy(&msg.payload).to_string();
                    let event_data = serde_json::json!({
                        "subject": msg.subject,
                        "data": serde_json::from_str::<serde_json::Value>(&payload).ok(),
                        "raw": payload,
                        "timestamp": chrono::Utc::now().to_rfc3339(),
                    });
                    if sender.send(event_data.to_string()).await.is_err() {
                        break;
                    }
                }
            });
        }
    }

    let stream = ReceiverStream::new(rx).map(|data| {
        Ok(Event::default()
            .event("nats")
            .data(data))
    });

    Sse::new(stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    )
}
