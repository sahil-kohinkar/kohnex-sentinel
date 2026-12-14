use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ThreatDna {
    pub id: Uuid,
    pub entity_id: Uuid,
    pub fingerprint_hash: String,
    pub behavior_hash: String,
    pub request_pattern_hash: Option<String>,
    pub tls_fingerprint: Option<String>,
    pub ja3_hash: Option<String>,
    pub headers_hash: Option<String>,
    pub timing_signature: Option<Vec<f64>>,
    pub risk_score: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateThreatDna {
    pub entity_id: Uuid,
    pub fingerprint_hash: String,
    pub behavior_hash: String,
    pub request_pattern_hash: Option<String>,
    pub tls_fingerprint: Option<String>,
    pub ja3_hash: Option<String>,
    pub headers_hash: Option<String>,
    pub timing_signature: Option<Vec<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnaComparison {
    pub dna_id: String,
    pub similarity: f64,
    pub campaign_id: Option<String>,
}
