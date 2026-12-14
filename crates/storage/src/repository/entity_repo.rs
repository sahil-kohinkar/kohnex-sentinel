use kohnex_common::AppError;
use kohnex_models::{CreateEntity, Entity};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct EntityRepository {
    pool: PgPool,
}

impl EntityRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn create(&self, input: &CreateEntity) -> Result<Entity, AppError> {
        let entity = sqlx::query_as::<_, Entity>(
            r#"
            INSERT INTO entities (ip_address, user_agent, request_pattern_hash, device_fingerprint, metadata)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, ip_address, user_agent, request_pattern_hash, device_fingerprint,
                      risk_score, first_seen, last_seen, metadata
            "#,
        )
        .bind(&input.ip_address)
        .bind(&input.user_agent)
        .bind(&input.request_pattern_hash)
        .bind(&input.device_fingerprint)
        .bind(input.metadata.as_ref().unwrap_or(&serde_json::Value::Object(Default::default())))
        .fetch_one(&self.pool)
        .await?;
        Ok(entity)
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Entity, AppError> {
        sqlx::query_as::<_, Entity>(
            r#"
            SELECT id, ip_address, user_agent, request_pattern_hash, device_fingerprint,
                   risk_score, first_seen, last_seen, metadata
            FROM entities WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Entity {id} not found")))
    }

    pub async fn find_by_ip(&self, ip: &str) -> Result<Option<Entity>, AppError> {
        let entity = sqlx::query_as::<_, Entity>(
            r#"
            SELECT id, ip_address, user_agent, request_pattern_hash, device_fingerprint,
                   risk_score, first_seen, last_seen, metadata
            FROM entities WHERE ip_address = $1
            "#,
        )
        .bind(ip)
        .fetch_optional(&self.pool)
        .await?;
        Ok(entity)
    }

    pub async fn update_risk_score(&self, id: Uuid, score: f64) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE entities SET risk_score = $1, last_seen = NOW()
            WHERE id = $2
            "#,
        )
        .bind(score)
        .bind(id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list(&self, limit: i64, offset: i64) -> Result<Vec<Entity>, AppError> {
        let entities = sqlx::query_as::<_, Entity>(
            r#"
            SELECT id, ip_address, user_agent, request_pattern_hash, device_fingerprint,
                   risk_score, first_seen, last_seen, metadata
            FROM entities ORDER BY risk_score DESC LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;
        Ok(entities)
    }

    pub async fn search(&self, q: &str, limit: i64, offset: i64) -> Result<Vec<Entity>, AppError> {
        let pattern = format!("%{}%", q.replace('%', "\\%").replace('_', "\\_"));
        let entities = sqlx::query_as::<_, Entity>(
            r#"
            SELECT id, ip_address, user_agent, request_pattern_hash, device_fingerprint,
                   risk_score, first_seen, last_seen, metadata
            FROM entities
            WHERE ip_address ILIKE $1
               OR user_agent ILIKE $1
               OR request_pattern_hash ILIKE $1
               OR device_fingerprint ILIKE $1
            ORDER BY risk_score DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(&pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;
        Ok(entities)
    }

    pub async fn update_metadata(
        &self,
        id: Uuid,
        metadata: &serde_json::Value,
    ) -> Result<(), AppError> {
        sqlx::query("UPDATE entities SET metadata = $1 WHERE id = $2")
            .bind(metadata)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn update_last_seen(&self, id: Uuid) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE entities SET last_seen = NOW() WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
