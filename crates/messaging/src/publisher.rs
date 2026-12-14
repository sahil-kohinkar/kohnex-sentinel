use async_nats::Client;
use tracing::instrument;

#[derive(Clone)]
pub struct NatsPublisher {
    client: Client,
}

impl NatsPublisher {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    pub async fn publish(
        &self,
        subject: &str,
        payload: Vec<u8>,
    ) -> Result<(), async_nats::PublishError> {
        let len = payload.len();
        self.client
            .publish(subject.to_string(), payload.into())
            .await?;
        tracing::debug!("Published to {subject}: {len} bytes");
        Ok(())
    }

    #[instrument(skip(self, data))]
    pub async fn publish_json<T: serde::Serialize>(
        &self,
        subject: &str,
        data: &T,
    ) -> Result<(), String> {
        let payload = serde_json::to_vec(data).map_err(|e| format!("Serialization error: {e}"))?;
        self.publish(subject, payload)
            .await
            .map_err(|e| format!("NATS publish error: {e}"))
    }
}
