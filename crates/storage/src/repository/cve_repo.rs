use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize, utoipa::ToSchema)]
pub struct CveMappingRow {
    pub id: Uuid,
    pub ioc_id: Option<Uuid>,
    pub cve_id: String,
    pub description: Option<String>,
    pub cvss_score: Option<f64>,
    pub severity: Option<String>,
    pub affected_product: Option<String>,
    pub vector_string: Option<String>,
    pub matched_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone)]
pub struct CveRepository {
    pool: PgPool,
}

impl CveRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        ioc_id: Option<Uuid>,
        cve_id: &str,
        description: Option<&str>,
        cvss_score: Option<f64>,
        severity: Option<&str>,
        affected_product: Option<&str>,
    ) -> Result<CveMappingRow, sqlx::Error> {
        let row = sqlx::query_as::<_, CveMappingRow>(
            r#"
            INSERT INTO cve_mappings (ioc_id, cve_id, description, cvss_score, severity, affected_product)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (ioc_id, cve_id) DO UPDATE SET
                description = EXCLUDED.description,
                cvss_score = EXCLUDED.cvss_score,
                severity = EXCLUDED.severity,
                affected_product = EXCLUDED.affected_product
            RETURNING *
            "#,
        )
        .bind(ioc_id)
        .bind(cve_id)
        .bind(description)
        .bind(cvss_score)
        .bind(severity)
        .bind(affected_product)
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn list_by_ioc(&self, ioc_id: Uuid) -> Result<Vec<CveMappingRow>, sqlx::Error> {
        sqlx::query_as::<_, CveMappingRow>(
            r#"
            SELECT id, ioc_id, cve_id, description, cvss_score, severity, affected_product, vector_string, matched_at
            FROM cve_mappings WHERE ioc_id = $1 ORDER BY matched_at DESC
            "#,
        )
        .bind(ioc_id)
        .fetch_all(&self.pool)
        .await
    }

    pub async fn list_all(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<CveMappingRow>, sqlx::Error> {
        sqlx::query_as::<_, CveMappingRow>(
            r#"
            SELECT id, ioc_id, cve_id, description, cvss_score, severity, affected_product, vector_string, matched_at
            FROM cve_mappings ORDER BY matched_at DESC LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM cve_mappings WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
