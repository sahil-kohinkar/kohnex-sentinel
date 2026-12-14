export interface HealthResponse {
  status: string;
  version: string;
  uptime: number;
}

export interface SimilarEntity {
  entity_id: string;
  similarity: number;
  match_type: string;
}

export interface IdentityAnalysisRequest {
  ip_address: string;
  user_agent: string;
  entity_id?: string;
  metadata?: Record<string, unknown>;
}

export interface IdentityAnalysisResponse {
  risk_score: number;
  confidence: number;
  is_anomalous: boolean;
  similar_entities: SimilarEntity[];
  risk_factors: string[];
  classification: string;
}

export interface CentralityScore {
  node_id: string;
  label: string;
  degree: number;
  betweenness: number;
  pagerank: number;
}

export interface GraphBuildRequest {
  entity_id: string;
  session_id?: string;
  campaign_id?: string;
  depth?: number;
}

export interface GraphBuildResponse {
  graph_score: number;
  campaign_id: string | null;
  attack_path: string | null;
  node_count: number;
  edge_count: number;
  centrality_scores: CentralityScore[];
  top_risk_nodes: string[];
}

export interface GraphAnalysisResponse {
  graph_score: number;
  campaign_id: string | null;
  attack_path: string | null;
  node_count: number;
  edge_count: number;
  centrality_scores: CentralityScore[];
  top_risk_nodes: string[];
}

export interface ForecastPoint {
  timestamp: string;
  value: number;
  confidence_upper: number;
  confidence_lower: number;
}

export interface FutureRiskScore {
  timestamp: string;
  probability: number;
  severity: string;
}

export interface AttackChain {
  chain: string[];
  probability: number;
  stages: string[];
}

export interface TemporalAnalysisRequest {
  entity_id: string;
  lookback_hours?: number;
  forecast_hours?: number;
}

export interface TemporalAnalysisResponse {
  entity_id: string;
  current_score: number;
  trend: string;
  forecast: ForecastPoint[];
  future_risk_scores: FutureRiskScore[];
  attack_chains: AttackChain[];
}

export interface ProbabilityAnalysisRequest {
  entity_id: string;
  threat_type?: string;
  include_explainability?: boolean;
}

export interface ExplainableAssessment {
  factor: string;
  contribution: number;
  description: string;
}

export interface RiskAssessmentResult {
  scenario: string;
  probability: number;
  impact: string;
  explainability: ExplainableAssessment[];
}

export interface ProbabilityAnalysisResponse {
  entity_id: string;
  overall_probability: number;
  confidence: number;
  assessments: RiskAssessmentResult[];
}

export interface RiskAssessmentRequest {
  entity_id: string;
  horizon_hours?: number;
  include_markov?: boolean;
}

export interface MarkovState {
  state: string;
  probability: number;
  transition_from: string;
}

export interface RiskAssessmentResponse {
  entity_id: string;
  current_risk: number;
  projected_risk: number;
  confidence: number;
  markov_chain: MarkovState[];
}

export interface DecisionRequest {
  entity_id: string;
  risk_score: number;
  anomaly_score: number;
  threat_score: number;
  context?: Record<string, unknown>;
}

export interface VoteSummary {
  voter: string;
  vote: string;
  weight: number;
  rationale: string;
}

export interface QuorumSummary {
  total_votes: number;
  consensus: string;
  confidence: number;
  participation_rate: number;
}

export interface DecisionResponse {
  decision: string;
  confidence: number;
  reasoning: string;
  quorum: QuorumSummary;
  votes: VoteSummary[];
}

export interface EvidenceRequest {
  entity_id: string;
  evidence_type: string;
  data: Record<string, unknown>;
  chain_of_custody?: string[];
}

export interface EvidenceResponse {
  preserved: boolean;
  hash: string;
  timestamp: string;
  chain_of_custody: string[];
}

export interface HabituationEvaluateRequest {
  pattern_hash: string;
  risk_score: number;
  event_count: number;
}

