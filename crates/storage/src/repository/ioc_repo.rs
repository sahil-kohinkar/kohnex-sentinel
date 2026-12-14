use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ThreatIntelIocRow {
    pub id: Uuid,
    pub indicator_type: String,
    pub indicator_value: String,
    pub confidence: f64,
    pub severity: String,
    pub source: String,
    pub description: Option<String>,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub tags: Option<Vec<String>>,
    pub active: bool,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ThreatIntelMatchRow {
    pub id: Uuid,
    pub ioc_id: Uuid,
    pub entity_id: Option<Uuid>,
    pub match_type: String,
    pub match_value: String,
    pub context: Option<serde_json::Value>,
    pub matched_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct CreateIoc {
    pub indicator_type: String,
    pub indicator_value: String,
    pub confidence: Option<f64>,
    pub severity: Option<String>,
    pub source: Option<String>,
    pub description: Option<String>,
    pub tags: Option<Vec<String>>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct IocRepository {
    pool: PgPool,
}

impl IocRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn upsert(&self, ioc: &CreateIoc) -> Result<ThreatIntelIocRow, sqlx::Error> {
        let row = sqlx::query_as::<_, ThreatIntelIocRow>(
            r#"
            INSERT INTO threat_intel_iocs (indicator_type, indicator_value, confidence, severity, source, description, tags, expires_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            ON CONFLICT (indicator_type, indicator_value)
            DO UPDATE SET
                last_seen = NOW(),
                confidence = EXCLUDED.confidence,
                severity = EXCLUDED.severity,
                description = COALESCE(EXCLUDED.description, threat_intel_iocs.description),
                tags = (
                    SELECT array_agg(DISTINCT t)
                    FROM unnest(threat_intel_iocs.tags || EXCLUDED.tags) AS t
                ),
                active = TRUE
            RETURNING *
            "#,
        )
        .bind(&ioc.indicator_type)
        .bind(&ioc.indicator_value)
        .bind(ioc.confidence.unwrap_or(0.5))
        .bind(&ioc.severity.as_deref().unwrap_or("medium"))
        .bind(&ioc.source.as_deref().unwrap_or("manual"))
        .bind(&ioc.description)
        .bind(&ioc.tags)
        .bind(ioc.expires_at)
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn bulk_upsert(
        &self,
        iocs: &[CreateIoc],
    ) -> Result<Vec<ThreatIntelIocRow>, sqlx::Error> {
        let mut rows = Vec::with_capacity(iocs.len());
        for ioc in iocs {
            rows.push(self.upsert(ioc).await?);
        }
        Ok(rows)
    }

    pub async fn lookup(
        &self,
        indicator_type: &str,
        indicator_value: &str,
    ) -> Result<Option<ThreatIntelIocRow>, sqlx::Error> {
        let row = sqlx::query_as::<_, ThreatIntelIocRow>(
            r#"
            SELECT id, indicator_type, indicator_value, confidence, severity, source, description,
                   first_seen, last_seen, expires_at, tags, active
            FROM threat_intel_iocs
            WHERE indicator_type = $1 AND indicator_value = $2 AND active = TRUE
            AND (expires_at IS NULL OR expires_at > NOW())
            "#,
        )
        .bind(indicator_type)
        .bind(indicator_value)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn lookup_by_entity_ip(
        &self,
        ip_address: &str,
    ) -> Result<Vec<ThreatIntelIocRow>, sqlx::Error> {
        sqlx::query_as::<_, ThreatIntelIocRow>(
            r#"
            SELECT id, indicator_type, indicator_value, confidence, severity, source, description,
                   first_seen, last_seen, expires_at, tags, active
            FROM threat_intel_iocs
            WHERE indicator_type IN ('ip', 'ipv4', 'ipv6') AND indicator_value = $1 AND active = TRUE
            AND (expires_at IS NULL OR expires_at > NOW())
            "#,
        )
        .bind(ip_address)
        .fetch_all(&self.pool)
        .await
    }

    pub async fn list_active(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<ThreatIntelIocRow>, sqlx::Error> {
        sqlx::query_as::<_, ThreatIntelIocRow>(
            r#"
            SELECT id, indicator_type, indicator_value, confidence, severity, source, description,
                   first_seen, last_seen, expires_at, tags, active
            FROM threat_intel_iocs
            WHERE active = TRUE AND (expires_at IS NULL OR expires_at > NOW())
            ORDER BY last_seen DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
    }

    pub async fn deactivate(&self, id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE threat_intel_iocs SET active = FALSE WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn log_match(
        &self,
        ioc_id: Uuid,
        entity_id: Option<Uuid>,
        match_type: &str,
        match_value: &str,
        context: Option<serde_json::Value>,
    ) -> Result<ThreatIntelMatchRow, sqlx::Error> {
        let row = sqlx::query_as::<_, ThreatIntelMatchRow>(
            r#"
            INSERT INTO threat_intel_matches (ioc_id, entity_id, match_type, match_value, context)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING *
            "#,
        )
        .bind(ioc_id)
        .bind(entity_id)
        .bind(match_type)
        .bind(match_value)
        .bind(context)
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn search(
        &self,
        q: &str,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<ThreatIntelIocRow>, sqlx::Error> {
        let pattern = format!("%{}%", q.replace('%', "\\%").replace('_', "\\_"));
        sqlx::query_as::<_, ThreatIntelIocRow>(
            r#"
            SELECT id, indicator_type, indicator_value, confidence, severity, source, description,
                   first_seen, last_seen, expires_at, tags, active
            FROM threat_intel_iocs
            WHERE active = TRUE
              AND (expires_at IS NULL OR expires_at > NOW())
              AND (indicator_value ILIKE $1
                   OR description ILIKE $1
                   OR source ILIKE $1)
            ORDER BY last_seen DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(&pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
    }

    pub async fn recent_matches(
        &self,
        limit: i64,
    ) -> Result<Vec<ThreatIntelMatchRow>, sqlx::Error> {
        sqlx::query_as::<_, ThreatIntelMatchRow>(
            r#"
            SELECT id, ioc_id, entity_id, match_type, match_value, context, matched_at
            FROM threat_intel_matches
            ORDER BY matched_at DESC
            LIMIT $1
            "#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await
    }
}
