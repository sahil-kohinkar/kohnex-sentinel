use crate::confidence::ConfidenceScorer;
use crate::models::ExplainableAssessment;
use crate::risk::RiskEngine;

#[derive(Clone)]
pub struct ExplainableRisk {
    risk_engine: RiskEngine,
    confidence: ConfidenceScorer,
}

impl ExplainableRisk {
    pub fn new() -> Self {
        Self {
            risk_engine: RiskEngine::new(),
            confidence: ConfidenceScorer::new(),
        }
    }

    pub fn assess(
        &self,
        identity_score: f64,
        graph_score: f64,
        memory_score: f64,
        prediction_score: f64,
        evidence_count: usize,
    ) -> ExplainableAssessment {
        let (assessment, factors) = self.risk_engine.calculate_with_details(
            identity_score,
            graph_score,
            memory_score,
            prediction_score,
        );

        let mut reasoning = Vec::new();

        for factor in &factors {
            if factor.contribution > 0.2 {
                reasoning.push(format!(
                    "{}: score {:.2} × weight {:.2} = contribution {:.2} — {}",
                    factor.name,
                    factor.score,
                    factor.weight,
                    factor.contribution,
                    factor.description
                ));
            }
        }

        if assessment.risk_score > 0.7 {
            reasoning.push(format!(
                "Combined risk {:.2} exceeds threshold — recommendation: {}",
                assessment.risk_score, assessment.recommendation
            ));
        } else if assessment.risk_score > 0.4 {
            reasoning.push(format!(
                "Elevated risk {:.2} — recommendation: {}",
                assessment.risk_score, assessment.recommendation
            ));
        } else {
            reasoning.push(format!(
                "Low risk {:.2} — recommendation: {}",
                assessment.risk_score, assessment.recommendation
            ));
        }

        let data_quality = self.confidence.score(
            evidence_count,
            self.confidence.consistency(&[
                identity_score,
                graph_score,
                memory_score,
                prediction_score,
            ]),
            if evidence_count > 0 { 1.0 } else { 0.0 },
            self.confidence.consistency(&[
                identity_score,
                graph_score,
                memory_score,
                prediction_score,
            ]),
        );

        ExplainableAssessment {
            total_risk: assessment.risk_score,
            confidence: assessment.confidence,
            reasoning,
            evidence_count,
            data_quality,
        }
    }

    pub fn summarize(&self, assessment: &ExplainableAssessment) -> Vec<String> {
        let mut summary = Vec::new();
        summary.push(format!("Risk: {:.1}%", assessment.total_risk * 100.0));
        summary.push(format!("Confidence: {:.1}%", assessment.confidence * 100.0));
        summary.push(format!(
            "Data quality: {:.1}%",
            assessment.data_quality * 100.0
        ));
        summary.push(format!("Evidence count: {}", assessment.evidence_count));
        summary
    }
}

impl Default for ExplainableRisk {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_assess_returns_reasoning() {
        let explainer = ExplainableRisk::new();
        let result = explainer.assess(0.8, 0.6, 0.4, 0.2, 25);
        assert!(!result.reasoning.is_empty());
        assert!(result.total_risk > 0.0);
        assert!(result.confidence > 0.0);
    }

    #[test]
    fn test_assess_low_risk() {
        let explainer = ExplainableRisk::new();
        let result = explainer.assess(0.1, 0.1, 0.1, 0.1, 5);
        assert!(result.total_risk < 0.5);
        assert!(!result.reasoning.is_empty());
    }

    #[test]
    fn test_summarize_format() {
        let explainer = ExplainableRisk::new();
        let assessment = explainer.assess(0.9, 0.9, 0.9, 0.9, 100);
        let summary = explainer.summarize(&assessment);
        assert_eq!(summary.len(), 4);
        assert!(summary[0].contains("Risk:"));
    }

    #[test]
    fn test_assess_with_no_evidence() {
        let explainer = ExplainableRisk::new();
        let result = explainer.assess(0.5, 0.5, 0.5, 0.5, 0);
        assert!(result.data_quality < 1.0);
    }

    #[test]
    fn test_assess_high_risk_triggers_block() {
        let explainer = ExplainableRisk::new();
        let result = explainer.assess(0.95, 0.95, 0.95, 0.95, 50);
        let has_block = result.reasoning.iter().any(|r| r.contains("block"));
        assert!(has_block);
    }
}
