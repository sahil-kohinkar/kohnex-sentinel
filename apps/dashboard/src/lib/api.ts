import type {
  HealthResponse,
  IdentityAnalysisRequest,
  IdentityAnalysisResponse,
  LlmAnalyzeRequest,
  LlmAnalyzeResponse,
  LlmPromptLogRow,
  LlmPromptStats,
  LlmSecurityRuleRow,
  LlmCreateRuleRequest,
  GraphBuildRequest,
  GraphBuildResponse,
  GraphAnalysisResponse,
  TemporalAnalysisRequest,
  TemporalAnalysisResponse,
  ProbabilityAnalysisRequest,
  ProbabilityAnalysisResponse,
  RiskAssessmentRequest,
  RiskAssessmentResponse,
  DecisionRequest,
  DecisionResponse,
  EvidenceRequest,
  EvidenceResponse,
  HabituationEvaluateRequest,
  NoiseResult,
  RegisterPatternRequest,
  RegisterPatternResponse,
  PatternStatsResponse,
  VectorPredictRequest,
  VectorPrediction,
  VectorPathResponse,
  NeighborsResponse,
  LearnPatternRequest,
  LearnPatternResponse,
  QueryPatternRequest,
  AssociationResult,
  AssociationStatsResponse,
  EntityRecord,
  ErrorResponse,
  AuthResponse,
  UserProfile,
  SearchResults,
  CveMappingRow,
  AuditLogRow,
} from './types';

const API_BASE = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';

class ApiError extends Error {
  status: number;
  details: string;

  constructor(message: string, status: number, details: string = '') {
    super(message);
    this.name = 'ApiError';
    this.status = status;
    this.details = details;
  }
}

const API_KEY = process.env.NEXT_PUBLIC_API_KEY;

export function getAuthToken(): string | null {
  if (typeof window === 'undefined') return null;
  return localStorage.getItem('kohnex_token');
}

async function fetchApi<T>(path: string, options?: RequestInit): Promise<T> {
  const url = `${API_BASE}${path}`;
  const headers: Record<string, string> = { 'Content-Type': 'application/json' };
  const token = getAuthToken();
  if (token) {
    headers['Authorization'] = `Bearer ${token}`;
  } else if (API_KEY) {
    headers['X-API-Key'] = API_KEY;
  }
  const res = await fetch(url, {
    headers: { ...headers, ...options?.headers },
    ...options,
  });

  if (!res.ok) {
    let errorBody: ErrorResponse | undefined;
    try {
      errorBody = await res.json();
    } catch {
      // ignore parse failure
    }
    throw new ApiError(
      errorBody?.error || `Request failed with status ${res.status}`,
      res.status,
      errorBody?.details || '',
    );
  }

  return res.json() as Promise<T>;
}

export async function healthCheck(): Promise<HealthResponse> {
  return fetchApi<HealthResponse>('/health');
}

export async function listEntities(limit = 50, offset = 0): Promise<EntityRecord[]> {
  return fetchApi<EntityRecord[]>(`/entities?limit=${limit}&offset=${offset}`);
}

