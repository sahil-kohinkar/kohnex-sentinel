use crate::confidence::ConfidenceScorer;
use crate::inference::InferenceEngine;
use crate::models::{RiskAssessment, RiskFactorDetail};

#[derive(Debug, Clone)]
pub struct RiskWeights {
    pub identity: f64,
    pub graph: f64,
    pub memory: f64,
    pub prediction: f64,
}

impl Default for RiskWeights {
    fn default() -> Self {
        Self {
            identity: 0.25,
            graph: 0.25,
            memory: 0.25,
            prediction: 0.25,
        }
    }
}

#[derive(Clone)]
pub struct RiskEngine {
    weights: RiskWeights,
    inference: InferenceEngine,
    confidence: ConfidenceScorer,
}

impl RiskEngine {
    pub fn new() -> Self {
        Self {
            weights: RiskWeights::default(),
            inference: InferenceEngine::new(),
            confidence: ConfidenceScorer::new(),
        }
    }

    pub fn with_weights(weights: RiskWeights) -> Self {
        Self {
            weights,
            inference: InferenceEngine::new(),
            confidence: ConfidenceScorer::new(),
        }
    }

    pub fn calculate(
        &self,
        identity_score: f64,
        graph_score: f64,
        memory_score: f64,
        prediction_score: f64,
    ) -> RiskAssessment {
        let identity = identity_score.clamp(0.0, 1.0);
        let graph = graph_score.clamp(0.0, 1.0);
        let memory = memory_score.clamp(0.0, 1.0);
        let prediction = prediction_score.clamp(0.0, 1.0);

        let risk_score = (identity * self.weights.identity
            + graph * self.weights.graph
            + memory * self.weights.memory
            + prediction * self.weights.prediction)
            .clamp(0.0, 1.0);

        let fused = self.inference.combine_layer_scores(&[
            ("identity", identity),
            ("graph", graph),
            ("memory", memory),
            ("prediction", prediction),
        ]);

        let agreement = self
            .inference
            .agreement_score(&[identity, graph, memory, prediction]);

        let final_risk = (risk_score * 0.6 + fused * 0.4).clamp(0.0, 1.0);

        let conf = self.confidence.risk_confidence(
            1.max((identity * 10.0) as usize + (graph * 10.0) as usize),
            (1.0 - agreement) * 0.3,
            agreement,
        );

        let total_weight = self.weights.identity
            + self.weights.graph
            + self.weights.memory
            + self.weights.prediction;

        let identity_contribution =
            (identity * self.weights.identity / total_weight).clamp(0.0, 1.0);
        let graph_contribution = (graph * self.weights.graph / total_weight).clamp(0.0, 1.0);
        let memory_contribution = (memory * self.weights.memory / total_weight).clamp(0.0, 1.0);
        let prediction_contribution =
            (prediction * self.weights.prediction / total_weight).clamp(0.0, 1.0);

        let recommendation = self.recommendation(final_risk, conf);

        RiskAssessment {
            risk_score: final_risk,
            confidence: conf,
            identity_contribution,
            graph_contribution,
            memory_contribution,
            prediction_contribution,
            recommendation,
        }
    }

    pub fn calculate_with_details(
        &self,
        identity_score: f64,
        graph_score: f64,
        memory_score: f64,
        prediction_score: f64,
    ) -> (RiskAssessment, Vec<RiskFactorDetail>) {
        let assessment =
            self.calculate(identity_score, graph_score, memory_score, prediction_score);

        let factors = vec![
            RiskFactorDetail {
                name: "identity".into(),
                score: identity_score.clamp(0.0, 1.0),
                weight: self.weights.identity,
                contribution: assessment.identity_contribution,
                description: "Identity intelligence layer score".into(),
            },
            RiskFactorDetail {
                name: "graph".into(),
                score: graph_score.clamp(0.0, 1.0),
                weight: self.weights.graph,
                contribution: assessment.graph_contribution,
                description: "Collective intelligence graph score".into(),
            },
            RiskFactorDetail {
                name: "memory".into(),
                score: memory_score.clamp(0.0, 1.0),
                weight: self.weights.memory,
                contribution: assessment.memory_contribution,
                description: "Historical memory and recidivism score".into(),
            },
            RiskFactorDetail {
                name: "prediction".into(),
                score: prediction_score.clamp(0.0, 1.0),
                weight: self.weights.prediction,
                contribution: assessment.prediction_contribution,
                description: "Attack chain prediction score".into(),
            },
        ];

        (assessment, factors)
    }

    fn recommendation(&self, risk_score: f64, confidence: f64) -> String {
        let combined = risk_score * confidence;
        if combined >= 0.7 {
            "block".into()
        } else if combined >= 0.5 {
            "challenge".into()
        } else if combined >= 0.3 {
            "monitor".into()
        } else {
            "allow".into()
        }
    }

    pub fn weights(&self) -> &RiskWeights {
        &self.weights
    }
}

impl Default for RiskEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_default_weights() {
        let engine = RiskEngine::new();
        let result = engine.calculate(0.8, 0.6, 0.4, 0.2);
        assert!(result.risk_score >= 0.0 && result.risk_score <= 1.0);
        assert!(result.confidence >= 0.0 && result.confidence <= 1.0);
    }

    #[test]
    fn test_calculate_all_high() {
        let engine = RiskEngine::new();
        let result = engine.calculate(0.9, 0.9, 0.9, 0.9);
        assert!(result.risk_score > 0.8);
    }

    #[test]
    fn test_calculate_all_low() {
        let engine = RiskEngine::new();
        let result = engine.calculate(0.1, 0.1, 0.1, 0.1);
        assert!(result.risk_score < 0.3);
    }

    #[test]
    fn test_calculate_with_custom_weights() {
        let weights = RiskWeights {
            identity: 0.5,
            graph: 0.3,
            memory: 0.1,
            prediction: 0.1,
        };
        let engine = RiskEngine::with_weights(weights);
        let result = engine.calculate(1.0, 0.0, 0.0, 0.0);
        assert!(result.risk_score > 0.2);
        assert!(result.risk_score < 0.7);
    }

    #[test]
    fn test_recommendation_block() {
        let engine = RiskEngine::new();
        let result = engine.calculate(0.95, 0.95, 0.95, 0.95);
        assert_eq!(result.recommendation, "block");
    }

    #[test]
    fn test_recommendation_allow() {
        let engine = RiskEngine::new();
        let result = engine.calculate(0.1, 0.1, 0.1, 0.1);
        assert_eq!(result.recommendation, "allow");
    }

    #[test]
    fn test_calculate_with_details_matches() {
        let engine = RiskEngine::new();
        let (assessment, factors) = engine.calculate_with_details(0.8, 0.6, 0.4, 0.2);
        assert_eq!(factors.len(), 4);
        assert!((assessment.identity_contribution - factors[0].contribution).abs() < 1e-10);
    }

    #[test]
    fn test_identity_weights_sum_to_one() {
        let weights = RiskWeights::default();
        let sum = weights.identity + weights.graph + weights.memory + weights.prediction;
        assert!((sum - 1.0).abs() < 1e-10);
    }
}
