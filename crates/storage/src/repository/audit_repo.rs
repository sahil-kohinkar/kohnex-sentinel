use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AuditLogRepository {
    pool: PgPool,
}

#[derive(Debug)]
pub struct CreateAuditLog<'a> {
    pub entity_id: Option<Uuid>,
    pub action: &'a str,
    pub resource: &'a str,
    pub details: Option<serde_json::Value>,
    pub ip_address: Option<&'a str>,
    pub user_agent: Option<&'a str>,
    pub actor_type: &'a str,
    pub actor_id: Option<&'a str>,
}

impl AuditLogRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn log(&self, entry: &CreateAuditLog<'_>) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO audit_logs (entity_id, action, resource, details, ip_address, user_agent, actor_type, actor_id)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
        )
        .bind(entry.entity_id)
        .bind(entry.action)
        .bind(entry.resource)
        .bind(entry.details.clone())
        .bind(entry.ip_address)
        .bind(entry.user_agent)
        .bind(entry.actor_type)
        .bind(entry.actor_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list_by_entity(
        &self,
        entity_id: Uuid,
        limit: i64,
    ) -> Result<Vec<AuditLogRow>, sqlx::Error> {
        let rows = sqlx::query_as::<_, AuditLogRow>(
            r#"
            SELECT id, entity_id, action, resource, details, ip_address, user_agent, actor_type, actor_id, created_at
            FROM audit_logs
            WHERE entity_id = $1
            ORDER BY created_at DESC
            LIMIT $2
            "#,
        )
        .bind(entity_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn list_since(&self, after_id: Uuid) -> Result<Vec<AuditLogRow>, sqlx::Error> {
        let rows = sqlx::query_as::<_, AuditLogRow>(
            r#"
            SELECT id, entity_id, action, resource, details, ip_address, user_agent, actor_type, actor_id, created_at
            FROM audit_logs
            WHERE created_at > (SELECT created_at FROM audit_logs WHERE id = $1)
            ORDER BY created_at ASC
            LIMIT 100
            "#,
        )
        .bind(after_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn list_recent(&self, limit: i64) -> Result<Vec<AuditLogRow>, sqlx::Error> {
        let rows = sqlx::query_as::<_, AuditLogRow>(
            r#"
            SELECT id, entity_id, action, resource, details, ip_address, user_agent, actor_type, actor_id, created_at
            FROM audit_logs
            ORDER BY created_at DESC
            LIMIT $1
            "#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn list_paginated(
        &self,
        limit: i64,
        offset: i64,
        action_filter: Option<&str>,
    ) -> Result<Vec<AuditLogRow>, sqlx::Error> {
        let rows = match action_filter {
            Some(action) => {
                sqlx::query_as::<_, AuditLogRow>(
                    r#"
                    SELECT id, entity_id, action, resource, details, ip_address, user_agent, actor_type, actor_id, created_at
                    FROM audit_logs
                    WHERE action ILIKE $3
                    ORDER BY created_at DESC
                    LIMIT $1 OFFSET $2
                    "#,
                )
                .bind(limit)
                .bind(offset)
                .bind(format!("%{}%", action))
                .fetch_all(&self.pool)
                .await?
            }
            None => {
                sqlx::query_as::<_, AuditLogRow>(
                    r#"
                    SELECT id, entity_id, action, resource, details, ip_address, user_agent, actor_type, actor_id, created_at
                    FROM audit_logs
                    ORDER BY created_at DESC
                    LIMIT $1 OFFSET $2
                    "#,
                )
                .bind(limit)
                .bind(offset)
                .fetch_all(&self.pool)
                .await?
            }
        };
        Ok(rows)
    }

    pub async fn count_total(&self, action_filter: Option<&str>) -> Result<i64, sqlx::Error> {
        let count: (i64,) = match action_filter {
            Some(action) => {
                sqlx::query_as(
                    r#"
                    SELECT COUNT(*) as count FROM audit_logs WHERE action ILIKE $1
                    "#,
                )
                .bind(format!("%{}%", action))
                .fetch_one(&self.pool)
                .await?
            }
            None => {
                sqlx::query_as(
                    r#"
                    SELECT COUNT(*) as count FROM audit_logs
                    "#,
                )
                .fetch_one(&self.pool)
                .await?
            }
        };
        Ok(count.0)
    }
}

#[derive(Debug, serde::Serialize, sqlx::FromRow)]
pub struct AuditLogRow {
    pub id: Uuid,
    pub entity_id: Option<Uuid>,
    pub action: String,
    pub resource: String,
    pub details: Option<serde_json::Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub actor_type: String,
    pub actor_id: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}
