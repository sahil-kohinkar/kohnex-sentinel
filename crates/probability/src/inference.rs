use crate::bayes::BayesianEngine;

#[derive(Clone)]
pub struct InferenceEngine {
    bayes: BayesianEngine,
}

impl InferenceEngine {
    pub fn new() -> Self {
        Self {
            bayes: BayesianEngine::new(),
        }
    }

    pub fn combine_layer_scores(&self, layers: &[(&str, f64)]) -> f64 {
        let probabilities: Vec<f64> = layers.iter().map(|(_, score)| *score).collect();
        self.bayes.combine_independent(&probabilities)
    }

    pub fn combine_with_weights(&self, scores: &[(&str, f64, f64)]) -> f64 {
        let probabilities: Vec<f64> = scores.iter().map(|(_, score, _)| *score).collect();
        let weights: Vec<f64> = scores.iter().map(|(_, _, weight)| *weight).collect();
        self.bayes
            .weighted_bayesian_average(&probabilities, &weights)
    }

    pub fn fuse_scores(
        &self,
        identity: Option<f64>,
        graph: Option<f64>,
        temporal: Option<f64>,
    ) -> f64 {
        let mut scores = Vec::new();
        if let Some(s) = identity {
            scores.push(("identity", s.clamp(0.0, 1.0)));
        }
        if let Some(s) = graph {
            scores.push(("graph", s.clamp(0.0, 1.0)));
        }
        if let Some(s) = temporal {
            scores.push(("temporal", s.clamp(0.0, 1.0)));
        }
        if scores.is_empty() {
            return 0.5;
        }
        self.combine_layer_scores(&scores)
    }

    pub fn weighted_fuse(
        &self,
        identity: Option<(f64, f64)>,
        graph: Option<(f64, f64)>,
        temporal: Option<(f64, f64)>,
    ) -> f64 {
        let mut entries = Vec::new();
        if let Some((score, weight)) = identity {
            entries.push(("identity", score.clamp(0.0, 1.0), weight));
        }
        if let Some((score, weight)) = graph {
            entries.push(("graph", score.clamp(0.0, 1.0), weight));
        }
        if let Some((score, weight)) = temporal {
            entries.push(("temporal", score.clamp(0.0, 1.0), weight));
        }
        if entries.is_empty() {
            return 0.5;
        }
        self.combine_with_weights(&entries)
    }

    pub fn majority_vote(&self, votes: &[(&str, f64, f64)]) -> f64 {
        if votes.is_empty() {
            return 0.5;
        }
        let threshold = 0.6;
        let mut total_weight = 0.0;
        let mut weighted_yes = 0.0;
        for (_, score, confidence) in votes {
            let w = confidence.clamp(0.0, 1.0);
            total_weight += w;
            if *score >= threshold {
                weighted_yes += w;
            }
        }
        if total_weight == 0.0 {
            return 0.5;
        }
        (weighted_yes / total_weight).clamp(0.0, 1.0)
    }

    pub fn agreement_score(&self, scores: &[f64]) -> f64 {
        if scores.len() < 2 {
            return 1.0;
        }
        let mean: f64 = scores.iter().sum::<f64>() / scores.len() as f64;
        let variance: f64 =
            scores.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / scores.len() as f64;
        let std_dev = variance.sqrt();
        (1.0 - std_dev).clamp(0.0, 1.0)
    }
}

impl Default for InferenceEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_combine_layer_scores_all_high() {
        let engine = InferenceEngine::new();
        let layers = [("identity", 0.8), ("graph", 0.7), ("temporal", 0.9)];
        let result = engine.combine_layer_scores(&layers);
        assert!(result > 0.9);
    }

    #[test]
    fn test_combine_with_weights() {
        let engine = InferenceEngine::new();
        let scores = [("identity", 0.9, 0.5), ("graph", 0.3, 0.5)];
        let result = engine.combine_with_weights(&scores);
        assert!((result - 0.6).abs() < 0.01);
    }

    #[test]
    fn test_fuse_scores_with_some_missing() {
        let engine = InferenceEngine::new();
        let result = engine.fuse_scores(Some(0.8), None, Some(0.6));
        assert!(result > 0.8);
    }

    #[test]
    fn test_fuse_all_none_returns_default() {
        let engine = InferenceEngine::new();
        let result = engine.fuse_scores(None, None, None);
        assert!((result - 0.5).abs() < 1e-10);
    }

    #[test]
    fn test_weighted_fuse() {
        let engine = InferenceEngine::new();
        let result = engine.weighted_fuse(Some((0.8, 0.3)), Some((0.6, 0.5)), Some((0.9, 0.2)));
        assert!((0.6..=0.8).contains(&result));
    }

    #[test]
    fn test_majority_vote_all_agree() {
        let engine = InferenceEngine::new();
        let votes = [
            ("identity", 0.8, 0.9),
            ("graph", 0.7, 0.8),
            ("temporal", 0.9, 0.7),
        ];
        let result = engine.majority_vote(&votes);
        assert!(result > 0.5);
    }

    #[test]
    fn test_majority_vote_empty() {
        let engine = InferenceEngine::new();
        let result = engine.majority_vote(&[]);
        assert!((result - 0.5).abs() < 1e-10);
    }

    #[test]
    fn test_agreement_score_identical() {
        let engine = InferenceEngine::new();
        let result = engine.agreement_score(&[0.8, 0.8, 0.8]);
        assert!((result - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_agreement_score_divergent() {
        let engine = InferenceEngine::new();
        let result = engine.agreement_score(&[0.1, 0.9]);
        assert!(result < 0.7);
    }
}
