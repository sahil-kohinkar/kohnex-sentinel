use kohnex_common::AppError;
use kohnex_messaging::{NatsPublisher, NatsTopics};
use kohnex_models::ThreatDna;
use kohnex_storage::repository::{
    EntityRepository, RiskHistoryRecord, TemporalRepository, ThreatDnaRepository,
};

use crate::bayes::BayesianEngine;
use crate::confidence::ConfidenceScorer;
use crate::explain::ExplainableRisk;
use crate::inference::InferenceEngine;
use crate::markov::MarkovChain;
use crate::models::{
    CalculationDetails, MarkovState, ProbabilityAnalysisRequest, ProbabilityAnalysisResponse,
    RiskAssessmentRequest, RiskAssessmentResponse,
};
use crate::risk::{RiskEngine, RiskWeights};

#[allow(dead_code)]
pub struct ProbabilisticAnalyzer {
    bayes: BayesianEngine,
    markov: MarkovChain,
    inference: InferenceEngine,
    confidence: ConfidenceScorer,
    risk: RiskEngine,
    explain: ExplainableRisk,
    entity_repo: EntityRepository,
    dna_repo: ThreatDnaRepository,
    temporal_repo: TemporalRepository,
    publisher: Option<NatsPublisher>,
}

impl ProbabilisticAnalyzer {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        entity_repo: EntityRepository,
        dna_repo: ThreatDnaRepository,
        temporal_repo: TemporalRepository,
        publisher: Option<NatsPublisher>,
    ) -> Self {
        Self {
            bayes: BayesianEngine::new(),
            markov: MarkovChain::new(),
            inference: InferenceEngine::new(),
            confidence: ConfidenceScorer::new(),
            risk: RiskEngine::new(),
            explain: ExplainableRisk::new(),
            entity_repo,
            dna_repo,
            temporal_repo,
            publisher,
        }
    }

    pub fn with_risk_weights(mut self, weights: RiskWeights) -> Self {
        self.risk = RiskEngine::with_weights(weights);
        self.explain = ExplainableRisk::new();
        self
    }

    pub async fn analyze(
        &self,
        request: ProbabilityAnalysisRequest,
    ) -> Result<ProbabilityAnalysisResponse, AppError> {
        let entity = self.entity_repo.find_by_id(request.entity_id).await?;

        let dnas = self.dna_repo.find_by_entity(request.entity_id).await?;
        let histories = self
            .temporal_repo
            .get_risk_history(request.entity_id, 100)
            .await?;

        let identity_score = entity.risk_score;
        let graph_score = self.estimate_graph_score(&dnas);
        let memory_score = self.estimate_memory_score(&histories);
        let prediction_score = self.estimate_prediction_score(&histories);

        let evidence_count = dnas.len() + histories.len();

        let (assessment, factors) = self.risk.calculate_with_details(
            identity_score,
            graph_score,
            memory_score,
            prediction_score,
        );

        let explainable = self.explain.assess(
            identity_score,
            graph_score,
            memory_score,
            prediction_score,
            evidence_count,
        );

        if let Some(ref publisher) = self.publisher {
            let _ = publisher
                .publish_json(
                    NatsTopics::RISK_UPDATED,
                    &serde_json::json!({
                        "entity_id": request.entity_id.to_string(),
                        "risk_score": assessment.risk_score,
                        "confidence": assessment.confidence,
                        "recommendation": assessment.recommendation,
                    }),
                )
                .await;
        }

        Ok(ProbabilityAnalysisResponse {
            entity_id: request.entity_id.to_string(),
            risk_assessment: assessment,
            explainable,
            factors,
        })
    }

    pub async fn calculate_risk(
        &self,
        request: RiskAssessmentRequest,
    ) -> Result<RiskAssessmentResponse, AppError> {
        let entity = self.entity_repo.find_by_id(request.entity_id).await?;
        let histories = self
            .temporal_repo
            .get_risk_history(request.entity_id, 100)
            .await?;
        let dnas = self.dna_repo.find_by_entity(request.entity_id).await?;

        let identity_score = request.identity_score.unwrap_or(entity.risk_score);
        let graph_score = request
            .graph_score
            .unwrap_or_else(|| self.estimate_graph_score(&dnas));
        let memory_score = request
            .memory_score
            .unwrap_or_else(|| self.estimate_memory_score(&histories));
        let prediction_score = request
            .prediction_score
            .unwrap_or_else(|| self.estimate_prediction_score(&histories));

        let evidence_count = dnas.len() + histories.len();
        let agreement = self.inference.agreement_score(&[
            identity_score,
            graph_score,
            memory_score,
            prediction_score,
        ]);

        let (assessment, _factors) = self.risk.calculate_with_details(
            identity_score,
            graph_score,
            memory_score,
            prediction_score,
        );

        let prior_risk = entity.risk_score;

        let current_stage = if entity.risk_score > 0.7 {
            "credential_stuffing"
        } else if entity.risk_score > 0.4 {
            "enumeration"
        } else {
            "reconnaissance"
        };

        let markov_states: Vec<MarkovState> = self
            .markov
            .next_state_distribution(current_stage)
            .into_iter()
            .map(|(state, probability)| MarkovState { state, probability })
            .collect();

        let details = CalculationDetails {
            prior_risk,
            evidence_count,
            data_points: histories.len(),
            agreement,
            computation_time_ms: 0.0,
        };

        if let Some(ref publisher) = self.publisher {
            let _ = publisher
                .publish_json(
                    NatsTopics::RISK_UPDATED,
                    &serde_json::json!({
                        "entity_id": request.entity_id.to_string(),
                        "risk_score": assessment.risk_score,
                        "confidence": assessment.confidence,
                        "recommendation": assessment.recommendation,
                    }),
                )
                .await;
        }

        Ok(RiskAssessmentResponse {
            entity_id: request.entity_id.to_string(),
            risk_assessment: assessment,
            markov_next_states: markov_states,
            calculation_details: details,
        })
    }

    fn estimate_graph_score(&self, dnas: &[ThreatDna]) -> f64 {
        if dnas.is_empty() {
            return 0.0;
        }
        let avg: f64 = dnas.iter().map(|d| d.risk_score).sum::<f64>() / dnas.len() as f64;
        let count_factor = (dnas.len() as f64 / 20.0).min(1.0);
        (avg * 0.7 + count_factor * 0.3).clamp(0.0, 1.0)
    }

    fn estimate_memory_score(&self, histories: &[RiskHistoryRecord]) -> f64 {
        if histories.is_empty() {
            return 0.0;
        }
        let recent: f64 = histories.iter().take(10).map(|h| h.risk_score).sum::<f64>()
            / histories.len().min(10) as f64;
        let peak = histories
            .iter()
            .map(|h| h.risk_score)
            .fold(0.0_f64, f64::max);
        (recent * 0.6 + peak * 0.4).clamp(0.0, 1.0)
    }

    fn estimate_prediction_score(&self, histories: &[RiskHistoryRecord]) -> f64 {
        if histories.len() < 2 {
            return 0.0;
        }
        let trend = if let (Some(first), Some(last)) = (histories.last(), histories.first()) {
            (last.risk_score - first.risk_score).clamp(-0.5, 0.5)
        } else {
            0.0
        };
        let avg_risk: f64 =
            histories.iter().map(|h| h.risk_score).sum::<f64>() / histories.len() as f64;
        (avg_risk * 0.7 + (0.5 + trend) * 0.3).clamp(0.0, 1.0)
    }
}
