use kohnex_common::AppError;
use kohnex_messaging::{NatsPublisher, NatsTopics};
use kohnex_storage::repository::*;

use crate::forecasting::ForecastingEngine;
use crate::future_risk::FutureRiskEngine;
use crate::memory::ElephantMemory;
use crate::models::{TemporalAnalysisRequest, TemporalAnalysisResponse};
use crate::montecarlo::SequentialMonteCarlo;
use crate::prediction::PredictionEngine;

#[allow(dead_code)]
pub struct TemporalAnalyzer {
    memory: ElephantMemory,
    montecarlo: SequentialMonteCarlo,
    prediction: PredictionEngine,
    future_risk: FutureRiskEngine,
    forecasting: ForecastingEngine,
    entity_repo: EntityRepository,
    publisher: Option<NatsPublisher>,
}

impl TemporalAnalyzer {
    pub fn new(
        entity_repo: EntityRepository,
        dna_repo: ThreatDnaRepository,
        campaign_repo: CampaignRepository,
        publisher: Option<NatsPublisher>,
    ) -> Self {
        let montecarlo = SequentialMonteCarlo::new();
        Self {
            memory: ElephantMemory::new(entity_repo.clone(), dna_repo, campaign_repo),
            montecarlo: montecarlo.clone(),
            prediction: PredictionEngine::new(),
            future_risk: FutureRiskEngine::new(montecarlo.clone()),
            forecasting: ForecastingEngine::new(montecarlo),
            entity_repo,
            publisher,
        }
    }

    pub async fn analyze(
        &self,
        request: TemporalAnalysisRequest,
    ) -> Result<TemporalAnalysisResponse, AppError> {
        let entity = self.entity_repo.find_by_id(request.entity_id).await?;
        let _lookback = request.lookback_hours.unwrap_or(24.0);
        let horizon = request.forecast_horizon_hours.unwrap_or(48.0);

        let history = self
            .memory
            .load_entity_history(request.entity_id, 500)
            .await?;
        let risk_trajectory = self.memory.get_risk_trajectory(request.entity_id).await?;

        let observed_behaviors: Vec<String> =
            history.iter().map(|r| r.event_type.clone()).collect();

        let prediction =
            self.prediction
                .predict_next(request.entity_id, &observed_behaviors, &risk_trajectory);

        let risk_trajectory_values: Vec<(f64, f64)> = risk_trajectory
            .iter()
            .enumerate()
            .map(|(i, (_, r))| (i as f64, *r))
            .collect();

        let future_risk =
            self.future_risk
                .assess(entity.risk_score, &risk_trajectory_values, horizon * 3600.0);

        let forecast = self.forecasting.forecast(&risk_trajectory, horizon, 60.0);

        let temporal_score = (prediction.probability * 0.35
            + future_risk.risk_score * 0.35
            + entity.risk_score * 0.3)
            .clamp(0.0, 1.0);

        if let Some(ref publisher) = self.publisher {
            let _ = publisher
                .publish_json(
                    NatsTopics::RISK_UPDATED,
                    &serde_json::json!({
                        "entity_id": request.entity_id.to_string(),
                        "temporal_score": temporal_score,
                        "predicted_next_attack": prediction.next_attack,
                        "prediction_probability": prediction.probability,
                        "future_risk": future_risk.risk_score,
                    }),
                )
                .await;
        }

        Ok(TemporalAnalysisResponse {
            entity_id: request.entity_id.to_string(),
            prediction,
            future_risk,
            memory_count: history.len(),
            attack_chain: None,
            forecast,
            temporal_score,
        })
    }
}