export interface NoiseResult {
  noise_score: number;
  suppress: boolean;
  confidence: number;
}

export interface RegisterPatternRequest {
  pattern_hash: string;
  risk_score: number;
}

export interface RegisterPatternResponse {
  status: string;
}

export interface PatternStatsResponse {
  occurrence_count: number;
  suppression_score: number;
  confidence: number;
}

export interface VectorPredictRequest {
  current_node: string;
  depth: number;
}

export interface VectorPrediction {
  predicted_target: string;
  confidence: number;
  path_length: number;
}

export interface VectorPathResponse {
  nodes: string[];
}

export interface NeighborInfo {
  node: string;
  weight: number;
}

export interface NeighborsResponse {
  neighbors: NeighborInfo[];
}

export interface LearnPatternRequest {
  attack_type: string;
  event_sequence: string[];
}

export interface LearnPatternResponse {
  status: string;
  pattern_id: string;
}

export interface QueryPatternRequest {
  event_sequence: string[];
}

export interface AssociationResult {
  attack_type: string;
  confidence: number;
  association_strength: number;
}

export interface AssociationStatsResponse {
  frequency: number;
  association_strength: number;
  confidence: number;
}

export interface EntityRecord {
  id: string;
  ip_address: string;
  user_agent: string | null;
  risk_score: number;
  first_seen: string;
  last_seen: string;
  metadata: Record<string, unknown>;
}

export interface ErrorResponse {
  error: string;
  code?: number;
  details?: string;
}

export interface AuthResponse {
  token: string;
  user: UserProfile;
}

export interface UserProfile {
  id: string;
  email: string;
  display_name: string;
  role: string;
}

export interface SearchResults {
  entities: EntityRecord[];
  iocs: ThreatIntelIocRow[];
  campaigns: CampaignRecord[];
}

export interface CampaignRecord {
  id: string;
  name: string | null;
  campaign_type: string | null;
  risk_score: number;
  entity_count: number;
  first_detected: string;
  last_detected: string;
  is_active: boolean;
}

export interface CveMappingRow {
  id: string;
  ioc_id: string | null;
  cve_id: string;
  description: string | null;
  cvss_score: number | null;
  severity: string | null;
  affected_product: string | null;
  vector_string: string | null;
  matched_at: string;
}

export interface AuditLogRow {
  id: string;
  entity_id: string | null;
  action: string;
  resource: string;
  details: Record<string, unknown> | null;
  ip_address: string | null;
  user_agent: string | null;
  actor_type: string;
  actor_id: string | null;
  created_at: string;
}

export interface LlmAnalyzeRequest {
  prompt: string;
  user_id?: string;
  model?: string;
}

export interface LlmAnalyzeResponse {
  risk_score: number;
  decision: string;
  confidence: number;
  findings: LlmFinding[];
  latency_ms: number;
}

export interface LlmFinding {
  detector: string;
  pattern: string;
  severity: string;
  confidence: number;
  snippet: string;
}

export interface LlmPromptLogRow {
  id: string;
  user_id: string | null;
  prompt_hash: string;
  prompt_preview: string | null;
  risk_score: number;
  decision: string;
  confidence: number;
  findings: LlmFinding[] | null;
  latency_ms: number;
  model: string | null;
  token_count: number | null;
  created_at: string;
}

export interface LlmPromptStats {
  total: number;
  blocked: number;
  escalated: number;
  high_risk: number;
}

export interface LlmSecurityRuleRow {
  id: string;
  rule_type: string;
  pattern: string;
  action: string;
  severity: string;
  description: string | null;
  enabled: boolean;
  created_at: string;
}

export interface LlmCreateRuleRequest {
  rule_type: string;
  pattern: string;
  action: string;
  severity: string;
  description?: string;
}

export interface ThreatIntelIocRow {
  id: string;
  indicator_type: string;
  indicator_value: string;
  confidence: number;
  severity: string;
  source: string;
  description: string | null;
  first_seen: string;
  last_seen: string;
  expires_at: string | null;
  tags: string[] | null;
  active: boolean;
}
