use uuid::Uuid;

use kohnex_common::AppError;
use kohnex_messaging::{NatsPublisher, NatsTopics};
use kohnex_models::dna::CreateThreatDna;
use kohnex_models::fingerprint::FingerprintInput;
use kohnex_storage::repository::{CampaignRepository, EntityRepository, ThreatDnaRepository};

use crate::behavior_space::BehaviorSpaceEngine;
use crate::clustering::CampaignClusteringEngine;
use crate::dna::ThreatDnaEngine;
use crate::fingerprint::FingerprintEngine;
use crate::models::{IdentityAnalysisRequest, IdentityAnalysisResponse, SimilarEntity};
use crate::similarity::SimilarityEngine;

#[allow(dead_code)]
pub struct IdentityAnalyzer {
    fingerprint_engine: FingerprintEngine,
    dna_engine: ThreatDnaEngine,
    similarity_engine: SimilarityEngine,
    clustering_engine: CampaignClusteringEngine,
    behavior_engine: BehaviorSpaceEngine,
    entity_repo: EntityRepository,
    dna_repo: ThreatDnaRepository,
    campaign_repo: CampaignRepository,
    publisher: Option<NatsPublisher>,
}

impl IdentityAnalyzer {
    pub fn new(
        entity_repo: EntityRepository,
        dna_repo: ThreatDnaRepository,
        campaign_repo: CampaignRepository,
        publisher: Option<NatsPublisher>,
    ) -> Self {
        let fingerprint_engine = FingerprintEngine::new();
        let behavior_engine = BehaviorSpaceEngine::new();
        let similarity_engine = SimilarityEngine::new();
        let dna_engine = ThreatDnaEngine::new(fingerprint_engine.clone(), behavior_engine.clone());
        let clustering_engine = CampaignClusteringEngine::new(similarity_engine.clone());

        Self {
            fingerprint_engine,
            dna_engine,
            similarity_engine,
            clustering_engine,
            behavior_engine,
            entity_repo,
            dna_repo,
            campaign_repo,
            publisher,
        }
    }

    pub async fn analyze(
        &mut self,
        request: IdentityAnalysisRequest,
    ) -> Result<IdentityAnalysisResponse, AppError> {
        let input = self.to_fingerprint_input(&request);

        let entity = self.entity_repo.find_by_ip(&request.ip_address).await?;

        let (entity_id, is_first_contact) = match entity {
            Some(ref e) => {
                self.entity_repo.update_last_seen(e.id).await?;
                (e.id, false)
            }
            None => {
                let new_entity = self
                    .entity_repo
                    .create(&kohnex_models::entity::CreateEntity {
                        ip_address: request.ip_address.clone(),
                        user_agent: request.user_agent.clone(),
                        request_pattern_hash: None,
                        device_fingerprint: None,
                        metadata: None,
                    })
                    .await?;
                (new_entity.id, true)
            }
        };

        let request_patterns: Vec<String> = request
            .request_path
            .iter()
            .cloned()
            .chain(request.request_method.iter().cloned())
            .collect();

        let timing_data = vec![std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64()];

        let create_dna: CreateThreatDna =
            self.dna_engine
                .build_dna(entity_id, &input, &request_patterns, &timing_data);

        let dna = self.dna_repo.create(&create_dna).await?;

        let behavior_vector =
            self.behavior_engine
                .build_vector(&input, &request_patterns, &timing_data);

        let campaign_result = self
            .clustering_engine
            .assign_to_cluster(entity_id, &behavior_vector);

        let identity_score = self
            .calculate_identity_score(&behavior_vector, entity_id)
            .await;
        let bot_probability = self.calculate_bot_probability(&request, &behavior_vector);
        let novelty_penalty = if is_first_contact { 0.15 } else { 0.0 };
        let risk_score =
            ((identity_score * 0.4) + (bot_probability * 0.6) + novelty_penalty).clamp(0.0, 1.0);

        let (campaign_probability, campaign_id) = match campaign_result {
            (Some(cid), sim) => (sim, Some(cid.to_string())),
            (None, _) => (0.0, None),
        };

        let similar_entities = self
            .find_similar_entities(entity_id, &behavior_vector)
            .await;

        if let Some(ref publisher) = self.publisher {
            let _ = publisher
                .publish_json(
                    NatsTopics::IDENTITY_ANALYZED,
                    &serde_json::json!({
                        "entity_id": entity_id.to_string(),
                        "dna_id": dna.id.to_string(),
                        "identity_score": identity_score,
                        "bot_probability": bot_probability,
                        "risk_score": risk_score,
                    }),
                )
                .await;
        }

        Ok(IdentityAnalysisResponse {
            entity_id: entity_id.to_string(),
            dna_id: dna.id.to_string(),
            identity_score,
            bot_probability,
            campaign_probability,
            campaign_id,
            fingerprint_hash: dna.fingerprint_hash,
            behavior_vector,
            risk_score,
            is_known_attacker: identity_score > 0.7,
            similar_entities,
        })
    }

