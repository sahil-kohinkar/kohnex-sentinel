use sqlx::PgPool;
use uuid::Uuid;

use kohnex_common::AppError;

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct WaitlistRow {
    pub id: Uuid,
    pub email: String,
    pub company: Option<String>,
    pub role: Option<String>,
    pub interests: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub notified_at: Option<chrono::DateTime<chrono::Utc>>,
    pub source: Option<String>,
}

#[derive(Clone)]
pub struct WaitlistRepository {
    pool: PgPool,
}

impl WaitlistRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        email: &str,
        company: Option<&str>,
        role: Option<&str>,
        interests: &[String],
        source: &str,
    ) -> Result<Option<Uuid>, AppError> {
        let row = sqlx::query_as::<_, WaitlistRow>(
            r#"
            INSERT INTO waitlist (email, company, role, interests, source)
            VALUES (LOWER($1), $2, $3, $4, $5)
            ON CONFLICT (LOWER(email)) DO NOTHING
            RETURNING id, email, company, role, interests, created_at, notified_at, source
            "#,
        )
        .bind(email)
        .bind(company)
        .bind(role)
        .bind(interests)
        .bind(source)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(row.map(|r| r.id))
    }

    pub async fn find_by_email(&self, email: &str) -> Result<Option<WaitlistRow>, AppError> {
        sqlx::query_as::<_, WaitlistRow>(
            r#"
            SELECT id, email, company, role, interests, created_at, notified_at, source
            FROM waitlist
            WHERE LOWER(email) = LOWER($1)
            "#,
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<WaitlistRow, AppError> {
        sqlx::query_as::<_, WaitlistRow>(
            r#"
            SELECT id, email, company, role, interests, created_at, notified_at, source
            FROM waitlist
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|_| AppError::NotFound("waitlist entry not found".into()))
    }

    pub async fn mark_notified(&self, id: Uuid) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE waitlist SET notified_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query(
            r#"
            DELETE FROM waitlist WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound("waitlist entry not found".into()));
        }
        Ok(())
    }

    pub async fn count(&self) -> Result<i64, AppError> {
        sqlx::query_scalar::<_, i64>(
            r#"
            SELECT COUNT(*) FROM waitlist
            "#,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))
    }

    pub async fn list_recent(&self, limit: i64, offset: i64) -> Result<Vec<WaitlistRow>, AppError> {
        sqlx::query_as::<_, WaitlistRow>(
            r#"
            SELECT id, email, company, role, interests, created_at, notified_at, source
            FROM waitlist
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))
    }
}
