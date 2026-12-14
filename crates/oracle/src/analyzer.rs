use kohnex_common::AppError;
use kohnex_messaging::{NatsPublisher, NatsTopics};
use kohnex_storage::repository::{EntityRepository, TemporalRepository, ThreatDnaRepository};

use crate::evidence::EvidenceEngine;
use crate::models::{DecisionRequest, DecisionResponse, EvidenceRequest, EvidenceResponse};
use crate::oracle::OracleEngine;
use crate::response::ResponseEngine;

#[allow(dead_code)]
pub struct OracleAnalyzer {
    oracle: OracleEngine,
    evidence: EvidenceEngine,
    response: ResponseEngine,
    entity_repo: EntityRepository,
    dna_repo: ThreatDnaRepository,
    temporal_repo: TemporalRepository,
    publisher: Option<NatsPublisher>,
}

impl OracleAnalyzer {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        entity_repo: EntityRepository,
        dna_repo: ThreatDnaRepository,
        temporal_repo: TemporalRepository,
        publisher: Option<NatsPublisher>,
    ) -> Self {
        Self {
            oracle: OracleEngine::new(),
            evidence: EvidenceEngine::new(),
            response: ResponseEngine::new(),
            entity_repo,
            dna_repo,
            temporal_repo,
            publisher,
        }
    }

    pub async fn generate_decision(
        &self,
        request: DecisionRequest,
    ) -> Result<DecisionResponse, AppError> {
        let entity = self.entity_repo.find_by_id(request.entity_id).await?;
        let histories = self
            .temporal_repo
            .get_risk_history(request.entity_id, 50)
            .await?;
        let dnas = self.dna_repo.find_by_entity(request.entity_id).await?;

        let identity_score = request.identity_score.unwrap_or(entity.risk_score);
        let graph_score = request.graph_score.unwrap_or_else(|| {
            if dnas.is_empty() {
                0.5
            } else {
                dnas.iter().map(|d| d.risk_score).sum::<f64>() / dnas.len() as f64
            }
        });
        let temporal_score = request.temporal_score.unwrap_or_else(|| {
            if histories.is_empty() {
                0.5
            } else {
                histories.iter().map(|h| h.risk_score).sum::<f64>() / histories.len() as f64
            }
        });
        let probability_score = request
            .probability_score
            .unwrap_or_else(|| (identity_score + graph_score + temporal_score) / 3.0);

        let enriched_request = DecisionRequest {
            entity_id: request.entity_id,
            identity_score: Some(identity_score),
            graph_score: Some(graph_score),
            temporal_score: Some(temporal_score),
            probability_score: Some(probability_score),
            noise_score: request.noise_score,
            threat_vector_confidence: request.threat_vector_confidence,
            association_strength: request.association_strength,
            ioc_score: request.ioc_score,
        };

        let response = self.oracle.decide(enriched_request);

        if let Some(ref publisher) = self.publisher {
            let _ = publisher
                .publish_json(
                    NatsTopics::DECISION_GENERATED,
                    &serde_json::json!({
                        "entity_id": request.entity_id.to_string(),
                        "decision": response.decision.as_str(),
                        "confidence": response.confidence,
                        "reason": response.reason,
                    }),
                )
                .await;
        }

        self.response
            .log_decision(&response.decision, &entity.id.to_string(), &response.reason);

        Ok(response)
    }

    pub async fn preserve_evidence(
        &self,
        request: EvidenceRequest,
    ) -> Result<EvidenceResponse, AppError> {
        let _entity = self.entity_repo.find_by_id(request.entity_id).await?;

        let record = self.evidence.create_record(
            request.entity_id,
            &request.source_layer,
            &request.evidence_type,
            request.evidence_data,
            request.score,
        );

        if let Some(ref publisher) = self.publisher {
            let _ = publisher
                .publish_json(
                    NatsTopics::EVIDENCE_CREATED,
                    &serde_json::json!({
                        "entity_id": request.entity_id.to_string(),
                        "evidence_id": record.id.to_string(),
                        "source_layer": record.source_layer,
                        "evidence_type": record.evidence_type,
                        "score": record.score,
                    }),
                )
                .await;
        }

        Ok(EvidenceResponse {
            id: record.id,
            entity_id: record.entity_id,
            source_layer: record.source_layer,
            evidence_type: record.evidence_type,
            score: record.score,
            preserved_at: record.timestamp,
        })
    }
}
