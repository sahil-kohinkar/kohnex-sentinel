use kohnex_common::AppError;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct RiskScoreRecord {
    pub id: Uuid,
    pub entity_id: Uuid,
    pub risk_score: f64,
    pub confidence: f64,
    pub identity_contribution: f64,
    pub graph_contribution: f64,
    pub memory_contribution: f64,
    pub prediction_contribution: f64,
    pub factors: serde_json::Value,
    pub recommendation: String,
    pub calculated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Clone)]
pub struct ProbabilityRepository {
    pool: PgPool,
}

impl ProbabilityRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn save_risk_score(
        &self,
        entity_id: Uuid,
        risk_score: f64,
        confidence: f64,
        identity_contribution: f64,
        graph_contribution: f64,
        memory_contribution: f64,
        prediction_contribution: f64,
        factors: &serde_json::Value,
        recommendation: &str,
    ) -> Result<RiskScoreRecord, AppError> {
        let record = sqlx::query_as::<_, RiskScoreRecord>(
            r#"
            INSERT INTO risk_scores (entity_id, risk_score, confidence, identity_contribution,
                                     graph_contribution, memory_contribution, prediction_contribution,
                                     factors, recommendation)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING id, entity_id, risk_score, confidence, identity_contribution,
                      graph_contribution, memory_contribution, prediction_contribution,
                      factors, recommendation, calculated_at
            "#,
        )
        .bind(entity_id)
        .bind(risk_score)
        .bind(confidence)
        .bind(identity_contribution)
        .bind(graph_contribution)
        .bind(memory_contribution)
        .bind(prediction_contribution)
        .bind(factors)
        .bind(recommendation)
        .fetch_one(&self.pool)
        .await?;
        Ok(record)
    }

    pub async fn get_risk_scores(
        &self,
        entity_id: Uuid,
        limit: i64,
    ) -> Result<Vec<RiskScoreRecord>, AppError> {
        let records = sqlx::query_as::<_, RiskScoreRecord>(
            r#"
            SELECT id, entity_id, risk_score, confidence, identity_contribution,
                   graph_contribution, memory_contribution, prediction_contribution,
                   factors, recommendation, calculated_at
            FROM risk_scores WHERE entity_id = $1
            ORDER BY calculated_at DESC LIMIT $2
            "#,
        )
        .bind(entity_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(records)
    }

    pub async fn get_latest_risk_score(
        &self,
        entity_id: Uuid,
    ) -> Result<Option<RiskScoreRecord>, AppError> {
        let record = sqlx::query_as::<_, RiskScoreRecord>(
            r#"
            SELECT id, entity_id, risk_score, confidence, identity_contribution,
                   graph_contribution, memory_contribution, prediction_contribution,
                   factors, recommendation, calculated_at
            FROM risk_scores WHERE entity_id = $1
            ORDER BY calculated_at DESC LIMIT 1
            "#,
        )
        .bind(entity_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(record)
    }

    pub async fn get_high_risk_entities(
        &self,
        min_risk: f64,
        limit: i64,
    ) -> Result<Vec<RiskScoreRecord>, AppError> {
        let records = sqlx::query_as::<_, RiskScoreRecord>(
            r#"
            SELECT DISTINCT ON (entity_id) id, entity_id, risk_score, confidence, identity_contribution,
                   graph_contribution, memory_contribution, prediction_contribution,
                   factors, recommendation, calculated_at
            FROM risk_scores
            WHERE risk_score >= $1
            ORDER BY entity_id, calculated_at DESC
            LIMIT $2
            "#,
        )
        .bind(min_risk)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(records)
    }
}