    fn to_fingerprint_input(&self, request: &IdentityAnalysisRequest) -> FingerprintInput {
        FingerprintInput {
            ip_address: request.ip_address.clone(),
            user_agent: request.user_agent.clone(),
            tls_fingerprint: request.tls_fingerprint.clone(),
            accept_language: request.accept_language.clone(),
            accept_encoding: request.accept_encoding.clone(),
            sec_ch_ua: request.sec_ch_ua.clone(),
            sec_ch_ua_platform: request.sec_ch_ua_platform.clone(),
            device_memory: None,
            hardware_concurrency: None,
        }
    }

    async fn calculate_identity_score(&self, behavior_vector: &[f64], entity_id: Uuid) -> f64 {
        let dnas = match self.dna_repo.find_by_entity(entity_id).await {
            Ok(dnas) => dnas,
            Err(_) => return 0.0,
        };

        if dnas.is_empty() {
            return 0.0;
        }

        let previous_dna = &dnas[0];
        let prev_behavior: Vec<f64> = previous_dna.timing_signature.clone().unwrap_or_default();

        if prev_behavior.is_empty() {
            return 0.3;
        }

        self.similarity_engine
            .cosine_similarity(behavior_vector, &prev_behavior)
    }

    fn calculate_bot_probability(
        &self,
        request: &IdentityAnalysisRequest,
        behavior_vector: &[f64],
    ) -> f64 {
        let mut probability = 0.0;

        if let Some(ref ua) = request.user_agent {
            let ua_lower = ua.to_lowercase();
            if ua_lower.contains("bot")
                || ua_lower.contains("crawler")
                || ua_lower.contains("spider")
            {
                probability += 0.5;
            }
            if ua_lower.contains("python") || ua_lower.contains("curl") {
                probability += 0.4;
            }
            if ua_lower.contains("headless") {
                probability += 0.3;
            }
        }

        if request.ja3_hash.is_none() && request.tls_fingerprint.is_none() {
            probability += 0.1;
        }

        let behavior_risk = behavior_vector.iter().sum::<f64>() / behavior_vector.len() as f64;
        probability += behavior_risk * 0.3;

        probability.clamp(0.0, 1.0)
    }

    async fn find_similar_entities(&self, entity_id: Uuid, behavior: &[f64]) -> Vec<SimilarEntity> {
        let dnas = match self.dna_repo.find_by_entity(entity_id).await {
            Ok(dnas) => dnas,
            Err(_) => return Vec::new(),
        };

        let mut similar = Vec::new();
        for dna in &dnas {
            if let Some(ref timing) = dna.timing_signature {
                let sim = self.similarity_engine.cosine_similarity(behavior, timing);
                if sim > 0.5 {
                    similar.push(SimilarEntity {
                        entity_id: dna.entity_id.to_string(),
                        similarity: sim,
                        risk_score: dna.risk_score,
                    });
                }
            }
        }

        similar.truncate(10);
        similar
    }
}
