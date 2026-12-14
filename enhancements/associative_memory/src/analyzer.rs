use kohnex_common::AppError;
use kohnex_storage::repository::AssociationRepository;
use uuid::Uuid;

use crate::engine::{AssociativeMemoryEngine, DefaultAssociativeMemoryEngine};
use crate::models::{
    AssociationResult, AssociationStatsResponse, EventSequence, LearnPatternRequest,
    LearnPatternResponse, QueryPatternRequest,
};

pub struct AssociativeMemoryAnalyzer {
    engine: DefaultAssociativeMemoryEngine,
    pub repo: AssociationRepository,
}

impl AssociativeMemoryAnalyzer {
    pub fn new(repo: AssociationRepository) -> Self {
        Self {
            engine: DefaultAssociativeMemoryEngine::new(),
            repo,
        }
    }

    pub async fn learn(
        &self,
        request: LearnPatternRequest,
    ) -> Result<LearnPatternResponse, AppError> {
        let sequence = EventSequence {
            events: request.event_sequence.clone(),
        };
        let pattern_id = self.engine.learn(sequence, &request.attack_type).await?;
        let event_json = serde_json::json!({ "events": request.event_sequence });
        let existing = self.repo.find_by_sequence(&event_json).await?;
        if let Some(matched) = existing.first() {
            let new_freq = matched.frequency + 1;
            let (strength, confidence) = DefaultAssociativeMemoryEngine::compute_association(
                &request.event_sequence,
                &matched.event_sequence,
                new_freq as u64,
            );
            self.repo
                .update_association(matched.pattern_id, new_freq, confidence, strength)
                .await?;
            Ok(LearnPatternResponse {
                status: "learned".into(),
                pattern_id: matched.pattern_id,
            })
        } else {
            let _ = self
                .repo
                .insert_association(pattern_id, &request.attack_type, &event_json)
                .await?;
            Ok(LearnPatternResponse {
                status: "learned".into(),
                pattern_id,
            })
        }
    }

    pub async fn query(
        &self,
        request: QueryPatternRequest,
    ) -> Result<AssociationResult, AppError> {
        let event_json = serde_json::json!({ "events": request.event_sequence });
        let matches = self.repo.find_by_sequence(&event_json).await?;
        if let Some(best) = matches.first() {
            let (strength, confidence) = DefaultAssociativeMemoryEngine::compute_association(
                &request.event_sequence,
                &best.event_sequence,
                best.frequency as u64,
            );
            Ok(AssociationResult {
                attack_type: best.attack_type.clone(),
                confidence,
                association_strength: strength,
            })
        } else {
            Ok(AssociationResult {
                attack_type: "unknown".into(),
                confidence: 0.1,
                association_strength: 0.0,
            })
        }
    }

    pub async fn get_stats(
        &self,
        pattern_id: Uuid,
    ) -> Result<AssociationStatsResponse, AppError> {
        let record = self
            .repo
            .get_by_id(pattern_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("pattern {pattern_id}")))?;
        Ok(AssociationStatsResponse {
            frequency: record.frequency,
            association_strength: record.association_strength,
            confidence: record.confidence,
        })
    }
}

