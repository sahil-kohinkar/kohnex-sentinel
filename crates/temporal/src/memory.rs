use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::models::MemoryRecord;
use kohnex_common::AppError;
use kohnex_storage::repository::*;

#[derive(Clone)]
pub struct ElephantMemory {
    entity_repo: EntityRepository,
    dna_repo: ThreatDnaRepository,
    campaign_repo: CampaignRepository,
    max_records: usize,
}

impl ElephantMemory {
    pub fn new(
        entity_repo: EntityRepository,
        dna_repo: ThreatDnaRepository,
        campaign_repo: CampaignRepository,
    ) -> Self {
        Self {
            entity_repo,
            dna_repo,
            campaign_repo,
            max_records: 10000,
        }
    }

    pub fn with_max_records(mut self, max: usize) -> Self {
        self.max_records = max;
        self
    }

    pub async fn store_entity_history(&self, entity_id: Uuid) -> Result<MemoryRecord, AppError> {
        let entity = self.entity_repo.find_by_id(entity_id).await?;
        Ok(MemoryRecord {
            id: Uuid::new_v4(),
            entity_id,
            event_type: "entity_seen".into(),
            event_data: serde_json::json!({
                "ip": entity.ip_address,
                "risk_score": entity.risk_score,
            }),
            risk_score: entity.risk_score,
            timestamp: Utc::now(),
        })
    }

    pub async fn load_entity_history(
        &self,
        entity_id: Uuid,
        limit: usize,
    ) -> Result<Vec<MemoryRecord>, AppError> {
        let dnas = self.dna_repo.find_by_entity(entity_id).await?;
        let records: Vec<MemoryRecord> = dnas
            .into_iter()
            .take(limit.min(self.max_records))
            .map(|dna| MemoryRecord {
                id: dna.id,
                entity_id: dna.entity_id,
                event_type: "threat_dna".into(),
                event_data: serde_json::json!({
                    "fingerprint": dna.fingerprint_hash,
                    "behavior": dna.behavior_hash,
                }),
                risk_score: dna.risk_score,
                timestamp: dna.created_at,
            })
            .collect();
        Ok(records)
    }

    pub async fn load_campaign_history(
        &self,
        campaign_id: Uuid,
    ) -> Result<Vec<MemoryRecord>, AppError> {
        let campaign = self.campaign_repo.find_by_id(campaign_id).await?;
        Ok(vec![MemoryRecord {
            id: campaign.id,
            entity_id: Uuid::nil(),
            event_type: "campaign".into(),
            event_data: serde_json::json!({
                "name": campaign.name,
                "type": campaign.campaign_type,
                "signature": campaign.signature,
            }),
            risk_score: campaign.risk_score,
            timestamp: campaign.last_detected,
        }])
    }

    pub async fn find_patterns(
        &self,
        entity_id: Uuid,
        window_hours: f64,
    ) -> Result<Vec<MemoryRecord>, AppError> {
        let history = self.load_entity_history(entity_id, 1000).await?;
        let cutoff = Utc::now() - chrono::Duration::hours(window_hours as i64);
        Ok(history
            .into_iter()
            .filter(|r| r.timestamp > cutoff)
            .collect())
    }

    pub async fn get_risk_trajectory(
        &self,
        entity_id: Uuid,
    ) -> Result<Vec<(DateTime<Utc>, f64)>, AppError> {
        let history = self.load_entity_history(entity_id, 1000).await?;
        let mut trajectory: Vec<(DateTime<Utc>, f64)> = history
            .into_iter()
            .map(|r| (r.timestamp, r.risk_score))
            .collect();
        trajectory.sort_by_key(|a| a.0);
        Ok(trajectory)
    }
}
