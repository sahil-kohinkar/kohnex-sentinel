use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct LlmPromptLogRow {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub prompt_hash: String,
    pub prompt_preview: Option<String>,
    pub risk_score: f64,
    pub decision: String,
    pub confidence: f64,
    pub findings: Option<serde_json::Value>,
    pub latency_ms: i32,
    pub model: Option<String>,
    pub token_count: Option<i32>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug)]
pub struct CreateLlmPromptLog {
    pub user_id: Option<Uuid>,
    pub prompt_hash: String,
    pub prompt_preview: Option<String>,
    pub risk_score: f64,
    pub decision: String,
    pub confidence: f64,
    pub findings: Option<serde_json::Value>,
    pub latency_ms: i32,
    pub model: Option<String>,
    pub token_count: Option<i32>,
}

#[derive(Debug, Clone)]
pub struct LlmPromptRepository {
    pool: PgPool,
}

impl LlmPromptRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn log(&self, entry: &CreateLlmPromptLog) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO llm_prompt_logs (user_id, prompt_hash, prompt_preview, risk_score, decision, confidence, findings, latency_ms, model, token_count)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            "#,
        )
        .bind(entry.user_id)
        .bind(&entry.prompt_hash)
        .bind(&entry.prompt_preview)
        .bind(entry.risk_score)
        .bind(&entry.decision)
        .bind(entry.confidence)
        .bind(&entry.findings)
        .bind(entry.latency_ms)
        .bind(&entry.model)
        .bind(entry.token_count)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list_recent(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<LlmPromptLogRow>, sqlx::Error> {
        let rows = sqlx::query_as::<_, LlmPromptLogRow>(
            r#"
            SELECT id, user_id, prompt_hash, prompt_preview, risk_score, decision, confidence, findings, latency_ms, model, token_count, created_at
            FROM llm_prompt_logs
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn count_total(&self) -> Result<i64, sqlx::Error> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) as count FROM llm_prompt_logs")
            .fetch_one(&self.pool)
            .await?;
        Ok(count.0)
    }

    pub async fn stats(&self) -> Result<LlmPromptStats, sqlx::Error> {
        let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM llm_prompt_logs")
            .fetch_one(&self.pool)
            .await?;
        let blocked: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM llm_prompt_logs WHERE decision = 'block'")
                .fetch_one(&self.pool)
                .await?;
        let escalated: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM llm_prompt_logs WHERE decision = 'escalate'")
                .fetch_one(&self.pool)
                .await?;
        let high_risk: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM llm_prompt_logs WHERE risk_score >= 0.7")
                .fetch_one(&self.pool)
                .await?;
        Ok(LlmPromptStats {
            total: total.0,
            blocked: blocked.0,
            escalated: escalated.0,
            high_risk: high_risk.0,
        })
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LlmPromptStats {
    pub total: i64,
    pub blocked: i64,
    pub escalated: i64,
    pub high_risk: i64,
}
