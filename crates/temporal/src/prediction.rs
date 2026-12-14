use uuid::Uuid;

use crate::models::{AttackChain, AttackStage, PredictionResult};

const ATTACK_CHAIN: &[&str] = &[
    "reconnaissance",
    "enumeration",
    "credential_stuffing",
    "privilege_escalation",
    "lateral_movement",
    "exfiltration",
];

#[derive(Clone)]
pub struct PredictionEngine;

impl PredictionEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn predict_next(
        &self,
        _entity_id: Uuid,
        observed_behaviors: &[String],
        risk_trajectory: &[(chrono::DateTime<chrono::Utc>, f64)],
    ) -> PredictionResult {
        let current_stage = self.identify_current_stage(observed_behaviors);
        let next_stage = self.get_next_stage(current_stage);

        let base_probability = self.calculate_base_probability(risk_trajectory);
        let stage_transition_prob = self.stage_transition_probability(current_stage);
        let probability = (base_probability * 0.4 + stage_transition_prob * 0.6).clamp(0.0, 1.0);

        let time_horizon = self.estimate_time_horizon(current_stage, risk_trajectory);
        let confidence = self.calculate_confidence(risk_trajectory.len(), observed_behaviors.len());
        let chain = self.build_attack_chain(current_stage, risk_trajectory);

        PredictionResult {
            next_attack: next_stage.to_string(),
            probability,
            time_horizon_secs: time_horizon,
            confidence,
            chain: Some(chain),
        }
    }

    pub fn identify_current_stage(&self, observed_behaviors: &[String]) -> usize {
        let mut highest_stage = 0;
        for (stage_idx, stage_name) in ATTACK_CHAIN.iter().enumerate() {
            for behavior in observed_behaviors {
                let behavior_lower = behavior.to_lowercase();
                let stage_lower = stage_name.to_lowercase();
                if behavior_lower.contains(&stage_lower) || stage_lower.contains(&behavior_lower) {
                    highest_stage = highest_stage.max(stage_idx + 1);
                }
            }
        }
        highest_stage.min(ATTACK_CHAIN.len() - 1)
    }

    fn get_next_stage(&self, current_stage: usize) -> &'static str {
        if current_stage >= ATTACK_CHAIN.len() - 1 {
            ATTACK_CHAIN[ATTACK_CHAIN.len() - 1]
        } else {
            ATTACK_CHAIN[current_stage + 1]
        }
    }

    fn calculate_base_probability(
        &self,
        trajectory: &[(chrono::DateTime<chrono::Utc>, f64)],
    ) -> f64 {
        if trajectory.is_empty() {
            return 0.3;
        }

        let recent: Vec<&f64> = trajectory.iter().map(|(_, r)| r).collect();
        let avg_risk: f64 = recent.iter().copied().sum::<f64>() / recent.len() as f64;

        let trend = if recent.len() >= 2 {
            let first = recent[0];
            let last = recent[recent.len() - 1];
            (last - first).clamp(-0.5, 0.5)
        } else {
            0.0
        };

        (avg_risk * 0.7 + (0.5 + trend) * 0.3).clamp(0.0, 1.0)
    }

    fn stage_transition_probability(&self, current_stage: usize) -> f64 {
        let completion_rate = current_stage as f64 / ATTACK_CHAIN.len() as f64;
        0.3 + (1.0 - completion_rate) * 0.5
    }

    fn estimate_time_horizon(
        &self,
        current_stage: usize,
        trajectory: &[(chrono::DateTime<chrono::Utc>, f64)],
    ) -> f64 {
        if trajectory.len() < 2 {
            return 3600.0;
        }

        let time_diffs: Vec<f64> = trajectory
            .windows(2)
            .map(|w| (w[1].0 - w[0].0).num_seconds() as f64)
            .collect();

        let avg_interval: f64 = time_diffs.iter().sum::<f64>() / time_diffs.len() as f64;
        let remaining_stages = (ATTACK_CHAIN.len() - current_stage) as f64;

        (avg_interval * remaining_stages * 2.0).max(60.0)
    }

    fn calculate_confidence(&self, history_length: usize, behavior_count: usize) -> f64 {
        let data_confidence = (history_length as f64 / 100.0).min(1.0) * 0.5;
        let feature_confidence = (behavior_count as f64 / 10.0).min(1.0) * 0.5;
        (data_confidence + feature_confidence).clamp(0.0, 1.0)
    }

    fn build_attack_chain(
        &self,
        current_stage: usize,
        trajectory: &[(chrono::DateTime<chrono::Utc>, f64)],
    ) -> AttackChain {
        let stages: Vec<AttackStage> = ATTACK_CHAIN
            .iter()
            .enumerate()
            .map(|(i, name)| AttackStage {
                name: name.to_string(),
                probability: self.stage_success_probability(i, current_stage),
                typical_duration_secs: self.typical_stage_duration(i),
                completed: i < current_stage,
            })
            .collect();

        let chain_probability = stages
            .get(current_stage.min(stages.len().saturating_sub(1)))
            .map(|s| s.probability)
            .unwrap_or(0.5);

        AttackChain {
            stages,
            current_stage,
            probability: chain_probability,
            expected_time_remaining_secs: self.estimate_time_horizon(current_stage, trajectory),
        }
    }

    #[allow(dead_code)]
    fn estimate_stage_completion(
        &self,
        _stage: &str,
        _trajectory: &[(chrono::DateTime<chrono::Utc>, f64)],
    ) -> f64 {
        0.5
    }

    fn stage_success_probability(&self, stage_idx: usize, current_stage: usize) -> f64 {
        let distance = stage_idx.saturating_sub(current_stage);
        (1.0 - distance as f64 * 0.15).clamp(0.1, 1.0)
    }

    fn typical_stage_duration(&self, _stage_idx: usize) -> f64 {
        600.0
    }
}

