#[derive(Clone)]
pub struct ConfidenceScorer;

impl ConfidenceScorer {
    pub fn new() -> Self {
        Self
    }

    pub fn score(
        &self,
        data_points: usize,
        consistency: f64,
        recency: f64,
        agreement: f64,
    ) -> f64 {
        let data_conf = (data_points as f64 / 100.0).clamp(0.1, 1.0) * 0.35;
        let consistency_conf = consistency.clamp(0.0, 1.0) * 0.25;
        let recency_conf = recency.clamp(0.0, 1.0) * 0.15;
        let agreement_conf = agreement.clamp(0.0, 1.0) * 0.25;
        (data_conf + consistency_conf + recency_conf + agreement_conf).clamp(0.0, 1.0)
    }

    pub fn prediction_confidence(
        &self,
        history_length: usize,
        behavior_count: usize,
        agreement: f64,
    ) -> f64 {
        let data_conf = (history_length as f64 / 100.0).min(1.0) * 0.30;
        let feature_conf = (behavior_count as f64 / 10.0).min(1.0) * 0.30;
        let agreement_conf = agreement.clamp(0.0, 1.0) * 0.40;
        (data_conf + feature_conf + agreement_conf).clamp(0.0, 1.0)
    }

    pub fn risk_confidence(
        &self,
        data_points: usize,
        volatility: f64,
        layer_agreement: f64,
    ) -> f64 {
        let data_conf = (data_points as f64 / 50.0).min(1.0) * 0.40;
        let stability = (1.0 - volatility.clamp(0.0, 1.0)) * 0.25;
        let agreement_conf = layer_agreement.clamp(0.0, 1.0) * 0.35;
        (data_conf + stability + agreement_conf).clamp(0.0, 1.0)
    }

    pub fn evidence_confidence(&self, match_count: usize, total_count: usize) -> f64 {
        if total_count == 0 {
            return 0.0;
        }
        let ratio = match_count as f64 / total_count as f64;
        let count_factor = (total_count as f64 / 10.0).min(1.0);
        (ratio * count_factor).clamp(0.0, 1.0)
    }

    pub fn consistency(&self, values: &[f64]) -> f64 {
        if values.len() < 2 {
            return 1.0;
        }
        let mean: f64 = values.iter().sum::<f64>() / values.len() as f64;
        let variance: f64 = values
            .iter()
            .map(|v| (v - mean).powi(2))
            .sum::<f64>()
            / values.len() as f64;
        let std_dev = variance.sqrt();
        (1.0 - std_dev.min(1.0)).clamp(0.0, 1.0)
    }

    pub fn bin_confidence(&self, probability: f64) -> &'static str {
        match probability {
            p if p >= 0.95 => "very_high",
            p if p >= 0.80 => "high",
            p if p >= 0.60 => "moderate",
            p if p >= 0.40 => "low",
            _ => "very_low",
        }
    }
}

impl Default for ConfidenceScorer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_score_max_inputs() {
        let scorer = ConfidenceScorer::new();
        let result = scorer.score(100, 1.0, 1.0, 1.0);
        assert!((result - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_score_min_inputs() {
        let scorer = ConfidenceScorer::new();
        let result = scorer.score(0, 0.0, 0.0, 0.0);
        assert!(result < 0.5);
    }

    #[test]
    fn test_prediction_confidence_increases() {
        let scorer = ConfidenceScorer::new();
        let low = scorer.prediction_confidence(1, 1, 0.2);
        let high = scorer.prediction_confidence(100, 10, 0.9);
        assert!(high > low);
    }

    #[test]
    fn test_risk_confidence() {
        let scorer = ConfidenceScorer::new();
        let result = scorer.risk_confidence(100, 0.1, 0.9);
        assert!(result > 0.5);
    }

    #[test]
    fn test_consistency_identical() {
        let scorer = ConfidenceScorer::new();
        let result = scorer.consistency(&[0.5, 0.5, 0.5]);
        assert!((result - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_consistency_volatile() {
        let scorer = ConfidenceScorer::new();
        let result = scorer.consistency(&[0.0, 1.0, 0.0, 1.0]);
        assert!(result <= 0.5);
    }

    #[test]
    fn test_bin_confidence() {
        let scorer = ConfidenceScorer::new();
        assert_eq!(scorer.bin_confidence(0.96), "very_high");
        assert_eq!(scorer.bin_confidence(0.85), "high");
        assert_eq!(scorer.bin_confidence(0.70), "moderate");
        assert_eq!(scorer.bin_confidence(0.50), "low");
        assert_eq!(scorer.bin_confidence(0.20), "very_low");
    }
}
