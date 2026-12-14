use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EventSequence {
    pub events: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AssociationMemory {
    pub pattern_id: Uuid,
    pub attack_type: String,
    pub frequency: u64,
    pub confidence: f64,
    pub association_strength: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub event_sequence: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AssociationResult {
    pub attack_type: String,
    pub confidence: f64,
    pub association_strength: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LearnPatternRequest {
    pub attack_type: String,
    pub event_sequence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LearnPatternResponse {
    pub status: String,
    pub pattern_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct QueryPatternRequest {
    pub event_sequence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AssociationStatsResponse {
    pub frequency: i64,
    pub association_strength: f64,
    pub confidence: f64,
}
