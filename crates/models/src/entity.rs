use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Entity {
    pub id: Uuid,
    pub ip_address: String,
    pub user_agent: Option<String>,
    pub request_pattern_hash: Option<String>,
    pub device_fingerprint: Option<String>,
    pub risk_score: f64,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEntity {
    pub ip_address: String,
    pub user_agent: Option<String>,
    pub request_pattern_hash: Option<String>,
    pub device_fingerprint: Option<String>,
    pub metadata: Option<serde_json::Value>,
}
