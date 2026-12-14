use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ProbabilityAnalysisRequest {
    pub entity_id: Uuid,
    pub lookback_hours: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ProbabilityAnalysisResponse {
    pub entity_id: String,
    pub risk_assessment: RiskAssessment,
    pub explainable: ExplainableAssessment,
    pub factors: Vec<RiskFactorDetail>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RiskAssessment {
    pub risk_score: f64,
    pub confidence: f64,
    pub identity_contribution: f64,
    pub graph_contribution: f64,
    pub memory_contribution: f64,
    pub prediction_contribution: f64,
    pub recommendation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ExplainableAssessment {
    pub total_risk: f64,
    pub confidence: f64,
    pub reasoning: Vec<String>,
    pub evidence_count: usize,
    pub data_quality: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RiskFactorDetail {
    pub name: String,
    pub score: f64,
    pub weight: f64,
    pub contribution: f64,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MarkovState {
    pub state: String,
    pub probability: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RiskAssessmentRequest {
    pub entity_id: Uuid,
    pub identity_score: Option<f64>,
    pub graph_score: Option<f64>,
    pub memory_score: Option<f64>,
    pub prediction_score: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RiskAssessmentResponse {
    pub entity_id: String,
    pub risk_assessment: RiskAssessment,
    pub markov_next_states: Vec<MarkovState>,
    pub calculation_details: CalculationDetails,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CalculationDetails {
    pub prior_risk: f64,
    pub evidence_count: usize,
    pub data_points: usize,
    pub agreement: f64,
    pub computation_time_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CombinedRiskRequest {
    pub entity_id: Uuid,
    pub behaviors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RiskScoreRecord {
    pub id: Uuid,
    pub entity_id: Uuid,
    pub risk_score: f64,
    pub confidence: f64,
    pub identity_contribution: f64,
    pub graph_contribution: f64,
    pub memory_contribution: f64,
    pub prediction_contribution: f64,
    pub factors: serde_json::Value,
    pub recommendation: String,
    pub calculated_at: DateTime<Utc>,
}
