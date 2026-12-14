use kohnex_common::AppError;
use kohnex_storage::repository::HabituationRepository;

use crate::engine::{DefaultHabituationEngine, HabituationEngine};
use crate::models::{
    HabituationInput, NoiseResult, PatternStatsResponse, RegisterPatternRequest,
    RegisterPatternResponse,
};

pub struct HabituationAnalyzer {
    engine: DefaultHabituationEngine,
    pub repo: HabituationRepository,
}

impl HabituationAnalyzer {
    pub fn new(repo: HabituationRepository) -> Self {
        Self {
            engine: DefaultHabituationEngine::new(),
            repo,
        }
    }

    pub async fn evaluate(&self, input: HabituationInput) -> Result<NoiseResult, AppError> {
        let pattern = self.repo.get_pattern(&input.pattern_hash).await?;
        let effective_count = match &pattern {
            Some(p) => p.occurrence_count as u64 + input.event_count,
            None => input.event_count,
        };
        let eval_input = HabituationInput {
            pattern_hash: input.pattern_hash.clone(),
            risk_score: input.risk_score,
            event_count: effective_count,
        };
        let result = self.engine.evaluate_noise(eval_input).await?;
        let metadata = serde_json::json!({
            "last_evaluated": chrono::Utc::now().to_rfc3339(),
        });
        self.repo
            .upsert_pattern(
                &input.pattern_hash,
                input.risk_score,
                input.event_count as i64,
                &metadata,
            )
            .await?;
        self.repo
            .update_suppression(&input.pattern_hash, result.noise_score, result.confidence)
            .await?;
        Ok(result)
    }

    pub async fn register(
        &self,
        request: RegisterPatternRequest,
    ) -> Result<RegisterPatternResponse, AppError> {
        let metadata = serde_json::json!({
            "registered_at": chrono::Utc::now().to_rfc3339(),
        });
        self.repo
            .upsert_pattern(&request.pattern_hash, request.risk_score, 1, &metadata)
            .await?;
        Ok(RegisterPatternResponse {
            status: "stored".into(),
        })
    }

    pub async fn get_stats(
        &self,
        pattern_hash: &str,
    ) -> Result<PatternStatsResponse, AppError> {
        let pattern = self
            .repo
            .get_pattern(pattern_hash)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("pattern {pattern_hash}")))?;
        Ok(PatternStatsResponse {
            occurrence_count: pattern.occurrence_count,
            suppression_score: pattern.suppression_score,
            confidence: pattern.confidence,
        })
    }
}

