use std::f64;

#[derive(Clone)]
pub struct BayesianEngine;

impl BayesianEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn posterior(&self, prior: f64, likelihood_true: f64, likelihood_false: f64) -> f64 {
        if likelihood_true == 0.0 && likelihood_false == 0.0 {
            return prior;
        }
        let numerator = prior * likelihood_true;
        let denominator = numerator + (1.0 - prior) * likelihood_false;
        if denominator == 0.0 {
            return 0.0;
        }
        (numerator / denominator).clamp(0.0, 1.0)
    }

    pub fn update_sequence(&self, prior: f64, evidence: &[(f64, f64)]) -> f64 {
        let mut current = prior.clamp(0.0, 1.0);
        for &(likelihood_true, likelihood_false) in evidence {
            current = self.posterior(current, likelihood_true, likelihood_false);
        }
        current
    }

    pub fn combine_independent(&self, probabilities: &[f64]) -> f64 {
        if probabilities.is_empty() {
            return 0.0;
        }
        let odds_product: f64 = probabilities
            .iter()
            .map(|p| {
                let clamped = p.clamp(0.001, 0.999);
                clamped / (1.0 - clamped)
            })
            .product();
        odds_product / (1.0 + odds_product)
    }

    pub fn weighted_bayesian_average(&self, probabilities: &[f64], weights: &[f64]) -> f64 {
        let total_weight: f64 = weights.iter().sum();
        if total_weight == 0.0 || probabilities.is_empty() {
            return 0.5;
        }
        let weighted_sum: f64 = probabilities
            .iter()
            .zip(weights.iter())
            .map(|(p, w)| p * w)
            .sum();
        (weighted_sum / total_weight).clamp(0.0, 1.0)
    }

    pub fn evidence_likelihood(
        &self,
        match_count: usize,
        total_count: usize,
        base_rate: f64,
    ) -> (f64, f64) {
        if total_count == 0 {
            return (base_rate, 1.0 - base_rate);
        }
        let ratio = match_count as f64 / total_count as f64;
        let likelihood_true = base_rate * (1.0 + ratio) / (1.0 + base_rate);
        let likelihood_false = (1.0 - base_rate) * (1.0 + (1.0 - ratio)) / (2.0 - base_rate);
        (
            likelihood_true.clamp(0.01, 0.99),
            likelihood_false.clamp(0.01, 0.99),
        )
    }

    pub fn entropy(&self, probability: f64) -> f64 {
        let p = probability.clamp(0.001, 0.999);
        let entropy = -p * p.log2() - (1.0 - p) * (1.0 - p).log2();
        entropy / 1.0
    }

    pub fn information_gain(&self, prior: f64, posterior: f64) -> f64 {
        let prior_entropy = self.entropy(prior);
        let posterior_entropy = self.entropy(posterior);
        (prior_entropy - posterior_entropy).max(0.0)
    }
}

impl Default for BayesianEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_posterior_increases_with_strong_evidence() {
        let engine = BayesianEngine::new();
        let result = engine.posterior(0.1, 0.9, 0.1);
        assert!(result > 0.1);
        assert!(result < 1.0);
    }

    #[test]
    fn test_posterior_no_evidence_returns_prior() {
        let engine = BayesianEngine::new();
        let result = engine.posterior(0.5, 0.0, 0.0);
        assert!((result - 0.5).abs() < 1e-10);
    }

    #[test]
    fn test_posterior_perfect_evidence() {
        let engine = BayesianEngine::new();
        let result = engine.posterior(0.5, 1.0, 0.0);
        assert!((result - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_update_sequence_multiple_evidence() {
        let engine = BayesianEngine::new();
        let evidence = vec![(0.8, 0.2), (0.7, 0.3), (0.9, 0.1)];
        let result = engine.update_sequence(0.5, &evidence);
        assert!(result > 0.9);
    }

    #[test]
    fn test_combine_independent_single() {
        let engine = BayesianEngine::new();
        let result = engine.combine_independent(&[0.5]);
        assert!((result - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_combine_independent_multiple() {
        let engine = BayesianEngine::new();
        let result = engine.combine_independent(&[0.6, 0.7, 0.8]);
        assert!(result > 0.8);
        assert!(result < 1.0);
    }

    #[test]
    fn test_combine_independent_empty() {
        let engine = BayesianEngine::new();
        let result = engine.combine_independent(&[]);
        assert!((result - 0.0).abs() < 1e-10);
    }

    #[test]
    fn test_weighted_bayesian_average() {
        let engine = BayesianEngine::new();
        let result = engine.weighted_bayesian_average(&[0.3, 0.5, 0.8], &[1.0, 2.0, 3.0]);
        let expected = (0.3 * 1.0 + 0.5 * 2.0 + 0.8 * 3.0) / 6.0;
        assert!((result - expected).abs() < 1e-10);
    }

    #[test]
    fn test_entropy_certain() {
        let engine = BayesianEngine::new();
        let h = engine.entropy(1.0);
        assert!(h < 0.02);
    }

    #[test]
    fn test_entropy_uncertain() {
        let engine = BayesianEngine::new();
        let h = engine.entropy(0.5);
        assert!((h - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_information_gain() {
        let engine = BayesianEngine::new();
        let gain = engine.information_gain(0.5, 0.9);
        assert!(gain > 0.0);
    }
}
