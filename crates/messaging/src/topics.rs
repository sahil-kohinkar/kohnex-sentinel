pub struct NatsTopics;

impl NatsTopics {
    pub const THREAT_CREATED: &'static str = "threat.created";
    pub const RISK_UPDATED: &'static str = "risk.updated";
    pub const CAMPAIGN_DETECTED: &'static str = "campaign.detected";
    pub const DECISION_GENERATED: &'static str = "decision.generated";
    pub const EVIDENCE_CREATED: &'static str = "evidence.created";
    pub const IDENTITY_ANALYZED: &'static str = "identity.analyzed";
}
