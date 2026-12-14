use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ThreatNode {
    pub node_id: Uuid,
    pub entity_type: String,
    pub threat_score: f64,
    pub created_at: DateTime<Utc>,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ThreatEdge {
    pub edge_id: Uuid,
    pub source_node: Uuid,
    pub destination_node: Uuid,
    pub weight: f64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ThreatVector {
    pub current_node: Uuid,
    pub predicted_node: Uuid,
    pub confidence: f64,
    pub path_length: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct VectorPredictRequest {
    pub current_node: Uuid,
    pub depth: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct VectorPrediction {
    pub predicted_target: Uuid,
    pub confidence: f64,
    pub path_length: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct VectorPathResponse {
    pub nodes: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NeighborInfo {
    pub node: Uuid,
    pub weight: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NeighborsResponse {
    pub neighbors: Vec<NeighborInfo>,
}
