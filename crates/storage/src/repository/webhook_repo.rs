use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct WebhookRow {
    pub id: Uuid,
    pub name: String,
    pub url: String,
    pub event_type: String,
    pub secret: Option<String>,
    pub enabled: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWebhook {
    pub name: String,
    pub url: String,
    pub event_type: Option<String>,
    pub secret: Option<String>,
}

#[derive(Debug, Clone)]
pub struct WebhookRepository {
    pool: PgPool,
}

impl WebhookRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, input: &CreateWebhook) -> Result<WebhookRow, sqlx::Error> {
        sqlx::query_as::<_, WebhookRow>(
            r#"
            INSERT INTO webhooks (name, url, event_type, secret)
            VALUES ($1, $2, $3, $4)
            RETURNING id, name, url, event_type, secret, enabled, created_at, updated_at
            "#,
        )
        .bind(&input.name)
        .bind(&input.url)
        .bind(input.event_type.as_deref().unwrap_or("all"))
        .bind(&input.secret)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn list_enabled(&self) -> Result<Vec<WebhookRow>, sqlx::Error> {
        sqlx::query_as::<_, WebhookRow>(
            r#"
            SELECT id, name, url, event_type, secret, enabled, created_at, updated_at
            FROM webhooks
            WHERE enabled = TRUE
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn list_all(&self) -> Result<Vec<WebhookRow>, sqlx::Error> {
        sqlx::query_as::<_, WebhookRow>(
            r#"
            SELECT id, name, url, event_type, secret, enabled, created_at, updated_at
            FROM webhooks
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<WebhookRow>, sqlx::Error> {
        sqlx::query_as::<_, WebhookRow>(
            r#"
            SELECT id, name, url, event_type, secret, enabled, created_at, updated_at
            FROM webhooks WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM webhooks WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn toggle(&self, id: Uuid, enabled: bool) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE webhooks SET enabled = $1, updated_at = NOW() WHERE id = $2")
            .bind(enabled)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
