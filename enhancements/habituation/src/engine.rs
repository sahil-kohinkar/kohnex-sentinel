use kohnex_common::AppError;

use crate::models::{HabituationInput, NoiseResult};

const SUPPRESSION_THRESHOLD: f64 = 0.7;
const OCCURRENCE_SATURATION: u64 = 1_000;

#[async_trait::async_trait]
pub trait HabituationEngine: Send + Sync {
    async fn evaluate_noise(&self, input: HabituationInput) -> Result<NoiseResult, AppError>;
}

pub struct DefaultHabituationEngine;

impl Default for DefaultHabituationEngine {
    fn default() -> Self {
        Self
    }
}

impl DefaultHabituationEngine {
    pub fn new() -> Self {
        Self
    }

    fn compute_suppression(occurrence_count: u64, risk_score: f64) -> (f64, f64) {
        let occurrence_factor = (occurrence_count as f64 / OCCURRENCE_SATURATION as f64).min(1.0);
        let risk_factor = 1.0 - risk_score;
        let suppression_score = occurrence_factor * risk_factor;
        let count_confidence = (occurrence_count as f64 / 1000.0).min(1.0);
        let risk_confidence = if risk_score < 0.3 {
            1.0
        } else {
            1.0 - risk_score
        };
        let confidence = (count_confidence * 0.6 + risk_confidence * 0.4).min(1.0);
        (suppression_score, confidence)
    }
}

#[async_trait::async_trait]
impl HabituationEngine for DefaultHabituationEngine {
    async fn evaluate_noise(&self, input: HabituationInput) -> Result<NoiseResult, AppError> {
        let (suppression_score, confidence) =
            Self::compute_suppression(input.event_count, input.risk_score);
        let noise_score = suppression_score;
        let suppress = suppression_score >= SUPPRESSION_THRESHOLD && input.risk_score < 0.5;
        Ok(NoiseResult {
            noise_score,
            suppress,
            confidence,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_repeated_safe_event() {
        let engine = DefaultHabituationEngine::new();
        let input = HabituationInput {
            pattern_hash: "safe_pattern".into(),
            risk_score: 0.05,
            event_count: 1000,
        };
        let result = engine.evaluate_noise(input).await.unwrap();
        assert!(
            result.noise_score > 0.7,
            "noise_score should be high for repeated safe events"
        );
        assert!(result.suppress, "suppression should be recommended");
        assert!(result.confidence > 0.5, "confidence should be meaningful");
    }

    #[tokio::test]
    async fn test_high_risk_event() {
        let engine = DefaultHabituationEngine::new();
        let input = HabituationInput {
            pattern_hash: "high_risk_pattern".into(),
            risk_score: 0.95,
            event_count: 1000,
        };
        let result = engine.evaluate_noise(input).await.unwrap();
        assert!(
            result.noise_score < 0.3,
            "noise_score should be low for high risk events"
        );
        assert!(
            !result.suppress,
            "high risk events should not be suppressed"
        );
    }

    #[tokio::test]
    async fn test_low_occurrence_high_risk() {
        let engine = DefaultHabituationEngine::new();
        let input = HabituationInput {
            pattern_hash: "new_threat".into(),
            risk_score: 0.8,
            event_count: 5,
        };
        let result = engine.evaluate_noise(input).await.unwrap();
        assert!(
            !result.suppress,
            "new high risk events should not be suppressed"
        );
    }

    #[tokio::test]
    async fn test_massive_occurrence_safe() {
        let engine = DefaultHabituationEngine::new();
        let input = HabituationInput {
            pattern_hash: "massive_safe".into(),
            risk_score: 0.01,
            event_count: 10_000,
        };
        let result = engine.evaluate_noise(input).await.unwrap();
        assert!(
            result.noise_score > 0.9,
            "massive safe events should have high noise score"
        );
        assert!(result.suppress, "should suppress massive safe events");
    }
}
