use kohnex_models::dna::CreateThreatDna;
use kohnex_models::fingerprint::FingerprintInput;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::behavior_space::BehaviorSpaceEngine;
use crate::fingerprint::FingerprintEngine;

#[derive(Clone)]
pub struct ThreatDnaEngine {
    fingerprint_engine: FingerprintEngine,
    behavior_engine: BehaviorSpaceEngine,
}

impl ThreatDnaEngine {
    pub fn new(
        fingerprint_engine: FingerprintEngine,
        behavior_engine: BehaviorSpaceEngine,
    ) -> Self {
        Self {
            fingerprint_engine,
            behavior_engine,
        }
    }

    pub fn build_dna(
        &self,
        entity_id: Uuid,
        input: &FingerprintInput,
        request_patterns: &[String],
        timing_data: &[f64],
    ) -> CreateThreatDna {
        let fingerprint = self.fingerprint_engine.generate(input);
        let fp_hash = self.fingerprint_engine.hash_fingerprint(&fingerprint);

        let behavior_vector =
            self.behavior_engine
                .build_vector(input, request_patterns, timing_data);
        let behavior_hash = self.hash_behavior(&behavior_vector);

        let request_pattern_hash = if request_patterns.is_empty() {
            None
        } else {
            Some(self.hash_request_patterns(request_patterns))
        };

        let headers_hash = input
            .accept_language
            .as_ref()
            .map(|_| self.fingerprint_engine.hash_headers(input));

        CreateThreatDna {
            entity_id,
            fingerprint_hash: fp_hash.full_hash,
            behavior_hash,
            request_pattern_hash,
            tls_fingerprint: input.tls_fingerprint.clone(),
            ja3_hash: fp_hash.tls_hash,
            headers_hash,
            timing_signature: Some(timing_data.to_vec()),
        }
    }

    fn hash_behavior(&self, vector: &[f64]) -> String {
        let mut hasher = Sha256::new();
        for &val in vector {
            hasher.update(val.to_ne_bytes());
        }
        format!("bhv_{:x}", hasher.finalize())
    }

    fn hash_request_patterns(&self, patterns: &[String]) -> String {
        let mut hasher = Sha256::new();
        for p in patterns {
            hasher.update(p.as_bytes());
        }
        format!("req_{:x}", hasher.finalize())
    }
}
