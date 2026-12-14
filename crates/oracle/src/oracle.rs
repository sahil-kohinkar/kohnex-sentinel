use uuid::Uuid;

use crate::evidence::EvidenceEngine;
use crate::models::{
    DecisionAction, DecisionRequest, DecisionResponse, EvidenceRecord, LayerVote, OracleDecision,
    QuorumSummary, VoteSummary,
};
use crate::quorum::HoneybeeQuorum;
use crate::response::ResponseEngine;

#[derive(Clone)]
pub struct OracleEngine {
    quorum: HoneybeeQuorum,
    evidence: EvidenceEngine,
    response: ResponseEngine,
}

impl OracleEngine {
    pub fn new() -> Self {
        Self {
            quorum: HoneybeeQuorum::new(),
            evidence: EvidenceEngine::new(),
            response: ResponseEngine::new(),
        }
    }

    pub fn decide(&self, request: DecisionRequest) -> DecisionResponse {
        let entity_id = request.entity_id;

        let identity_score = request.identity_score.unwrap_or(0.5);
        let graph_score = request.graph_score.unwrap_or(0.5);
        let temporal_score = request.temporal_score.unwrap_or(0.5);
        let probability_score = request.probability_score.unwrap_or(0.5);

        let identity_action = self
            .quorum
            .action_from_score(identity_score, identity_score);
        let graph_action = self.quorum.action_from_score(graph_score, graph_score);
        let temporal_action = self
            .quorum
            .action_from_score(temporal_score, temporal_score);
        let probability_action = self
            .quorum
            .action_from_score(probability_score, probability_score);

        let mut votes = vec![
            LayerVote {
                layer: "identity".into(),
                action: identity_action.clone(),
                confidence: identity_score,
                score: identity_score,
                reasoning: format!("Identity score {:.2}", identity_score),
            },
            LayerVote {
                layer: "graph".into(),
                action: graph_action.clone(),
                confidence: graph_score,
                score: graph_score,
                reasoning: format!("Graph score {:.2}", graph_score),
            },
            LayerVote {
                layer: "temporal".into(),
                action: temporal_action.clone(),
                confidence: temporal_score,
                score: temporal_score,
                reasoning: format!("Temporal score {:.2}", temporal_score),
            },
            LayerVote {
                layer: "probability".into(),
                action: probability_action,
                confidence: probability_score,
                score: probability_score,
                reasoning: format!("Probability score {:.2}", probability_score),
            },
        ];

        if let Some(noise) = request.noise_score {
            let risk = 1.0 - noise;
            let action = self.quorum.action_from_score(risk, risk);
            votes.push(LayerVote {
                layer: "habituation".into(),
                action,
                confidence: risk,
                score: risk,
                reasoning: format!("Noise score {:.2} (inverted risk {:.2})", noise, risk),
            });
        }
        if let Some(vector_conf) = request.threat_vector_confidence {
            let action = self.quorum.action_from_score(vector_conf, vector_conf);
            votes.push(LayerVote {
                layer: "threat_vector".into(),
                action,
                confidence: vector_conf,
                score: vector_conf,
                reasoning: format!("Threat vector confidence {:.2}", vector_conf),
            });
        }
        if let Some(assoc) = request.association_strength {
            let action = self.quorum.action_from_score(assoc, assoc);
            votes.push(LayerVote {
                layer: "association".into(),
                action,
                confidence: assoc,
                score: assoc,
                reasoning: format!("Association strength {:.2}", assoc),
            });
        }
        if let Some(ioc) = request.ioc_score {
            let action = self.quorum.action_from_score(ioc, ioc);
            votes.push(LayerVote {
                layer: "threat_intel".into(),
                action,
                confidence: ioc,
                score: ioc,
                reasoning: format!("IOC match score {:.2}", ioc),
            });
        }

        let quorum_result = self.quorum.resolve(votes.clone());

        let all_actions: Vec<DecisionAction> = votes.iter().map(|v| v.action.clone()).collect();
        let safety_action = self.quorum.prioritize(all_actions);

        let final_action = if quorum_result.consensus_confidence >= 0.5 {
            quorum_result.final_action.clone()
        } else {
            safety_action
        };

        let reason = self
            .response
            .generate_reason(&final_action, &quorum_result, &votes);

        let evidence_records: Vec<EvidenceRecord> = votes
            .iter()
            .map(|vote| {
                self.evidence.create_record(
                    entity_id,
                    &vote.layer,
                    "layer_score",
                    serde_json::json!({"score": vote.score, "action": vote.action.as_str()}),
                    vote.score,
                )
            })
            .collect();

        let evidence_ids: Vec<Uuid> = evidence_records.iter().map(|e| e.id).collect();

        let decision = OracleDecision {
            decision: final_action.clone(),
            confidence: quorum_result.consensus_confidence,
            reason: reason.clone(),
            quorum: quorum_result,
            evidence_ids: evidence_ids.clone(),
            created_at: chrono::Utc::now(),
        };

        let ev_count = evidence_ids.len();
        DecisionResponse {
            entity_id: entity_id.to_string(),
            decision: decision.decision,
            confidence: decision.confidence,
            reason,
            quorum_summary: QuorumSummary {
                final_action: final_action.as_str().to_string(),
                consensus_confidence: decision.confidence,
                votes: votes
                    .into_iter()
                    .map(|v| VoteSummary {
                        layer: v.layer,
                        action: v.action.as_str().to_string(),
                        confidence: v.confidence,
                        reasoning: v.reasoning,
                    })
                    .collect(),
            },
            evidence_count: ev_count,
        }
    }

