use utoipa::OpenApi;

use crate::routes::auth::{AuthResponse, LoginRequest, RegisterRequest, UserProfile};
use crate::routes::cve::{CreateCveMappingParams, CveSearchParams, ListParams};
use crate::routes::llm_gateway::{
    AnalyzeRequest, AnalyzeResponse, BlockedResponse, ChatCompletionRequest,
    ChatCompletionResponse, ChatMessage, CreateRuleRequest, SecurityScanResult,
};
use crate::routes::mitre::{EntityQuery, MapRequest};
use crate::routes::retention_settings::RetentionConfig;
use crate::routes::search::{SearchParams, SearchResults};
use crate::routes::webhooks::CreateWebhookRequest;
use kohnex_associative_memory::models::{
    AssociationMemory, AssociationResult, AssociationStatsResponse, EventSequence,
    LearnPatternRequest, LearnPatternResponse, QueryPatternRequest,
};
use kohnex_graph::models::{
    AttackPath, CentralityScore, EntityGraph, GraphAnalysisResponse, GraphBuildRequest, GraphEdge,
    GraphNode, NodeType, RelationshipResult,
};
use kohnex_habituation::models::{
    HabituationInput, HabituationPattern, NoiseResult, PatternStatsResponse,
    RegisterPatternRequest, RegisterPatternResponse,
};
use kohnex_identity::models::{IdentityAnalysisRequest, IdentityAnalysisResponse, SimilarEntity};
use kohnex_oracle::models::{
    DecisionAction, DecisionRequest, DecisionResponse, EvidenceRecord, EvidenceRequest,
    EvidenceResponse, LayerVote, OracleDecision, QuorumResult, QuorumSummary, VoteSummary,
};
use kohnex_probability::models::{
    CalculationDetails, CombinedRiskRequest, ExplainableAssessment, MarkovState,
    ProbabilityAnalysisRequest, ProbabilityAnalysisResponse, RiskAssessment, RiskAssessmentRequest,
    RiskAssessmentResponse, RiskFactorDetail, RiskScoreRecord,
};
use kohnex_storage::repository::{
    CreateIoc, CveMappingRow, ThreatIntelIocRow, ThreatIntelMatchRow,
};
use kohnex_temporal::models::{
    AttackChain, AttackStage, ForecastPoint, FutureRiskScore, MemoryQuery, MemoryRecord,
    PredictionResult, RiskFactor, TemporalAnalysisRequest, TemporalAnalysisResponse,
};
use kohnex_threat_vector::models::{
    NeighborInfo, NeighborsResponse, ThreatEdge, ThreatNode, ThreatVector, VectorPathResponse,
    VectorPredictRequest, VectorPrediction,
};

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::routes::identity::health_check,
        crate::routes::identity::analyze_identity,
        crate::routes::graph::build_graph,
        crate::routes::graph::analyze_graph,
        crate::routes::temporal::analyze_temporal,
        crate::routes::temporal::get_predictions,
        crate::routes::probability::analyze_probability,
        crate::routes::probability::calculate_risk,
        crate::routes::oracle::generate_decision,
        crate::routes::oracle::preserve_evidence,
        crate::routes::habituation::evaluate_noise,
        crate::routes::habituation::register_pattern,
        crate::routes::habituation::pattern_stats,
        crate::routes::vector::predict_vector,
        crate::routes::vector::get_vector_path,
        crate::routes::vector::get_neighbors,
        crate::routes::association::learn_pattern,
        crate::routes::association::query_pattern,
        crate::routes::association::get_association_stats,
        // Newly documented routes
        crate::routes::cve::search_cve,
        crate::routes::cve::list_cve_mappings,
        crate::routes::cve::create_cve_mapping,
        crate::routes::cve::delete_cve_mapping,
        crate::routes::cve::list_cve_by_ioc,
        crate::routes::search::search,
        crate::routes::auth::register,
        crate::routes::auth::login,
        crate::routes::auth::me,
        crate::routes::threat_intel::list_iocs,
        crate::routes::threat_intel::ingest_ioc,
        crate::routes::threat_intel::ingest_iocs_bulk,
        crate::routes::threat_intel::delete_ioc,
        crate::routes::threat_intel::lookup_ioc,
        crate::routes::threat_intel::list_matches,
        crate::routes::export::export_csv,
        // Remaining documented routes
        crate::routes::identity::detailed_health,
        crate::routes::identity::list_entities,
        crate::routes::identity::enrich_geolocation,
        crate::routes::alerts::list_alerts,
        crate::routes::alerts::recent_alerts,
        crate::routes::alerts::count_alerts,
        crate::routes::webhooks::list_webhooks,
        crate::routes::webhooks::create_webhook,
        crate::routes::webhooks::delete_webhook,
        crate::routes::webhooks::toggle_webhook,
        crate::routes::mitre::list_ttps,
        crate::routes::mitre::list_mappings,
        crate::routes::mitre::create_mapping,
        crate::routes::mitre::delete_mapping,
        crate::routes::retention_settings::get_retention_config,
        // LLM Gateway
        crate::routes::llm_gateway::analyze_prompt,
        crate::routes::llm_gateway::list_logs,
        crate::routes::llm_gateway::get_stats,
        crate::routes::llm_gateway::list_rules,
        crate::routes::llm_gateway::create_rule,
        crate::routes::llm_gateway::delete_rule,
        crate::routes::llm_gateway::toggle_rule,
        crate::routes::llm_gateway::chat_completions,
    ),
    components(
        schemas(
            // Identity
            IdentityAnalysisRequest,
            IdentityAnalysisResponse,
            SimilarEntity,
            // Graph
            AttackPath,
            CentralityScore,
            EntityGraph,
            GraphAnalysisResponse,
            GraphBuildRequest,
            GraphEdge,
            GraphNode,
            NodeType,
            RelationshipResult,
            // Temporal
            AttackChain,
            AttackStage,
            ForecastPoint,
            FutureRiskScore,
            MemoryQuery,
            MemoryRecord,
            PredictionResult,
            RiskFactor,
            TemporalAnalysisRequest,
            TemporalAnalysisResponse,
            // Probability
            CalculationDetails,
            CombinedRiskRequest,
            ExplainableAssessment,
            MarkovState,
            ProbabilityAnalysisRequest,
            ProbabilityAnalysisResponse,
            RiskAssessment,
            RiskAssessmentRequest,
            RiskAssessmentResponse,
            RiskFactorDetail,
            RiskScoreRecord,
            // Oracle
            DecisionAction,
            DecisionRequest,
            DecisionResponse,
            EvidenceRequest,
            EvidenceResponse,
            EvidenceRecord,
            LayerVote,
            OracleDecision,
            QuorumResult,
            QuorumSummary,
            VoteSummary,
            // Habituation
            HabituationInput,
            HabituationPattern,
            NoiseResult,
            PatternStatsResponse,
            RegisterPatternRequest,
            RegisterPatternResponse,
            // Threat Vector
            NeighborInfo,
            NeighborsResponse,
            ThreatEdge,
            ThreatNode,
            ThreatVector,
            VectorPathResponse,
            VectorPrediction,
            VectorPredictRequest,
            // Association
            AssociationMemory,
            AssociationResult,
            AssociationStatsResponse,
            EventSequence,
            LearnPatternRequest,
            LearnPatternResponse,
            QueryPatternRequest,
            // CVE
            CveMappingRow,
            CveSearchParams,
            CreateCveMappingParams,
            ListParams,
            // Search
            SearchParams,
            SearchResults,
            // Auth
            RegisterRequest,
            LoginRequest,
            AuthResponse,
            UserProfile,
            // Threat Intel
            ThreatIntelIocRow,
            ThreatIntelMatchRow,
            CreateIoc,
            // Webhooks
            CreateWebhookRequest,
            // MITRE
            MapRequest,
            EntityQuery,
            // Settings
            RetentionConfig,
            // LLM Gateway
            AnalyzeRequest,
            AnalyzeResponse,
            CreateRuleRequest,
            ChatMessage,
            ChatCompletionRequest,
            ChatCompletionResponse,
            BlockedResponse,
            SecurityScanResult,
        )
    ),
    tags(
        (name = "health", description = "Health check endpoints"),
        (name = "identity", description = "Identity intelligence analysis"),
        (name = "graph", description = "Collective intelligence graph analysis"),
        (name = "temporal", description = "Temporal intelligence analysis"),
        (name = "probability", description = "Probabilistic risk assessment"),
        (name = "oracle", description = "Autonomous decision engine"),
        (name = "habituation", description = "Rotifer habituation noise filtering"),
        (name = "vector", description = "Copepod threat vector prediction"),
        (name = "association", description = "Nematode associative memory"),
        // New tags
        (name = "cve", description = "CVE search and mapping"),
        (name = "search", description = "Global search across entities, IOCs, campaigns"),
        (name = "auth", description = "User authentication and profile"),
        (name = "threat-intel", description = "Threat intelligence IOC management"),
        (name = "export", description = "CSV export for audit trails, IOCs, campaigns"),
        (name = "webhooks", description = "Webhook endpoint management"),
        (name = "mitre", description = "MITRE ATT&CK framework mapping"),
        (name = "alerts", description = "Alert and audit log queries"),
        (name = "settings", description = "Platform settings and configuration"),
        (name = "llm-gateway", description = "LLM Security Gateway"),
    ),
)]
pub struct ApiDoc;
