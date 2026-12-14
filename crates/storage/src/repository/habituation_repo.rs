use kohnex_common::AppError;
use sqlx::PgPool;

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct HabituationRow {
    pub pattern_hash: String,
    pub first_seen: chrono::DateTime<chrono::Utc>,
    pub last_seen: chrono::DateTime<chrono::Utc>,
    pub occurrence_count: i64,
    pub suppression_score: f64,
    pub confidence: f64,
    pub risk_score: f64,
    pub metadata: serde_json::Value,
}

#[derive(Clone)]
pub struct HabituationRepository {
    pool: PgPool,
}

impl HabituationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn upsert_pattern(
        &self,
        pattern_hash: &str,
        risk_score: f64,
        occurrence_count: i64,
        metadata: &serde_json::Value,
    ) -> Result<HabituationRow, AppError> {
        let row = sqlx::query_as::<_, HabituationRow>(
            r#"
            INSERT INTO habituation_patterns (pattern_hash, first_seen, last_seen, occurrence_count,
                                              suppression_score, confidence, risk_score, metadata)
            VALUES ($1, NOW(), NOW(), $2, 0.0, 0.0, $3, $4)
            ON CONFLICT (pattern_hash) DO UPDATE SET
                last_seen = NOW(),
                occurrence_count = habituation_patterns.occurrence_count + $2,
                risk_score = $3,
                metadata = COALESCE($4, habituation_patterns.metadata)
            RETURNING pattern_hash, first_seen, last_seen, occurrence_count,
                      suppression_score, confidence, risk_score, metadata
            "#,
        )
        .bind(pattern_hash)
        .bind(occurrence_count)
        .bind(risk_score)
        .bind(metadata)
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn get_pattern(
        &self,
        pattern_hash: &str,
    ) -> Result<Option<HabituationRow>, AppError> {
        let row = sqlx::query_as::<_, HabituationRow>(
            r#"
            SELECT pattern_hash, first_seen, last_seen, occurrence_count,
                   suppression_score, confidence, risk_score, metadata
            FROM habituation_patterns
            WHERE pattern_hash = $1
            "#,
        )
        .bind(pattern_hash)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn update_suppression(
        &self,
        pattern_hash: &str,
        suppression_score: f64,
        confidence: f64,
    ) -> Result<HabituationRow, AppError> {
        let row = sqlx::query_as::<_, HabituationRow>(
            r#"
            UPDATE habituation_patterns
            SET suppression_score = $2,
                confidence = $3,
                last_seen = NOW()
            WHERE pattern_hash = $1
            RETURNING pattern_hash, first_seen, last_seen, occurrence_count,
                      suppression_score, confidence, risk_score, metadata
            "#,
        )
        .bind(pattern_hash)
        .bind(suppression_score)
        .bind(confidence)
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn get_high_suppression_patterns(
        &self,
        min_suppression: f64,
        limit: i64,
    ) -> Result<Vec<HabituationRow>, AppError> {
        let rows = sqlx::query_as::<_, HabituationRow>(
            r#"
            SELECT pattern_hash, first_seen, last_seen, occurrence_count,
                   suppression_score, confidence, risk_score, metadata
            FROM habituation_patterns
            WHERE suppression_score >= $1
            ORDER BY suppression_score DESC
            LIMIT $2
            "#,
        )
        .bind(min_suppression)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }
}
