use std::collections::{HashMap, HashSet};

#[derive(Clone)]
pub struct SimilarityEngine;

impl SimilarityEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn cosine_similarity(&self, a: &[f64], b: &[f64]) -> f64 {
        if a.len() != b.len() || a.is_empty() {
            return 0.0;
        }

        let dot: f64 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let mag_a: f64 = a.iter().map(|x| x * x).sum::<f64>().sqrt();
        let mag_b: f64 = b.iter().map(|x| x * x).sum::<f64>().sqrt();

        if mag_a == 0.0 || mag_b == 0.0 {
            return 0.0;
        }

        (dot / (mag_a * mag_b)).clamp(0.0, 1.0)
    }

    pub fn jaccard_similarity(&self, a: &HashSet<String>, b: &HashSet<String>) -> f64 {
        if a.is_empty() && b.is_empty() {
            return 0.0;
        }

        let intersection = a.intersection(b).count();
        let union = a.union(b).count();

        if union == 0 {
            return 0.0;
        }

        intersection as f64 / union as f64
    }

    pub fn weighted_feature_similarity(
        &self,
        a: &HashMap<String, f64>,
        b: &HashMap<String, f64>,
    ) -> f64 {
        if a.is_empty() || b.is_empty() {
            return 0.0;
        }

        let all_keys: HashSet<&String> = a.keys().chain(b.keys()).collect();
        let mut numerator = 0.0;
        let mut denom_a = 0.0;
        let mut denom_b = 0.0;

        for key in all_keys {
            let va = a.get(key).copied().unwrap_or(0.0);
            let vb = b.get(key).copied().unwrap_or(0.0);
            numerator += va * vb;
            denom_a += va * va;
            denom_b += vb * vb;
        }

        let denom = denom_a.sqrt() * denom_b.sqrt();
        if denom == 0.0 {
            0.0
        } else {
            (numerator / denom).clamp(0.0, 1.0)
        }
    }

    pub fn hamming_distance(&self, a: &str, b: &str) -> f64 {
        let max_len = a.len().max(b.len());
        if max_len == 0 {
            return 0.0;
        }

        let diffs = a.chars().zip(b.chars()).filter(|(ca, cb)| ca != cb).count();
        diffs as f64 / max_len as f64
    }

    pub fn overall_similarity(
        &self,
        behavior_a: &[f64],
        behavior_b: &[f64],
        features_a: &HashMap<String, f64>,
        features_b: &HashMap<String, f64>,
    ) -> f64 {
        let behavior_sim = self.cosine_similarity(behavior_a, behavior_b);
        let feature_sim = self.weighted_feature_similarity(features_a, features_b);

        (behavior_sim * 0.6) + (feature_sim * 0.4)
    }
}

impl Default for SimilarityEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity_identical() {
        let engine = SimilarityEngine::new();
        let v = vec![1.0, 2.0, 3.0];
        let sim = engine.cosine_similarity(&v, &v);
        assert!((sim - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_cosine_similarity_orthogonal() {
        let engine = SimilarityEngine::new();
        let a = vec![1.0, 0.0];
        let b = vec![0.0, 1.0];
        let sim = engine.cosine_similarity(&a, &b);
        assert!((sim - 0.0).abs() < 1e-10);
    }

    #[test]
    fn test_cosine_similarity_partial() {
        let engine = SimilarityEngine::new();
        let a = vec![1.0, 2.0, 3.0];
        let b = vec![2.0, 4.0, 6.0];
        let sim = engine.cosine_similarity(&a, &b);
        assert!((sim - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_cosine_similarity_empty_vectors() {
        let engine = SimilarityEngine::new();
        assert_eq!(engine.cosine_similarity(&[], &[]), 0.0);
    }

    #[test]
    fn test_cosine_similarity_different_lengths() {
        let engine = SimilarityEngine::new();
        assert_eq!(engine.cosine_similarity(&[1.0], &[1.0, 2.0]), 0.0);
    }

    #[test]
    fn test_jaccard_similarity() {
        let engine = SimilarityEngine::new();
        let mut a = HashSet::new();
        a.insert("a".into());
        a.insert("b".into());
        let mut b = HashSet::new();
        b.insert("a".into());
        b.insert("c".into());
        let sim = engine.jaccard_similarity(&a, &b);
        assert!((sim - 0.333).abs() < 0.01);
    }

    #[test]
    fn test_jaccard_identical_sets() {
        let engine = SimilarityEngine::new();
        let mut a = HashSet::new();
        a.insert("x".into());
        a.insert("y".into());
        let sim = engine.jaccard_similarity(&a, &a);
        assert!((sim - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_jaccard_disjoint_sets() {
        let engine = SimilarityEngine::new();
        let mut a = HashSet::new();
        a.insert("a".into());
        let mut b = HashSet::new();
        b.insert("b".into());
        let sim = engine.jaccard_similarity(&a, &b);
        assert!((sim - 0.0).abs() < 1e-10);
    }

    #[test]
    fn test_weighted_feature_similarity() {
        let engine = SimilarityEngine::new();
        let mut a = HashMap::new();
        a.insert("requests".into(), 0.9);
        a.insert("timing".into(), 0.7);
        let mut b = HashMap::new();
        b.insert("requests".into(), 0.8);
        b.insert("timing".into(), 0.6);
        let sim = engine.weighted_feature_similarity(&a, &b);
        assert!(sim > 0.9);
    }

    #[test]
    fn test_hamming_distance() {
        let engine = SimilarityEngine::new();
        let dist = engine.hamming_distance("abc", "abd");
        assert!((dist - (1.0 / 3.0)).abs() < 0.01);
    }

    #[test]
    fn test_hamming_distance_identical() {
        let engine = SimilarityEngine::new();
        assert_eq!(engine.hamming_distance("same", "same"), 0.0);
    }

    #[test]
    fn test_overall_similarity() {
        let engine = SimilarityEngine::new();
        let ba = vec![1.0, 0.0, 0.5];
        let bb = vec![0.9, 0.1, 0.4];
        let fa = HashMap::from([("a".into(), 1.0), ("b".into(), 0.5)]);
        let fb = HashMap::from([("a".into(), 0.9), ("b".into(), 0.4)]);
        let sim = engine.overall_similarity(&ba, &bb, &fa, &fb);
        assert!(sim > 0.0 && sim <= 1.0);
    }
}
