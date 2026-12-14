use kohnex_common::AppError;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct PredictionRecord {
    pub id: Uuid,
    pub entity_id: Uuid,
    pub predicted_attack: String,
    pub probability: f64,
    pub confidence: f64,
    pub time_horizon_secs: f64,
    pub prediction_data: serde_json::Value,
    pub was_accurate: Option<bool>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct RiskHistoryRecord {
    pub id: Uuid,
    pub entity_id: Uuid,
    pub risk_score: f64,
    pub confidence: f64,
    pub components: serde_json::Value,
    pub recorded_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Clone)]
pub struct TemporalRepository {
    pool: PgPool,
}

impl TemporalRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn save_prediction(
        &self,
        entity_id: Uuid,
        predicted_attack: &str,
        probability: f64,
        confidence: f64,
        time_horizon_secs: f64,
        data: &serde_json::Value,
    ) -> Result<PredictionRecord, AppError> {
        let record = sqlx::query_as::<_, PredictionRecord>(
            r#"
            INSERT INTO predictions (entity_id, predicted_attack, probability, confidence, time_horizon_secs, prediction_data)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id, entity_id, predicted_attack, probability, confidence,
                      time_horizon_secs, prediction_data, was_accurate, created_at
            "#,
        )
        .bind(entity_id)
        .bind(predicted_attack)
        .bind(probability)
        .bind(confidence)
        .bind(time_horizon_secs)
        .bind(data)
        .fetch_one(&self.pool)
        .await?;
        Ok(record)
    }

    pub async fn get_predictions(
        &self,
        entity_id: Uuid,
        limit: i64,
    ) -> Result<Vec<PredictionRecord>, AppError> {
        let records = sqlx::query_as::<_, PredictionRecord>(
            r#"
            SELECT id, entity_id, predicted_attack, probability, confidence,
                   time_horizon_secs, prediction_data, was_accurate, created_at
            FROM predictions WHERE entity_id = $1
            ORDER BY created_at DESC LIMIT $2
            "#,
        )
        .bind(entity_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(records)
    }

    pub async fn save_risk_history(
        &self,
        entity_id: Uuid,
        risk_score: f64,
        confidence: f64,
        components: &serde_json::Value,
    ) -> Result<RiskHistoryRecord, AppError> {
        let record = sqlx::query_as::<_, RiskHistoryRecord>(
            r#"
            INSERT INTO risk_history (entity_id, risk_score, confidence, components)
            VALUES ($1, $2, $3, $4)
            RETURNING id, entity_id, risk_score, confidence, components, recorded_at
            "#,
        )
        .bind(entity_id)
        .bind(risk_score)
        .bind(confidence)
        .bind(components)
        .fetch_one(&self.pool)
        .await?;
        Ok(record)
    }

    pub async fn get_risk_history(
        &self,
        entity_id: Uuid,
        limit: i64,
    ) -> Result<Vec<RiskHistoryRecord>, AppError> {
        let records = sqlx::query_as::<_, RiskHistoryRecord>(
            r#"
            SELECT id, entity_id, risk_score, confidence, components, recorded_at
            FROM risk_history WHERE entity_id = $1
            ORDER BY recorded_at DESC LIMIT $2
            "#,
        )
        .bind(entity_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(records)
    }
}
