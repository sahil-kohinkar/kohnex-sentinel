use kohnex_common::AppError;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct GraphRecord {
    pub id: Uuid,
    pub entity_id: Option<Uuid>,
    pub graph_score: f64,
    pub node_count: i32,
    pub edge_count: i32,
    pub metadata: serde_json::Value,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Clone)]
pub struct GraphRepository {
    pool: PgPool,
}

impl GraphRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        entity_id: Option<Uuid>,
        graph_score: f64,
        node_count: i32,
        edge_count: i32,
    ) -> Result<GraphRecord, AppError> {
        let record = sqlx::query_as::<_, GraphRecord>(
            r#"
            INSERT INTO entity_graphs (entity_id, graph_score, node_count, edge_count)
            VALUES ($1, $2, $3, $4)
            RETURNING id, entity_id, graph_score, node_count, edge_count,
                      metadata, created_at, updated_at
            "#,
        )
        .bind(entity_id)
        .bind(graph_score)
        .bind(node_count)
        .bind(edge_count)
        .fetch_one(&self.pool)
        .await?;
        Ok(record)
    }

    pub async fn find_by_entity(&self, entity_id: Uuid) -> Result<Vec<GraphRecord>, AppError> {
        let records = sqlx::query_as::<_, GraphRecord>(
            r#"
            SELECT id, entity_id, graph_score, node_count, edge_count,
                   metadata, created_at, updated_at
            FROM entity_graphs WHERE entity_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(entity_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(records)
    }

    pub async fn find_high_risk(
        &self,
        min_score: f64,
        limit: i64,
    ) -> Result<Vec<GraphRecord>, AppError> {
        let records = sqlx::query_as::<_, GraphRecord>(
            r#"
            SELECT id, entity_id, graph_score, node_count, edge_count,
                   metadata, created_at, updated_at
            FROM entity_graphs WHERE graph_score >= $1
            ORDER BY graph_score DESC
            LIMIT $2
            "#,
        )
        .bind(min_score)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(records)
    }
}
