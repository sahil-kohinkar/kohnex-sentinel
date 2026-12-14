use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub enum DecisionAction {
    Allow,
    Monitor,
    Challenge,
    RateLimit,
    Isolate,
    Block,
    Forensics,
}

impl DecisionAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            DecisionAction::Allow => "allow",
            DecisionAction::Monitor => "monitor",
            DecisionAction::Challenge => "challenge",
            DecisionAction::RateLimit => "rate_limit",
            DecisionAction::Isolate => "isolate",
            DecisionAction::Block => "block",
            DecisionAction::Forensics => "forensics",
        }
    }

    pub fn from_str_name(s: &str) -> Self {
        match s {
            "allow" => DecisionAction::Allow,
            "monitor" => DecisionAction::Monitor,
            "challenge" => DecisionAction::Challenge,
            "rate_limit" => DecisionAction::RateLimit,
            "isolate" => DecisionAction::Isolate,
            "block" => DecisionAction::Block,
            "forensics" => DecisionAction::Forensics,
            _ => DecisionAction::Monitor,
        }
    }

    pub fn severity(&self) -> u8 {
        match self {
            DecisionAction::Allow => 0,
            DecisionAction::Monitor => 1,
            DecisionAction::Challenge => 2,
            DecisionAction::RateLimit => 3,
            DecisionAction::Isolate => 4,
            DecisionAction::Block => 5,
            DecisionAction::Forensics => 6,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LayerVote {
    pub layer: String,
    pub action: DecisionAction,
    pub confidence: f64,
    pub score: f64,
    pub reasoning: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct QuorumResult {
    pub final_action: DecisionAction,
    pub consensus_confidence: f64,
    pub votes: Vec<LayerVote>,
    pub vote_distribution: Vec<(String, usize)>,
    pub total_votes: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct OracleDecision {
    pub decision: DecisionAction,
    pub confidence: f64,
    pub reason: String,
    pub quorum: QuorumResult,
    pub evidence_ids: Vec<Uuid>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EvidenceRecord {
    pub id: Uuid,
    pub entity_id: Uuid,
    pub source_layer: String,
    pub evidence_type: String,
    pub evidence_data: serde_json::Value,
    pub score: f64,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DecisionResponse {
    pub entity_id: String,
    pub decision: DecisionAction,
    pub confidence: f64,
    pub reason: String,
    pub quorum_summary: QuorumSummary,
    pub evidence_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct QuorumSummary {
    pub final_action: String,
    pub consensus_confidence: f64,
    pub votes: Vec<VoteSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct VoteSummary {
    pub layer: String,
    pub action: String,
    pub confidence: f64,
    pub reasoning: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DecisionRequest {
    pub entity_id: Uuid,
    pub identity_score: Option<f64>,
    pub graph_score: Option<f64>,
    pub temporal_score: Option<f64>,
    pub probability_score: Option<f64>,
    pub noise_score: Option<f64>,
    pub threat_vector_confidence: Option<f64>,
    pub association_strength: Option<f64>,
    pub ioc_score: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EvidenceRequest {
    pub entity_id: Uuid,
    pub source_layer: String,
    pub evidence_type: String,
    pub evidence_data: serde_json::Value,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EvidenceResponse {
    pub id: Uuid,
    pub entity_id: Uuid,
    pub source_layer: String,
    pub evidence_type: String,
    pub score: f64,
    pub preserved_at: DateTime<Utc>,
}
