use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MemoryRecord {
    pub id: Uuid,
    pub entity_id: Uuid,
    pub event_type: String,
    pub event_data: serde_json::Value,
    pub risk_score: f64,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AttackChain {
    pub stages: Vec<AttackStage>,
    pub current_stage: usize,
    pub probability: f64,
    pub expected_time_remaining_secs: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AttackStage {
    pub name: String,
    pub probability: f64,
    pub typical_duration_secs: f64,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PredictionResult {
    pub next_attack: String,
    pub probability: f64,
    pub time_horizon_secs: f64,
    pub confidence: f64,
    pub chain: Option<AttackChain>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FutureRiskScore {
    pub risk_score: f64,
    pub confidence: f64,
    pub time_window_secs: f64,
    pub predicted_attacks: Vec<String>,
    pub driving_factors: Vec<RiskFactor>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RiskFactor {
    pub name: String,
    pub contribution: f64,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ForecastPoint {
    pub timestamp: DateTime<Utc>,
    pub value: f64,
    pub lower_bound: f64,
    pub upper_bound: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MemoryQuery {
    pub entity_id: Option<Uuid>,
    pub event_type: Option<String>,
    pub from_time: Option<DateTime<Utc>>,
    pub to_time: Option<DateTime<Utc>>,
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TemporalAnalysisRequest {
    pub entity_id: Uuid,
    pub lookback_hours: Option<f64>,
    pub forecast_horizon_hours: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TemporalAnalysisResponse {
    pub entity_id: String,
    pub prediction: PredictionResult,
    pub future_risk: FutureRiskScore,
    pub memory_count: usize,
    pub attack_chain: Option<AttackChain>,
    pub forecast: Vec<ForecastPoint>,
    pub temporal_score: f64,
}