export async function analyzeIdentity(
  data: IdentityAnalysisRequest,
): Promise<IdentityAnalysisResponse> {
  return fetchApi<IdentityAnalysisResponse>('/identity/analyze', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function buildGraph(
  data: GraphBuildRequest,
): Promise<GraphBuildResponse> {
  return fetchApi<GraphBuildResponse>('/graph/build', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function analyzeGraph(): Promise<GraphAnalysisResponse> {
  return fetchApi<GraphAnalysisResponse>('/graph/analyze');
}

export async function analyzeTemporal(
  data: TemporalAnalysisRequest,
): Promise<TemporalAnalysisResponse> {
  return fetchApi<TemporalAnalysisResponse>('/temporal/analyze', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function getPredictions(): Promise<TemporalAnalysisResponse> {
  return fetchApi<TemporalAnalysisResponse>('/temporal/predictions');
}

export async function analyzeProbability(
  data: ProbabilityAnalysisRequest,
): Promise<ProbabilityAnalysisResponse> {
  return fetchApi<ProbabilityAnalysisResponse>('/probability/analyze', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function calculateRisk(
  data: RiskAssessmentRequest,
): Promise<RiskAssessmentResponse> {
  return fetchApi<RiskAssessmentResponse>('/risk/calculate', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function generateDecision(
  data: DecisionRequest,
): Promise<DecisionResponse> {
  return fetchApi<DecisionResponse>('/decision/generate', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function preserveEvidence(
  data: EvidenceRequest,
): Promise<EvidenceResponse> {
  return fetchApi<EvidenceResponse>('/evidence/preserve', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function evaluateNoise(
  data: HabituationEvaluateRequest,
): Promise<NoiseResult> {
  return fetchApi<NoiseResult>('/habituation/evaluate', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function registerPattern(
  data: RegisterPatternRequest,
): Promise<RegisterPatternResponse> {
  return fetchApi<RegisterPatternResponse>('/habituation/register', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function getPatternStats(
  patternHash: string,
): Promise<PatternStatsResponse> {
  return fetchApi<PatternStatsResponse>(
    `/habituation/${encodeURIComponent(patternHash)}`,
  );
}

export async function predictVector(
  data: VectorPredictRequest,
): Promise<VectorPrediction> {
  return fetchApi<VectorPrediction>('/vector/predict', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function getVectorPath(
  nodeId: string,
): Promise<VectorPathResponse> {
  return fetchApi<VectorPathResponse>(`/vector/path/${encodeURIComponent(nodeId)}`);
}

export async function getNeighbors(
  nodeId: string,
): Promise<NeighborsResponse> {
  return fetchApi<NeighborsResponse>(
    `/vector/neighbors/${encodeURIComponent(nodeId)}`,
  );
}

export async function learnPattern(
  data: LearnPatternRequest,
): Promise<LearnPatternResponse> {
  return fetchApi<LearnPatternResponse>('/association/learn', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function queryPattern(
  data: QueryPatternRequest,
): Promise<AssociationResult> {
  return fetchApi<AssociationResult>('/association/query', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function getAssociationStats(
  patternId: string,
): Promise<AssociationStatsResponse> {
  return fetchApi<AssociationStatsResponse>(
    `/association/${encodeURIComponent(patternId)}`,
  );
}

export async function login(email: string, password: string): Promise<AuthResponse> {
  return fetchApi<AuthResponse>('/auth/login', {
    method: 'POST',
    body: JSON.stringify({ email, password }),
  });
}

export async function register(
  email: string,
  password: string,
  displayName: string,
  role: string,
): Promise<AuthResponse> {
  return fetchApi<AuthResponse>('/auth/register', {
    method: 'POST',
    body: JSON.stringify({ email, password, display_name: displayName, role }),
  });
}

export async function getMe(): Promise<UserProfile> {
  return fetchApi<UserProfile>('/auth/me');
}

export async function searchCve(q: string): Promise<Record<string, unknown>> {
  return fetchApi<Record<string, unknown>>(`/cve/search?q=${encodeURIComponent(q)}`);
}

export async function listCveMappings(limit = 50, offset = 0): Promise<CveMappingRow[]> {
  return fetchApi<CveMappingRow[]>(`/cve/mappings?limit=${limit}&offset=${offset}`);
}

export async function createCveMapping(iocId: string | null, cveId: string, description: string | null, cvssScore: number | null, severity: string | null, affectedProduct: string | null): Promise<CveMappingRow> {
  return fetchApi<CveMappingRow>('/cve/mappings', {
    method: 'POST',
    body: JSON.stringify({
      ioc_id: iocId,
      cve_id: cveId,
      description,
      cvss_score: cvssScore,
      severity,
      affected_product: affectedProduct,
    }),
  });
}

export async function deleteCveMapping(id: string): Promise<void> {
  return fetchApi<void>(`/cve/mappings/${id}`, { method: 'DELETE' });
}

export async function listCveByIoc(iocId: string): Promise<CveMappingRow[]> {
  return fetchApi<CveMappingRow[]>(`/cve/ioc/${iocId}`);
}

export async function globalSearch(q: string, limit = 20, offset = 0): Promise<SearchResults> {
  return fetchApi<SearchResults>(`/search?q=${encodeURIComponent(q)}&limit=${limit}&offset=${offset}`);
}

export async function listAuditLogs(limit = 50, offset = 0, action?: string): Promise<AuditLogRow[]> {
  let path = `/alerts?limit=${limit}&offset=${offset}`;
  if (action) path += `&action=${encodeURIComponent(action)}`;
  return fetchApi<AuditLogRow[]>(path);
}

export async function countAuditLogs(action?: string): Promise<number> {
  let path = '/alerts/count';
  if (action) path += `?action=${encodeURIComponent(action)}`;
  const res = await fetchApi<{ count: number }>(path);
  return res.count;
}

// LLM Gateway
export async function analyzePrompt(data: LlmAnalyzeRequest): Promise<LlmAnalyzeResponse> {
  return fetchApi<LlmAnalyzeResponse>('/llm/analyze', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function listLlmLogs(limit = 50, offset = 0): Promise<LlmPromptLogRow[]> {
  const res = await fetchApi<{ logs: LlmPromptLogRow[] }>(`/llm/logs?limit=${limit}&offset=${offset}`);
  return res.logs;
}

export async function getLlmStats(): Promise<LlmPromptStats> {
  return fetchApi<LlmPromptStats>('/llm/stats');
}

export async function listLlmRules(): Promise<LlmSecurityRuleRow[]> {
  const res = await fetchApi<{ rules: LlmSecurityRuleRow[] }>('/llm/rules');
  return res.rules;
}

export async function createLlmRule(data: LlmCreateRuleRequest): Promise<LlmSecurityRuleRow> {
  return fetchApi<LlmSecurityRuleRow>('/llm/rules', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function deleteLlmRule(id: string): Promise<void> {
  return fetchApi<void>(`/llm/rules/${id}`, { method: 'DELETE' });
}

export async function toggleLlmRule(id: string): Promise<LlmSecurityRuleRow> {
  return fetchApi<LlmSecurityRuleRow>(`/llm/rules/${id}/toggle`, { method: 'POST' });
}

export { ApiError };