    pub fn evaluate(&self, entity_id: Uuid, scores: &[(&str, f64)]) -> DecisionResponse {
        let mut identity = None;
        let mut graph = None;
        let mut temporal = None;
        let mut probability = None;
        let mut noise = None;
        let mut threat_vector = None;
        let mut association = None;
        let mut ioc = None;

        for &(name, score) in scores {
            match name {
                "identity" => identity = Some(score),
                "graph" => graph = Some(score),
                "temporal" => temporal = Some(score),
                "probability" => probability = Some(score),
                "habituation" | "noise" => noise = Some(score),
                "threat_vector" => threat_vector = Some(score),
                "association" => association = Some(score),
                "threat_intel" | "ioc" => ioc = Some(score),
                _ => {}
            }
        }

        self.decide(DecisionRequest {
            entity_id,
            identity_score: identity,
            graph_score: graph,
            temporal_score: temporal,
            probability_score: probability,
            noise_score: noise,
            threat_vector_confidence: threat_vector,
            association_strength: association,
            ioc_score: ioc,
        })
    }
}

impl Default for OracleEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decide_all_low() {
        let oracle = OracleEngine::new();
        let request = DecisionRequest {
            entity_id: Uuid::new_v4(),
            identity_score: Some(0.1),
            graph_score: Some(0.1),
            temporal_score: Some(0.1),
            probability_score: Some(0.1),
            noise_score: None,
            threat_vector_confidence: None,
            association_strength: None,
            ioc_score: None,
        };
        let result = oracle.decide(request);
        assert_eq!(result.decision, DecisionAction::Allow);
    }

    #[test]
    fn test_decide_all_high() {
        let oracle = OracleEngine::new();
        let request = DecisionRequest {
            entity_id: Uuid::new_v4(),
            identity_score: Some(0.95),
            graph_score: Some(0.95),
            temporal_score: Some(0.95),
            probability_score: Some(0.95),
            noise_score: None,
            threat_vector_confidence: None,
            association_strength: None,
            ioc_score: None,
        };
        let result = oracle.decide(request);
        assert_eq!(result.decision, DecisionAction::Block);
        assert!(result.confidence > 0.5);
    }

    #[test]
    fn test_decide_mixed() {
        let oracle = OracleEngine::new();
        let request = DecisionRequest {
            entity_id: Uuid::new_v4(),
            identity_score: Some(0.8),
            graph_score: Some(0.6),
            temporal_score: Some(0.3),
            probability_score: Some(0.2),
            noise_score: None,
            threat_vector_confidence: None,
            association_strength: None,
            ioc_score: None,
        };
        let result = oracle.decide(request);
        assert!(!result.reason.is_empty());
        assert!(result.evidence_count > 0);
    }

    #[test]
    fn test_evaluate_scores() {
        let oracle = OracleEngine::new();
        let scores = [
            ("identity", 0.9),
            ("graph", 0.7),
            ("temporal", 0.5),
            ("probability", 0.3),
        ];
        let result = oracle.evaluate(Uuid::new_v4(), &scores);
        assert_eq!(result.quorum_summary.votes.len(), 4);
    }

    #[test]
    fn test_decide_defaults_when_none() {
        let oracle = OracleEngine::new();
        let request = DecisionRequest {
            entity_id: Uuid::new_v4(),
            identity_score: None,
            graph_score: None,
            temporal_score: None,
            probability_score: None,
            noise_score: None,
            threat_vector_confidence: None,
            association_strength: None,
            ioc_score: None,
        };
        let result = oracle.decide(request);
        assert!(result.confidence > 0.0);
    }
}
