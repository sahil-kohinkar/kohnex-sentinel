use async_nats::{Client, Message, Subscriber};
use futures_util::StreamExt;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct NatsSubscriber {
    client: Arc<Mutex<Client>>,
}

impl NatsSubscriber {
    pub fn new(client: Client) -> Self {
        Self {
            client: Arc::new(Mutex::new(client)),
        }
    }

    pub async fn subscribe(&self, subject: &str) -> Result<Subscriber, async_nats::SubscribeError> {
        let client = self.client.lock().await;
        client.subscribe(subject.to_string()).await
    }

    pub async fn queue_subscribe(
        &self,
        subject: &str,
        queue_group: &str,
    ) -> Result<Subscriber, async_nats::SubscribeError> {
        let client = self.client.lock().await;
        client
            .queue_subscribe(subject.to_string(), queue_group.to_string())
            .await
    }

    pub async fn listen<F, Fut>(
        &self,
        subject: &str,
        handler: F,
    ) -> Result<(), async_nats::SubscribeError>
    where
        F: Fn(Vec<u8>) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = ()> + Send,
    {
        let mut subscriber = self.subscribe(subject).await?;
        tokio::spawn(async move {
            while let Some(msg) = subscriber.next().await {
                let payload = msg.payload.to_vec();
                handler(payload).await;
            }
        });
        Ok(())
    }

    pub async fn listen_channel(
        &self,
        subject: &str,
    ) -> Result<mpsc::Receiver<Message>, async_nats::SubscribeError> {
        let mut subscriber = self.subscribe(subject).await?;
        let (tx, rx) = mpsc::channel(256);
        tokio::spawn(async move {
            while let Some(msg) = subscriber.next().await {
                let _ = tx.send(msg).await;
            }
        });
        Ok(rx)
    }
}
