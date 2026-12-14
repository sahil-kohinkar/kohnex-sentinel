use kohnex_common::AppError;
use kohnex_models::{Campaign, CreateCampaign};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct CampaignRepository {
    pool: PgPool,
}

impl CampaignRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, input: &CreateCampaign) -> Result<Campaign, AppError> {
        let campaign = sqlx::query_as::<_, Campaign>(
            r#"
            INSERT INTO campaigns (name, campaign_type, signature)
            VALUES ($1, $2, $3)
            RETURNING id, name, campaign_type, risk_score, entity_count,
                      first_detected, last_detected, is_active, signature, metadata
            "#,
        )
        .bind(&input.name)
        .bind(&input.campaign_type)
        .bind(
            input
                .signature
                .as_ref()
                .unwrap_or(&serde_json::Value::Object(Default::default())),
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(campaign)
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Campaign, AppError> {
        sqlx::query_as::<_, Campaign>(
            r#"
            SELECT id, name, campaign_type, risk_score, entity_count,
                   first_detected, last_detected, is_active, signature, metadata
            FROM campaigns WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Campaign {id} not found")))
    }

    pub async fn find_active(&self) -> Result<Vec<Campaign>, AppError> {
        let campaigns = sqlx::query_as::<_, Campaign>(
            r#"
            SELECT id, name, campaign_type, risk_score, entity_count,
                   first_detected, last_detected, is_active, signature, metadata
            FROM campaigns WHERE is_active = TRUE
            ORDER BY risk_score DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(campaigns)
    }

    pub async fn find_by_signature(
        &self,
        signature: &serde_json::Value,
    ) -> Result<Vec<Campaign>, AppError> {
        let campaigns = sqlx::query_as::<_, Campaign>(
            r#"
            SELECT id, name, campaign_type, risk_score, entity_count,
                   first_detected, last_detected, is_active, signature, metadata
            FROM campaigns WHERE signature @> $1
            "#,
        )
        .bind(signature)
        .fetch_all(&self.pool)
        .await?;
        Ok(campaigns)
    }

    pub async fn search(
        &self,
        q: &str,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Campaign>, AppError> {
        let pattern = format!("%{}%", q.replace('%', "\\%").replace('_', "\\_"));
        let campaigns = sqlx::query_as::<_, Campaign>(
            r#"
            SELECT id, name, campaign_type, risk_score, entity_count,
                   first_detected, last_detected, is_active, signature, metadata
            FROM campaigns
            WHERE name ILIKE $1
               OR campaign_type ILIKE $1
               OR (metadata->>'description' ILIKE $1)
            ORDER BY risk_score DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(&pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;
        Ok(campaigns)
    }

    pub async fn update_entity_count(&self, id: Uuid, count: i32) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE campaigns SET entity_count = $1, last_detected = NOW() WHERE id = $2
            "#,
        )
        .bind(count)
        .bind(id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
