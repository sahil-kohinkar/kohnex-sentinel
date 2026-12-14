use kohnex_common::AppError;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct ThreatNodeRow {
    pub node_id: Uuid,
    pub entity_type: String,
    pub threat_score: f64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct ThreatEdgeRow {
    pub edge_id: Uuid,
    pub source_node: Uuid,
    pub destination_node: Uuid,
    pub weight: f64,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Clone)]
pub struct ThreatVectorRepository {
    pool: PgPool,
}

impl ThreatVectorRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn upsert_node(
        &self,
        node_id: Uuid,
        entity_type: &str,
        threat_score: f64,
        metadata: &serde_json::Value,
    ) -> Result<ThreatNodeRow, AppError> {
        let row = sqlx::query_as::<_, ThreatNodeRow>(
            r#"
            INSERT INTO threat_nodes (node_id, entity_type, threat_score, created_at, metadata)
            VALUES ($1, $2, $3, NOW(), $4)
            ON CONFLICT (node_id) DO UPDATE SET
                threat_score = EXCLUDED.threat_score,
                metadata = COALESCE($4, threat_nodes.metadata)
            RETURNING node_id, entity_type, threat_score, created_at, metadata
            "#,
        )
        .bind(node_id)
        .bind(entity_type)
        .bind(threat_score)
        .bind(metadata)
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn upsert_edge(
        &self,
        edge_id: Uuid,
        source_node: Uuid,
        destination_node: Uuid,
        weight: f64,
    ) -> Result<ThreatEdgeRow, AppError> {
        let row = sqlx::query_as::<_, ThreatEdgeRow>(
            r#"
            INSERT INTO threat_edges (edge_id, source_node, destination_node, weight, created_at)
            VALUES ($1, $2, $3, $4, NOW())
            ON CONFLICT (edge_id) DO UPDATE SET
                weight = EXCLUDED.weight
            RETURNING edge_id, source_node, destination_node, weight, created_at
            "#,
        )
        .bind(edge_id)
        .bind(source_node)
        .bind(destination_node)
        .bind(weight)
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn get_node(&self, node_id: Uuid) -> Result<Option<ThreatNodeRow>, AppError> {
        let row = sqlx::query_as::<_, ThreatNodeRow>(
            r#"
            SELECT node_id, entity_type, threat_score, created_at, metadata
            FROM threat_nodes WHERE node_id = $1
            "#,
        )
        .bind(node_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn get_outgoing_edges(
        &self,
        source_node: Uuid,
    ) -> Result<Vec<ThreatEdgeRow>, AppError> {
        let rows = sqlx::query_as::<_, ThreatEdgeRow>(
            r#"
            SELECT edge_id, source_node, destination_node, weight, created_at
            FROM threat_edges WHERE source_node = $1
            ORDER BY weight DESC
            "#,
        )
        .bind(source_node)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn get_neighbors(
        &self,
        node_id: Uuid,
    ) -> Result<Vec<(Uuid, f64)>, AppError> {
        let rows = sqlx::query_as::<_, (Uuid, f64)>(
            r#"
            SELECT te.destination_node, te.weight
            FROM threat_edges te
            WHERE te.source_node = $1
            UNION
            SELECT te.source_node, te.weight
            FROM threat_edges te
            WHERE te.destination_node = $1
            "#,
        )
        .bind(node_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn get_all_nodes(&self) -> Result<Vec<ThreatNodeRow>, AppError> {
        let rows = sqlx::query_as::<_, ThreatNodeRow>(
            r#"
            SELECT node_id, entity_type, threat_score, created_at, metadata
            FROM threat_nodes
            ORDER BY threat_score DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn get_all_edges(&self) -> Result<Vec<ThreatEdgeRow>, AppError> {
        let rows = sqlx::query_as::<_, ThreatEdgeRow>(
            r#"
            SELECT edge_id, source_node, destination_node, weight, created_at
            FROM threat_edges
            "#,
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }
}
