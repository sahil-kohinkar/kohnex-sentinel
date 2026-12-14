use kohnex_common::AppError;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct DecisionRecord {
    pub id: Uuid,
    pub entity_id: Uuid,
    pub decision: String,
    pub confidence: f64,
    pub reason: String,
    pub quorum_data: serde_json::Value,
    pub evidence_ids: Vec<Uuid>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct EvidenceRecord {
    pub id: Uuid,
    pub entity_id: Uuid,
    pub source_layer: String,
    pub evidence_type: String,
    pub evidence_data: serde_json::Value,
    pub score: f64,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Clone)]
pub struct OracleRepository {
    pool: PgPool,
}

impl OracleRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn save_decision(
        &self,
        entity_id: Uuid,
        decision: &str,
        confidence: f64,
        reason: &str,
        quorum_data: &serde_json::Value,
        evidence_ids: &[Uuid],
    ) -> Result<DecisionRecord, AppError> {
        let record = sqlx::query_as::<_, DecisionRecord>(
            r#"
            INSERT INTO decisions (entity_id, decision, confidence, reason, quorum_data, evidence_ids)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id, entity_id, decision, confidence, reason, quorum_data, evidence_ids, created_at
            "#,
        )
        .bind(entity_id)
        .bind(decision)
        .bind(confidence)
        .bind(reason)
        .bind(quorum_data)
        .bind(evidence_ids)
        .fetch_one(&self.pool)
        .await?;
        Ok(record)
    }

    pub async fn get_decisions(
        &self,
        entity_id: Uuid,
        limit: i64,
    ) -> Result<Vec<DecisionRecord>, AppError> {
        let records = sqlx::query_as::<_, DecisionRecord>(
            r#"
            SELECT id, entity_id, decision, confidence, reason, quorum_data, evidence_ids, created_at
            FROM decisions WHERE entity_id = $1
            ORDER BY created_at DESC LIMIT $2
            "#,
        )
        .bind(entity_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(records)
    }

    pub async fn save_evidence(
        &self,
        entity_id: Uuid,
        source_layer: &str,
        evidence_type: &str,
        evidence_data: &serde_json::Value,
        score: f64,
    ) -> Result<EvidenceRecord, AppError> {
        let record = sqlx::query_as::<_, EvidenceRecord>(
            r#"
            INSERT INTO evidence (entity_id, source_layer, evidence_type, evidence_data, score)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, entity_id, source_layer, evidence_type, evidence_data, score, timestamp
            "#,
        )
        .bind(entity_id)
        .bind(source_layer)
        .bind(evidence_type)
        .bind(evidence_data)
        .bind(score)
        .fetch_one(&self.pool)
        .await?;
        Ok(record)
    }

    pub async fn get_evidence(
        &self,
        entity_id: Uuid,
        limit: i64,
    ) -> Result<Vec<EvidenceRecord>, AppError> {
        let records = sqlx::query_as::<_, EvidenceRecord>(
            r#"
            SELECT id, entity_id, source_layer, evidence_type, evidence_data, score, timestamp
            FROM evidence WHERE entity_id = $1
            ORDER BY timestamp DESC LIMIT $2
            "#,
        )
        .bind(entity_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(records)
    }

    pub async fn get_evidence_by_layer(
        &self,
        entity_id: Uuid,
        source_layer: &str,
        limit: i64,
    ) -> Result<Vec<EvidenceRecord>, AppError> {
        let records = sqlx::query_as::<_, EvidenceRecord>(
            r#"
            SELECT id, entity_id, source_layer, evidence_type, evidence_data, score, timestamp
            FROM evidence WHERE entity_id = $1 AND source_layer = $2
            ORDER BY timestamp DESC LIMIT $3
            "#,
        )
        .bind(entity_id)
        .bind(source_layer)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(records)
    }
}
