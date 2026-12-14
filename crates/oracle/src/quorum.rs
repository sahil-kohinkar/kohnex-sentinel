use crate::models::{DecisionAction, LayerVote, QuorumResult};

#[derive(Clone)]
pub struct HoneybeeQuorum;

impl HoneybeeQuorum {
    pub fn new() -> Self {
        Self
    }

    pub fn resolve(&self, votes: Vec<LayerVote>) -> QuorumResult {
        let total_votes = votes.len();
        if votes.is_empty() {
            return QuorumResult {
                final_action: DecisionAction::Monitor,
                consensus_confidence: 0.0,
                votes: vec![],
                vote_distribution: vec![],
                total_votes: 0,
            };
        }

        let mut action_weight: std::collections::HashMap<String, f64> =
            std::collections::HashMap::new();
        let mut action_count: std::collections::HashMap<String, usize> =
            std::collections::HashMap::new();

        for vote in &votes {
            let action_name = vote.action.as_str().to_string();
            let entry = action_weight.entry(action_name.clone()).or_insert(0.0);
            *entry += vote.confidence;
            let count = action_count.entry(action_name).or_insert(0);
            *count += 1;
        }

        let total_confidence: f64 = votes.iter().map(|v| v.confidence).sum();

        let (best_action_name, best_weight) = action_weight
            .iter()
            .map(|(action, weight)| (action.clone(), *weight))
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .unwrap_or(("monitor".to_string(), 0.0));

        let final_action = DecisionAction::from_str_name(&best_action_name);

        let consensus_confidence = if total_confidence > 0.0 {
            (best_weight / total_confidence).clamp(0.0, 1.0)
        } else {
            0.0
        };

        let mut vote_distribution: Vec<(String, usize)> = action_count.into_iter().collect();
        vote_distribution.sort_by_key(|b| std::cmp::Reverse(b.1));

        QuorumResult {
            final_action,
            consensus_confidence,
            votes,
            vote_distribution,
            total_votes,
        }
    }

    pub fn resolve_weighted(&self, votes: Vec<LayerVote>, weights: &[f64]) -> QuorumResult {
        let total_votes = votes.len();
        if votes.is_empty() || weights.len() != votes.len() {
            return self.resolve(votes);
        }

        let mut action_weight: std::collections::HashMap<String, f64> =
            std::collections::HashMap::new();

        for (vote, weight) in votes.iter().zip(weights.iter()) {
            let action_name = vote.action.as_str().to_string();
            let entry = action_weight.entry(action_name).or_insert(0.0);
            *entry += vote.confidence * weight;
        }

        let total_weighted: f64 = action_weight.values().sum();

        let (best_action_name, best_weight) = action_weight
            .iter()
            .map(|(action, weight)| (action.clone(), *weight))
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .unwrap_or(("monitor".to_string(), 0.0));

        let final_action = DecisionAction::from_str_name(&best_action_name);

        let consensus_confidence = if total_weighted > 0.0 {
            (best_weight / total_weighted).clamp(0.0, 1.0)
        } else {
            0.0
        };

        QuorumResult {
            final_action,
            consensus_confidence,
            votes,
            vote_distribution: vec![],
            total_votes,
        }
    }

    pub fn action_from_score(&self, score: f64, confidence: f64) -> DecisionAction {
        let combined = score * confidence;
        if combined >= 0.85 {
            DecisionAction::Block
        } else if combined >= 0.70 {
            DecisionAction::Challenge
        } else if combined >= 0.55 {
            DecisionAction::RateLimit
        } else if combined >= 0.35 {
            DecisionAction::Monitor
        } else {
            DecisionAction::Allow
        }
    }

    pub fn prioritize(&self, actions: Vec<DecisionAction>) -> DecisionAction {
        actions
            .into_iter()
            .max_by_key(|a| a.severity())
            .unwrap_or(DecisionAction::Monitor)
    }
}

impl Default for HoneybeeQuorum {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vote(layer: &str, action: DecisionAction, confidence: f64) -> LayerVote {
        LayerVote {
            layer: layer.to_string(),
            action,
            confidence,
            score: confidence,
            reasoning: format!("{layer} test vote"),
        }
    }

    #[test]
    fn test_resolve_unanimous() {
        let quorum = HoneybeeQuorum::new();
        let votes = vec![
            vote("identity", DecisionAction::Block, 0.9),
            vote("graph", DecisionAction::Block, 0.8),
            vote("temporal", DecisionAction::Block, 0.7),
        ];
        let result = quorum.resolve(votes);
        assert_eq!(result.final_action, DecisionAction::Block);
        assert!(result.consensus_confidence > 0.0);
    }

    #[test]
    fn test_resolve_majority_wins() {
        let quorum = HoneybeeQuorum::new();
        let votes = vec![
            vote("identity", DecisionAction::Block, 0.9),
            vote("graph", DecisionAction::Monitor, 0.8),
            vote("temporal", DecisionAction::Block, 0.7),
        ];
        let result = quorum.resolve(votes);
        assert_eq!(result.final_action, DecisionAction::Block);
    }

    #[test]
    fn test_resolve_empty_returns_monitor() {
        let quorum = HoneybeeQuorum::new();
        let result = quorum.resolve(vec![]);
        assert_eq!(result.final_action, DecisionAction::Monitor);
    }

    #[test]
    fn test_action_from_score_allow() {
        let quorum = HoneybeeQuorum::new();
        let action = quorum.action_from_score(0.2, 0.5);
        assert_eq!(action, DecisionAction::Allow);
    }

    #[test]
    fn test_action_from_score_block() {
        let quorum = HoneybeeQuorum::new();
        let action = quorum.action_from_score(0.95, 0.95);
        assert_eq!(action, DecisionAction::Block);
    }

    #[test]
    fn test_prioritize_highest_severity() {
        let quorum = HoneybeeQuorum::new();
        let actions = vec![
            DecisionAction::Monitor,
            DecisionAction::Allow,
            DecisionAction::Block,
        ];
        let result = quorum.prioritize(actions);
        assert_eq!(result, DecisionAction::Block);
    }

    #[test]
    fn test_resolve_weighted() {
        let quorum = HoneybeeQuorum::new();
        let votes = vec![
            vote("identity", DecisionAction::Block, 0.9),
            vote("graph", DecisionAction::Allow, 0.3),
        ];
        let result = quorum.resolve_weighted(votes, &[2.0, 0.5]);
        assert_eq!(result.final_action, DecisionAction::Block);
    }
}
