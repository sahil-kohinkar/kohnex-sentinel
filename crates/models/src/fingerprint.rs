use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fingerprint {
    pub ip_address: String,
    pub user_agent: Option<String>,
    pub tls_fingerprint: Option<String>,
    pub ja3_hash: Option<String>,
    pub header_hash: Option<String>,
    pub device_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FingerprintInput {
    pub ip_address: String,
    pub user_agent: Option<String>,
    pub tls_fingerprint: Option<String>,
    pub accept_language: Option<String>,
    pub accept_encoding: Option<String>,
    pub sec_ch_ua: Option<String>,
    pub sec_ch_ua_platform: Option<String>,
    pub device_memory: Option<f64>,
    pub hardware_concurrency: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FingerprintHash {
    pub full_hash: String,
    pub ip_hash: String,
    pub agent_hash: String,
    pub tls_hash: Option<String>,
}
