use kohnex_models::fingerprint::{Fingerprint, FingerprintHash, FingerprintInput};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

#[derive(Clone)]
pub struct FingerprintEngine;

impl FingerprintEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn generate(&self, input: &FingerprintInput) -> Fingerprint {
        let header_hash = self.hash_headers(input);
        let tls_hash = input.tls_fingerprint.as_ref().map(|t| self.hash_sha256(t));
        let device_id = self.generate_device_id(input);

        Fingerprint {
            ip_address: input.ip_address.clone(),
            user_agent: input.user_agent.clone(),
            tls_fingerprint: input.tls_fingerprint.clone(),
            ja3_hash: tls_hash.clone(),
            header_hash: Some(header_hash.clone()),
            device_id: Some(device_id),
        }
    }

    pub fn hash_fingerprint(&self, fingerprint: &Fingerprint) -> FingerprintHash {
        let ip_hash = self.hash_sha256(&fingerprint.ip_address);
        let agent_hash = fingerprint
            .user_agent
            .as_ref()
            .map(|ua| self.hash_sha256(ua))
            .unwrap_or_default();
        let tls_hash = fingerprint
            .tls_fingerprint
            .as_ref()
            .map(|t| self.hash_sha256(t));

        let mut hasher = Sha256::new();
        hasher.update(ip_hash.as_bytes());
        hasher.update(agent_hash.as_bytes());
        if let Some(ref th) = tls_hash {
            hasher.update(th.as_bytes());
        }
        let full_hash = format!("{:x}", hasher.finalize());

        FingerprintHash {
            full_hash,
            ip_hash,
            agent_hash,
            tls_hash,
        }
    }

    pub fn hash_headers(&self, input: &FingerprintInput) -> String {
        let mut normalized = BTreeMap::new();
        if let Some(ref lang) = input.accept_language {
            normalized.insert("accept-language", lang.as_str());
        }
        if let Some(ref enc) = input.accept_encoding {
            normalized.insert("accept-encoding", enc.as_str());
        }
        if let Some(ref ua) = input.sec_ch_ua {
            normalized.insert("sec-ch-ua", ua.as_str());
        }
        if let Some(ref plat) = input.sec_ch_ua_platform {
            normalized.insert("sec-ch-ua-platform", plat.as_str());
        }

        let canonical: String = normalized
            .into_iter()
            .map(|(k, v)| format!("{k}:{v}"))
            .collect::<Vec<_>>()
            .join("|");

        self.hash_sha256(&canonical)
    }

    pub fn hash_sha256(&self, input: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(input.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    pub fn generate_device_id(&self, input: &FingerprintInput) -> String {
        let mut hasher = Sha256::new();
        hasher.update(input.ip_address.as_bytes());
        if let Some(ref ua) = input.user_agent {
            hasher.update(ua.as_bytes());
        }
        if let Some(ref mem) = input.device_memory {
            hasher.update(mem.to_ne_bytes());
        }
        if let Some(ref cores) = input.hardware_concurrency {
            hasher.update(cores.to_ne_bytes());
        }
        format!("dev_{:x}", hasher.finalize())
    }
}

impl Default for FingerprintEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kohnex_models::fingerprint::FingerprintInput;

    fn test_input() -> FingerprintInput {
        FingerprintInput {
            ip_address: "192.168.1.1".into(),
            user_agent: Some("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".into()),
            tls_fingerprint: Some("769,47-53-5-10-161-22-23-24,29-23-24-25-256-257,0".into()),
            accept_language: Some("en-US,en;q=0.9".into()),
            accept_encoding: Some("gzip, deflate, br".into()),
            sec_ch_ua: Some("\"Chromium\";v=\"122\", \"Not(A:Brand\";v=\"24\"".into()),
            sec_ch_ua_platform: Some("Windows".into()),
            device_memory: Some(8.0),
            hardware_concurrency: Some(8),
        }
    }

    #[test]
    fn test_generates_fingerprint() {
        let engine = FingerprintEngine::new();
        let fp = engine.generate(&test_input());
        assert_eq!(fp.ip_address, "192.168.1.1");
        assert!(fp.user_agent.is_some());
        assert!(fp.tls_fingerprint.is_some());
        assert!(fp.device_id.is_some());
    }

    #[test]
    fn test_hash_fingerprint_produces_consistent_output() {
        let engine = FingerprintEngine::new();
        let fp = engine.generate(&test_input());
        let hash1 = engine.hash_fingerprint(&fp);
        let hash2 = engine.hash_fingerprint(&fp);
        assert_eq!(hash1.full_hash, hash2.full_hash);
        assert!(!hash1.full_hash.is_empty());
        assert!(!hash1.ip_hash.is_empty());
        assert!(!hash1.agent_hash.is_empty());
    }

    #[test]
    fn test_different_ips_produce_different_hashes() {
        let engine = FingerprintEngine::new();
        let input_a = test_input();
        let mut input_b = test_input();
        input_b.ip_address = "10.0.0.1".into();

        let fp_a = engine.generate(&input_a);
        let fp_b = engine.generate(&input_b);
        let hash_a = engine.hash_fingerprint(&fp_a);
        let hash_b = engine.hash_fingerprint(&fp_b);
        assert_ne!(hash_a.full_hash, hash_b.full_hash);
    }

    #[test]
    fn test_generate_device_id_consistency() {
        let engine = FingerprintEngine::new();
        let id1 = engine.generate_device_id(&test_input());
        let id2 = engine.generate_device_id(&test_input());
        assert_eq!(id1, id2);
        assert!(id1.starts_with("dev_"));
    }

    #[test]
    fn test_hash_headers() {
        let engine = FingerprintEngine::new();
        let hash = engine.hash_headers(&test_input());
        assert!(!hash.is_empty());
        assert!(hash.len() == 64);
    }

    #[test]
    fn test_sha256_output_length() {
        let engine = FingerprintEngine::new();
        let hash = engine.hash_sha256("test");
        assert_eq!(hash.len(), 64);
    }
}
