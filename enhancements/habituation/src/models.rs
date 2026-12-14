use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HabituationInput {
    pub pattern_hash: String,
    pub risk_score: f64,
    pub event_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NoiseResult {
    pub noise_score: f64,
    pub suppress: bool,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RegisterPatternRequest {
    pub pattern_hash: String,
    pub risk_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RegisterPatternResponse {
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PatternStatsResponse {
    pub occurrence_count: i64,
    pub suppression_score: f64,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HabituationPattern {
    pub pattern_hash: String,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub occurrence_count: u64,
    pub suppression_score: f64,
    pub confidence: f64,
    pub risk_score: f64,
    pub metadata: serde_json::Value,
}
