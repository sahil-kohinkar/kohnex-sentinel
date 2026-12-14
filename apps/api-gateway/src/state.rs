use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use kohnex_associative_memory::AssociativeMemoryAnalyzer;
use kohnex_common::AppConfig;
use kohnex_graph::GraphAnalyzer;
use kohnex_habituation::HabituationAnalyzer;
use kohnex_identity::IdentityAnalyzer;
use kohnex_oracle::OracleAnalyzer;
use kohnex_probability::ProbabilisticAnalyzer;
use kohnex_prompt_inspector::PromptInspector;
use kohnex_storage::redis::RedisClient;
use kohnex_storage::repository::{
    AuditLogRepository, CampaignRepository, CveRepository, EntityRepository, IocRepository,
    LlmPromptRepository, LlmRuleRepository, MitreRepository, SessionRepository, UserRepository,
    WaitlistRepository, WebhookRepository,
};
use kohnex_temporal::TemporalAnalyzer;
use kohnex_threat_vector::ThreatVectorAnalyzer;
use tokio::sync::Semaphore;

use crate::midware::circuit_breaker::CircuitBreaker;
use crate::midware::rate_limit::RateLimiter;

pub const MAX_PROMPT_LENGTH: usize = 32768;
const PROMPT_CACHE_TTL: std::time::Duration = std::time::Duration::from_secs(60);

pub struct AppState {
    pub config: AppConfig,
    pub analyzer: IdentityAnalyzer,
    pub graph_analyzer: GraphAnalyzer,
    pub temporal_analyzer: TemporalAnalyzer,
    pub probability_analyzer: ProbabilisticAnalyzer,
    pub oracle_analyzer: OracleAnalyzer,
    pub habituation_analyzer: HabituationAnalyzer,
    pub vector_analyzer: ThreatVectorAnalyzer,
    pub associative_memory_analyzer: AssociativeMemoryAnalyzer,
    #[allow(dead_code)]
    pub redis_client: RedisClient,
    #[allow(dead_code)]
    pub session_repo: SessionRepository,
    pub campaign_repo: CampaignRepository,
    pub cve_repo: CveRepository,
    pub entity_repo: EntityRepository,
    pub audit_repo: AuditLogRepository,
    pub ioc_repo: IocRepository,
    pub user_repo: UserRepository,
    pub webhook_repo: WebhookRepository,
    pub mitre_repo: MitreRepository,
    pub llm_prompt_repo: LlmPromptRepository,
    pub llm_rule_repo: LlmRuleRepository,
    pub waitlist_repo: WaitlistRepository,
    pub prompt_inspector: PromptInspector,
    pub rate_limiter: RateLimiter,
    pub auth_rate_limiter: RateLimiter,
    pub identity_rate_limiter: RateLimiter,
    pub llm_rate_limiter: RateLimiter,
    pub waitlist_rate_limiter: RateLimiter,
    pub prompt_cache: HashMap<String, Instant>,
    pub llm_semaphore: Arc<Semaphore>,
    pub llm_circuit_breaker: CircuitBreaker,
    pub nats_client: async_nats::Client,
}

impl AppState {
    pub fn check_prompt_cache(&mut self, hash: &str) -> bool {
        let now = Instant::now();
        self.prompt_cache
            .retain(|_, v| now.duration_since(*v) < PROMPT_CACHE_TTL);
        if self.prompt_cache.contains_key(hash) {
            return true;
        }
        self.prompt_cache.insert(hash.to_string(), now);
        false
    }
}
