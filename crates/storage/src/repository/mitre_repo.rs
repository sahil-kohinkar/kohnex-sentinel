use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct MitreTtpRow {
    pub id: Uuid,
    pub tactic: String,
    pub technique_name: String,
    pub technique_id: String,
    pub description: String,
    pub url: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct MitreMappingRow {
    pub id: Uuid,
    pub mitre_id: Uuid,
    pub entity_id: Option<Uuid>,
    pub campaign_id: Option<Uuid>,
    pub confidence: f64,
    pub source: String,
    pub mapped_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct MitreMappingWithTtp {
    pub id: Uuid,
    pub mitre_id: Uuid,
    pub entity_id: Option<Uuid>,
    pub campaign_id: Option<Uuid>,
    pub confidence: f64,
    pub source: String,
    pub mapped_at: chrono::DateTime<chrono::Utc>,
    pub tactic: String,
    pub technique_name: String,
    pub technique_id: String,
}

#[derive(Debug, Clone)]
pub struct MitreRepository {
    pool: PgPool,
}

impl MitreRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn list_ttps(&self) -> Result<Vec<MitreTtpRow>, sqlx::Error> {
        sqlx::query_as::<_, MitreTtpRow>(
            r#"
            SELECT id, tactic, technique_name, technique_id, description, url, created_at
            FROM mitre_attack_ttps
            ORDER BY tactic, technique_name
            "#,
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn create_mapping(
        &self,
        mitre_id: Uuid,
        entity_id: Option<Uuid>,
        campaign_id: Option<Uuid>,
        confidence: f64,
        source: &str,
    ) -> Result<MitreMappingRow, sqlx::Error> {
        sqlx::query_as::<_, MitreMappingRow>(
            r#"
            INSERT INTO mitre_mappings (mitre_id, entity_id, campaign_id, confidence, source)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, mitre_id, entity_id, campaign_id, confidence, source, mapped_at
            "#,
        )
        .bind(mitre_id)
        .bind(entity_id)
        .bind(campaign_id)
        .bind(confidence)
        .bind(source)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn get_mappings_for_entity(
        &self,
        entity_id: Uuid,
    ) -> Result<Vec<MitreMappingWithTtp>, sqlx::Error> {
        sqlx::query_as::<_, MitreMappingWithTtp>(
            r#"
            SELECT m.id, m.mitre_id, m.entity_id, m.campaign_id, m.confidence, m.source, m.mapped_at,
                   t.tactic, t.technique_name, t.technique_id
            FROM mitre_mappings m
            JOIN mitre_attack_ttps t ON t.id = m.mitre_id
            WHERE m.entity_id = $1
            ORDER BY t.tactic, t.technique_name
            "#,
        )
        .bind(entity_id)
        .fetch_all(&self.pool)
        .await
    }

    pub async fn get_mappings_for_campaign(
        &self,
        campaign_id: Uuid,
    ) -> Result<Vec<MitreMappingWithTtp>, sqlx::Error> {
        sqlx::query_as::<_, MitreMappingWithTtp>(
            r#"
            SELECT m.id, m.mitre_id, m.entity_id, m.campaign_id, m.confidence, m.source, m.mapped_at,
                   t.tactic, t.technique_name, t.technique_id
            FROM mitre_mappings m
            JOIN mitre_attack_ttps t ON t.id = m.mitre_id
            WHERE m.campaign_id = $1
            ORDER BY t.tactic, t.technique_name
            "#,
        )
        .bind(campaign_id)
        .fetch_all(&self.pool)
        .await
    }

    pub async fn get_all_mappings(&self) -> Result<Vec<MitreMappingWithTtp>, sqlx::Error> {
        sqlx::query_as::<_, MitreMappingWithTtp>(
            r#"
            SELECT m.id, m.mitre_id, m.entity_id, m.campaign_id, m.confidence, m.source, m.mapped_at,
                   t.tactic, t.technique_name, t.technique_id
            FROM mitre_mappings m
            JOIN mitre_attack_ttps t ON t.id = m.mitre_id
            ORDER BY t.tactic, t.technique_name
            "#,
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn delete_mapping(&self, id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM mitre_mappings WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get_mapped_entity_count(&self, mitre_id: Uuid) -> Result<i64, sqlx::Error> {
        let row: (i64,) = sqlx::query_as(
            r#"SELECT COUNT(*) FROM mitre_mappings WHERE mitre_id = $1 AND entity_id IS NOT NULL"#,
        )
        .bind(mitre_id)
        .fetch_one(&self.pool)
        .await?;
        Ok(row.0)
    }
}
