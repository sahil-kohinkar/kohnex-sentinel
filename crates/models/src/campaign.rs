use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Campaign {
    pub id: Uuid,
    pub name: Option<String>,
    pub campaign_type: Option<String>,
    pub risk_score: f64,
    pub entity_count: i32,
    pub first_detected: DateTime<Utc>,
    pub last_detected: DateTime<Utc>,
    pub is_active: bool,
    pub signature: serde_json::Value,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCampaign {
    pub name: Option<String>,
    pub campaign_type: Option<String>,
    pub signature: Option<serde_json::Value>,
}
