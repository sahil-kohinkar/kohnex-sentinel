use kohnex_common::AppError;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct AssociationRow {
    pub pattern_id: Uuid,
    pub attack_type: String,
    pub frequency: i64,
    pub confidence: f64,
    pub association_strength: f64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub event_sequence: serde_json::Value,
}

#[derive(Clone)]
pub struct AssociationRepository {
    pool: PgPool,
}

impl AssociationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn insert_association(
        &self,
        pattern_id: Uuid,
        attack_type: &str,
        event_sequence: &serde_json::Value,
    ) -> Result<AssociationRow, AppError> {
        let row = sqlx::query_as::<_, AssociationRow>(
            r#"
            INSERT INTO association_memory (pattern_id, attack_type, frequency, confidence,
                                            association_strength, created_at, updated_at, event_sequence)
            VALUES ($1, $2, 1, 0.0, 0.0, NOW(), NOW(), $3)
            RETURNING pattern_id, attack_type, frequency, confidence,
                      association_strength, created_at, updated_at, event_sequence
            "#,
        )
        .bind(pattern_id)
        .bind(attack_type)
        .bind(event_sequence)
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn update_association(
        &self,
        pattern_id: Uuid,
        frequency: i64,
        confidence: f64,
        association_strength: f64,
    ) -> Result<AssociationRow, AppError> {
        let row = sqlx::query_as::<_, AssociationRow>(
            r#"
            UPDATE association_memory
            SET frequency = $2,
                confidence = $3,
                association_strength = $4,
                updated_at = NOW()
            WHERE pattern_id = $1
            RETURNING pattern_id, attack_type, frequency, confidence,
                      association_strength, created_at, updated_at, event_sequence
            "#,
        )
        .bind(pattern_id)
        .bind(frequency)
        .bind(confidence)
        .bind(association_strength)
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn find_by_sequence(
        &self,
        event_sequence: &serde_json::Value,
    ) -> Result<Vec<AssociationRow>, AppError> {
        let rows = sqlx::query_as::<_, AssociationRow>(
            r#"
            SELECT pattern_id, attack_type, frequency, confidence,
                   association_strength, created_at, updated_at, event_sequence
            FROM association_memory
            WHERE event_sequence @> $1
            ORDER BY association_strength DESC
            "#,
        )
        .bind(event_sequence)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn get_by_id(
        &self,
        pattern_id: Uuid,
    ) -> Result<Option<AssociationRow>, AppError> {
        let row = sqlx::query_as::<_, AssociationRow>(
            r#"
            SELECT pattern_id, attack_type, frequency, confidence,
                   association_strength, created_at, updated_at, event_sequence
            FROM association_memory WHERE pattern_id = $1
            "#,
        )
        .bind(pattern_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn get_by_attack_type(
        &self,
        attack_type: &str,
        limit: i64,
    ) -> Result<Vec<AssociationRow>, AppError> {
        let rows = sqlx::query_as::<_, AssociationRow>(
            r#"
            SELECT pattern_id, attack_type, frequency, confidence,
                   association_strength, created_at, updated_at, event_sequence
            FROM association_memory
            WHERE attack_type = $1
            ORDER BY association_strength DESC
            LIMIT $2
            "#,
        )
        .bind(attack_type)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }
}
