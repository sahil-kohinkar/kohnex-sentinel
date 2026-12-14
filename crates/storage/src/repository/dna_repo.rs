use kohnex_common::AppError;
use kohnex_models::{CreateThreatDna, ThreatDna};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct ThreatDnaRepository {
    pool: PgPool,
}

impl ThreatDnaRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, input: &CreateThreatDna) -> Result<ThreatDna, AppError> {
        let dna = sqlx::query_as::<_, ThreatDna>(
            r#"
            INSERT INTO threat_dna (entity_id, fingerprint_hash, behavior_hash, request_pattern_hash,
                                     tls_fingerprint, ja3_hash, headers_hash, timing_signature)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING id, entity_id, fingerprint_hash, behavior_hash, request_pattern_hash,
                      tls_fingerprint, ja3_hash, headers_hash, timing_signature,
                      risk_score, created_at, updated_at
            "#,
        )
        .bind(input.entity_id)
        .bind(&input.fingerprint_hash)
        .bind(&input.behavior_hash)
        .bind(&input.request_pattern_hash)
        .bind(&input.tls_fingerprint)
        .bind(&input.ja3_hash)
        .bind(&input.headers_hash)
        .bind(&input.timing_signature)
        .fetch_one(&self.pool)
        .await?;
        Ok(dna)
    }

    pub async fn find_by_entity(&self, entity_id: Uuid) -> Result<Vec<ThreatDna>, AppError> {
        let records = sqlx::query_as::<_, ThreatDna>(
            r#"
            SELECT id, entity_id, fingerprint_hash, behavior_hash, request_pattern_hash,
                   tls_fingerprint, ja3_hash, headers_hash, timing_signature,
                   risk_score, created_at, updated_at
            FROM threat_dna WHERE entity_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(entity_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(records)
    }

    pub async fn find_by_fingerprint(&self, hash: &str) -> Result<Vec<ThreatDna>, AppError> {
        let records = sqlx::query_as::<_, ThreatDna>(
            r#"
            SELECT id, entity_id, fingerprint_hash, behavior_hash, request_pattern_hash,
                   tls_fingerprint, ja3_hash, headers_hash, timing_signature,
                   risk_score, created_at, updated_at
            FROM threat_dna WHERE fingerprint_hash = $1
            "#,
        )
        .bind(hash)
        .fetch_all(&self.pool)
        .await?;
        Ok(records)
    }

    pub async fn find_similar_by_behavior(
        &self,
        behavior_hash: &str,
        limit: i64,
    ) -> Result<Vec<ThreatDna>, AppError> {
        let records = sqlx::query_as::<_, ThreatDna>(
            r#"
            SELECT id, entity_id, fingerprint_hash, behavior_hash, request_pattern_hash,
                   tls_fingerprint, ja3_hash, headers_hash, timing_signature,
                   risk_score, created_at, updated_at
            FROM threat_dna WHERE behavior_hash = $1
            ORDER BY risk_score DESC
            LIMIT $2
            "#,
        )
        .bind(behavior_hash)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(records)
    }

    pub async fn update_risk_score(&self, id: Uuid, score: f64) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE threat_dna SET risk_score = $1, updated_at = NOW() WHERE id = $2
            "#,
        )
        .bind(score)
        .bind(id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
