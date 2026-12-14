use crate::models::{DecisionAction, LayerVote, QuorumResult};

#[derive(Clone)]
pub struct ResponseEngine;

impl ResponseEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn generate_reason(
        &self,
        action: &DecisionAction,
        quorum: &QuorumResult,
        votes: &[LayerVote],
    ) -> String {
        let mut parts: Vec<String> = Vec::new();

        let action_desc = match action {
            DecisionAction::Allow => "Request allowed",
            DecisionAction::Monitor => "Request flagged for monitoring",
            DecisionAction::Challenge => "Challenge issued",
            DecisionAction::RateLimit => "Rate limiting applied",
            DecisionAction::Isolate => "Entity isolated",
            DecisionAction::Block => "Request blocked",
            DecisionAction::Forensics => "Forensic investigation triggered",
        };

        parts.push(format!(
            "{}. Consensus confidence: {:.1}%",
            action_desc,
            quorum.consensus_confidence * 100.0
        ));

        let high_votes: Vec<&LayerVote> = votes.iter().filter(|v| v.confidence > 0.7).collect();
        if !high_votes.is_empty() {
            let layers: Vec<&str> = high_votes.iter().map(|v| v.layer.as_str()).collect();
            parts.push(format!(
                "High-confidence signals from: {}",
                layers.join(", ")
            ));
        }

        if quorum.total_votes > 0 {
            let agree_count = votes.iter().filter(|v| v.action == *action).count();
            parts.push(format!(
                "{}/{} layers agree on this action",
                agree_count, quorum.total_votes
            ));
        }

        parts.join(" ")
    }

    pub fn describe_action(&self, action: &DecisionAction) -> &'static str {
        match action {
            DecisionAction::Allow => "Permit the request without restrictions",
            DecisionAction::Monitor => "Allow but monitor for suspicious activity",
            DecisionAction::Challenge => "Present additional verification challenge",
            DecisionAction::RateLimit => "Apply rate limiting to slow down the entity",
            DecisionAction::Isolate => "Isolate the entity from critical resources",
            DecisionAction::Block => "Block the request entirely",
            DecisionAction::Forensics => {
                "Trigger full forensic investigation and preserve all evidence"
            }
        }
    }

    pub fn suggested_ttl_secs(&self, action: &DecisionAction) -> u64 {
        match action {
            DecisionAction::Allow => 3600,
            DecisionAction::Monitor => 1800,
            DecisionAction::Challenge => 600,
            DecisionAction::RateLimit => 900,
            DecisionAction::Isolate => 7200,
            DecisionAction::Block => 86400,
            DecisionAction::Forensics => 0,
        }
    }

    pub fn requires_immediate_action(&self, action: &DecisionAction) -> bool {
        matches!(
            action,
            DecisionAction::Block | DecisionAction::Isolate | DecisionAction::Forensics
        )
    }

    pub fn log_decision(&self, action: &DecisionAction, entity_id: &str, reason: &str) {
        tracing::info!(
            action = action.as_str(),
            entity_id = entity_id,
            reason = reason,
            "Decision generated"
        );
    }
}

impl Default for ResponseEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quorum::HoneybeeQuorum;

    #[test]
    fn test_generate_reason_for_block() {
        let engine = ResponseEngine::new();
        let quorum = HoneybeeQuorum::new();
        let votes = vec![
            LayerVote {
                layer: "identity".into(),
                action: DecisionAction::Block,
                confidence: 0.9,
                score: 0.9,
                reasoning: "test".into(),
            },
            LayerVote {
                layer: "graph".into(),
                action: DecisionAction::Block,
                confidence: 0.8,
                score: 0.8,
                reasoning: "test".into(),
            },
        ];
        let qr = quorum.resolve(votes.clone());
        let reason = engine.generate_reason(&DecisionAction::Block, &qr, &votes);
        assert!(reason.contains("blocked"));
        assert!(reason.contains("2/2 layers"));
    }

    #[test]
    fn test_describe_action() {
        let engine = ResponseEngine::new();
        assert!(engine
            .describe_action(&DecisionAction::Block)
            .contains("Block"));
        assert!(engine
            .describe_action(&DecisionAction::Allow)
            .contains("Permit"));
    }

    #[test]
    fn test_suggested_ttl_secs() {
        let engine = ResponseEngine::new();
        assert_eq!(engine.suggested_ttl_secs(&DecisionAction::Block), 86400);
        assert_eq!(engine.suggested_ttl_secs(&DecisionAction::Allow), 3600);
    }

    #[test]
    fn test_requires_immediate_action() {
        let engine = ResponseEngine::new();
        assert!(engine.requires_immediate_action(&DecisionAction::Block));
        assert!(!engine.requires_immediate_action(&DecisionAction::Monitor));
    }
}