impl Default for PredictionEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identify_current_stage_empty() {
        let engine = PredictionEngine::new();
        let stage = engine.identify_current_stage(&[]);
        assert_eq!(stage, 0);
    }

    #[test]
    fn test_identify_current_stage_enumeration() {
        let engine = PredictionEngine::new();
        let stage = engine.identify_current_stage(&["enumeration".into(), "scan".into()]);
        assert!(stage >= 1);
    }

    #[test]
    fn test_identify_current_stage_credential_stuffing() {
        let engine = PredictionEngine::new();
        let stage = engine.identify_current_stage(&["credential_stuffing".into()]);
        assert_eq!(stage, 3);
    }

    #[test]
    fn test_predict_next_returns_result() {
        let engine = PredictionEngine::new();
        let result = engine.predict_next(
            Uuid::new_v4(),
            &["reconnaissance".into()],
            &[(chrono::Utc::now(), 0.3), (chrono::Utc::now(), 0.5)],
        );
        assert!(!result.next_attack.is_empty());
        assert!(result.probability >= 0.0 && result.probability <= 1.0);
    }

    #[test]
    fn test_predict_next_with_full_chain() {
        let engine = PredictionEngine::new();
        let result = engine.predict_next(
            Uuid::new_v4(),
            &[
                "reconnaissance".into(),
                "enumeration".into(),
                "credential_stuffing".into(),
            ],
            &(0..20)
                .map(|i| (chrono::Utc::now(), i as f64 * 0.05))
                .collect::<Vec<_>>(),
        );
        assert!(!result.next_attack.is_empty());
        assert!(result.probability > 0.0);
    }

    #[test]
    fn test_build_attack_chain_length() {
        let engine = PredictionEngine::new();
        let chain = engine.build_attack_chain(1, &[(chrono::Utc::now(), 0.5)]);
        assert_eq!(chain.stages.len(), 6);
        assert_eq!(chain.current_stage, 1);
    }

    #[test]
    fn test_attack_chain_first_stages_completed() {
        let engine = PredictionEngine::new();
        let chain = engine.build_attack_chain(2, &[(chrono::Utc::now(), 0.5)]);
        assert!(chain.stages[0].completed);
        assert!(chain.stages[1].completed);
        assert!(!chain.stages[2].completed);
    }

    #[test]
    fn test_calculate_confidence() {
        let engine = PredictionEngine::new();
        let low = engine.calculate_confidence(0, 0);
        let high = engine.calculate_confidence(100, 20);
        assert!(high > low);
    }
}
