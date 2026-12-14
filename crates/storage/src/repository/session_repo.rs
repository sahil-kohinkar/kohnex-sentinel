use kohnex_common::AppError;
use kohnex_models::{CreateSession, Session};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct SessionRepository {
    pool: PgPool,
}

impl SessionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, input: &CreateSession) -> Result<Session, AppError> {
        let session = sqlx::query_as::<_, Session>(
            r#"
            INSERT INTO sessions (entity_id, ip_address, user_agent)
            VALUES ($1, $2, $3)
            RETURNING id, entity_id, session_token, ip_address, user_agent,
                      started_at, last_activity, is_active, metadata
            "#,
        )
        .bind(input.entity_id)
        .bind(&input.ip_address)
        .bind(&input.user_agent)
        .fetch_one(&self.pool)
        .await?;
        Ok(session)
    }

    pub async fn find_active_by_entity(&self, entity_id: Uuid) -> Result<Vec<Session>, AppError> {
        let sessions = sqlx::query_as::<_, Session>(
            r#"
            SELECT id, entity_id, session_token, ip_address, user_agent,
                   started_at, last_activity, is_active, metadata
            FROM sessions WHERE entity_id = $1 AND is_active = TRUE
            ORDER BY last_activity DESC
            "#,
        )
        .bind(entity_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(sessions)
    }

    pub async fn update_activity(&self, id: Uuid) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE sessions SET last_activity = NOW() WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
