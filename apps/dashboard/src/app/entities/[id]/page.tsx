'use client';

import { useEffect, useState, useCallback, useRef } from 'react';
import { useParams } from 'next/navigation';
import {
  PieChart, Pie, Cell, AreaChart, Area, BarChart, Bar,
  XAxis, YAxis, Tooltip, ResponsiveContainer,
} from 'recharts';
import { DataSet, Network } from 'vis-network/standalone';
import {
  buildGraph,
  analyzeIdentity,
  analyzeTemporal,
  analyzeProbability,
  generateDecision,
} from '@/lib/api';
import type {
  GraphBuildResponse,
  IdentityAnalysisResponse,
  TemporalAnalysisResponse,
  ProbabilityAnalysisResponse,
  DecisionResponse,
} from '@/lib/types';
import LoadingSpinner from '@/components/LoadingSpinner';
import ErrorAlert from '@/components/ErrorAlert';
import ResultCard from '@/components/ResultCard';
import JsonBlock from '@/components/JsonBlock';

const API_BASE = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';
const API_KEY = process.env.NEXT_PUBLIC_API_KEY;

type GraphEdge = {
  id?: string;
  source: string;
  target: string;
  weight?: number;
};

type GraphWithEdges = GraphBuildResponse & { edges?: GraphEdge[] };

type IocMatch = {
  id: string;
  entity_id: string;
  match_type: string;
  match_value: string;
  matched_at: string;
};

type Tab = 'overview' | 'identity' | 'graph' | 'temporal' | 'risk' | 'decision';

interface AnalysisState {
  graph: GraphBuildResponse | null;
  identity: IdentityAnalysisResponse | null;
  temporal: TemporalAnalysisResponse | null;
  probability: ProbabilityAnalysisResponse | null;
  decision: DecisionResponse | null;
}

const tabs: { key: Tab; label: string }[] = [
  { key: 'overview', label: 'Overview' },
  { key: 'identity', label: 'Identity' },
  { key: 'graph', label: 'Graph' },
  { key: 'temporal', label: 'Temporal' },
  { key: 'risk', label: 'Risk' },
  { key: 'decision', label: 'Decision' },
];

export default function EntityDetailPage() {
  const params = useParams();
  const entityId = params.id as string;

  const [activeTab, setActiveTab] = useState<Tab>('overview');
  const [analysis, setAnalysis] = useState<AnalysisState>({
    graph: null,
    identity: null,
    temporal: null,
    probability: null,
    decision: null,
  });
  const [loading, setLoading] = useState<Record<string, boolean>>({
    graph: false,
    identity: false,
    temporal: false,
    probability: false,
    decision: false,
  });
  const [error, setError] = useState('');
  const [started, setStarted] = useState(false);

  const runAnalysis = useCallback(async () => {
    setError('');
    setStarted(true);

    let lastGraph: GraphBuildResponse | null = null;
    let lastIdentity: IdentityAnalysisResponse | null = null;
    let lastTemporal: TemporalAnalysisResponse | null = null;
    let lastProbability: ProbabilityAnalysisResponse | null = null;

    setLoading((p) => ({ ...p, graph: true }));
    try {
      lastGraph = await buildGraph({ entity_id: entityId, depth: 2 });
      setAnalysis((p) => ({ ...p, graph: lastGraph }));
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Graph build failed');
    } finally {
      setLoading((p) => ({ ...p, graph: false }));
    }

    setLoading((p) => ({ ...p, identity: true }));
    try {
      lastIdentity = await analyzeIdentity({
        ip_address: entityId,
        user_agent: 'entity-analysis',
        entity_id: entityId,
      });
      setAnalysis((p) => ({ ...p, identity: lastIdentity }));
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Identity analysis failed');
    } finally {
      setLoading((p) => ({ ...p, identity: false }));
    }

    setLoading((p) => ({ ...p, temporal: true }));
    try {
      lastTemporal = await analyzeTemporal({
        entity_id: entityId,
        lookback_hours: 48,
        forecast_hours: 72,
      });
      setAnalysis((p) => ({ ...p, temporal: lastTemporal }));
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Temporal analysis failed');
    } finally {
      setLoading((p) => ({ ...p, temporal: false }));
    }

    setLoading((p) => ({ ...p, probability: true }));
    try {
      lastProbability = await analyzeProbability({
        entity_id: entityId,
        include_explainability: true,
      });
      setAnalysis((p) => ({ ...p, probability: lastProbability }));
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Probability analysis failed');
    } finally {
      setLoading((p) => ({ ...p, probability: false }));
    }

    setLoading((p) => ({ ...p, decision: true }));
    try {
      const identityScore = lastIdentity?.risk_score ?? 0.5;
      const graphRisk = lastGraph?.graph_score ?? 0.5;
      const tempScore = lastTemporal?.current_score ?? 0.5;

      const decisionResult = await generateDecision({
        entity_id: entityId,
        risk_score: graphRisk,
        anomaly_score: identityScore,
        threat_score: tempScore,
      });
      setAnalysis((p) => ({ ...p, decision: decisionResult }));
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Decision generation failed');
    } finally {
      setLoading((p) => ({ ...p, decision: false }));
    }
  }, [entityId]);

  useEffect(() => {
    if (entityId && !started) {
      runAnalysis();
    }
  }, [entityId, started, runAnalysis]);

  useEffect(() => {
    if (activeTab !== 'graph' || !analysis.graph?.centrality_scores) return;

    const graph = analysis.graph as GraphWithEdges;

    const nodes = new DataSet(
      graph.centrality_scores.map((n) => ({
        id: n.node_id,
        label: n.label || n.node_id.slice(0, 8),
        value: n.pagerank * 10,
        title: `${n.node_id}\nPageRank: ${n.pagerank.toFixed(4)}`,
        color: n.pagerank > 0.1 ? '#ef4444' : n.pagerank > 0.05 ? '#f59e0b' : '#06b6d4',
      }))
    );
    const edges = new DataSet(
      (graph.edges ?? []).map((e) => ({
        id: e.id || `${e.source}-${e.target}`,
        from: e.source,
        to: e.target,
        value: e.weight || 1,
        color: '#3f3f46',
      }))
    );

    const container = graphRef.current;
    if (!container) return;
    new Network(container, { nodes, edges }, {
      physics: { solver: 'forceAtlas2Based', forceAtlas2Based: { gravitationalConstant: -40 } },
      edges: { smooth: { enabled: true, type: 'continuous', roundness: 0.5 } },
      nodes: { font: { color: '#e4e4e7', size: 10 }, borderWidth: 0 },
      height: '384px',
    });
  }, [activeTab, analysis.graph]);

  const scoreColor = (score: number) =>
    score > 0.7 ? 'text-red-400' : score > 0.4 ? 'text-yellow-400' : 'text-emerald-400';

  const COLORS = ['#06b6d4', '#f59e0b', '#ef4444', '#22c55e', '#8b5cf6', '#ec4899'];
  const decisionColor = (d: string) =>
    ({ allow: '#22c55e', monitor: '#06b6d4', challenge: '#f59e0b', rate_limit: '#8b5cf6', block: '#ef4444', escalate: '#ef4444' }[d] ?? '#71717a');

  const [iocMatches, setIocMatches] = useState<IocMatch[]>([]);
  const [iocLoading, setIocLoading] = useState(true);
  const [entityMeta, setEntityMeta] = useState<Record<string, unknown> | null>(null);
  const graphRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    (async () => {
      try {
        const res = await fetch(`${API_BASE}/threat-intel/matches`, {
          headers: { ...(API_KEY ? { 'X-API-Key': API_KEY } : {}) },
        });
        if (res.ok) {
          const all = (await res.json()) as IocMatch[];
          setIocMatches(all.filter((m) => m.entity_id === entityId));
        }
      } catch { /* ignore */ } finally {
        setIocLoading(false);
      }
    })();
  }, [entityId]);

  useEffect(() => {
    (async () => {
      try {
        const res = await fetch(`${API_BASE}/entities?limit=100&offset=0`, {
          headers: { ...(API_KEY ? { 'X-API-Key': API_KEY } : {}) },
        });
        if (res.ok) {
          const all = (await res.json()) as Array<{ id: string; metadata?: Record<string, unknown> }>;
          const found = all.find((e) => e.id === entityId);
          if (found?.metadata) setEntityMeta(found.metadata as Record<string, unknown>);
        }
      } catch { /* ignore */ }
    })();
  }, [entityId]);

  const stepStatus = (key: string) => {
    if (loading[key]) return 'running';
    if (key === 'graph' && analysis.graph) return 'done';
    if (key === 'identity' && analysis.identity) return 'done';
    if (key === 'temporal' && analysis.temporal) return 'done';
    if (key === 'probability' && analysis.probability) return 'done';
    if (key === 'decision' && analysis.decision) return 'done';
    return 'pending';
  };

  const nodeInfo = analysis.graph?.centrality_scores?.find((n) => n.node_id === entityId);

  return (
    <div>
      <div className="mb-8">
        <h1 className="text-2xl font-bold text-zinc-100">Entity Analysis</h1>
        <p className="mt-1 font-mono text-sm text-cyan-400">{entityId}</p>
      </div>

      {error && <ErrorAlert message={error} autoHide={10000} />}

      <div className="mb-8 grid grid-cols-1 gap-3 sm:grid-cols-5">
        {['graph', 'identity', 'temporal', 'probability', 'decision'].map((step) => {
          const status = stepStatus(step);
          return (
            <div
              key={step}
              className={`rounded-lg border p-3 text-center text-xs ${
                status === 'done'
                  ? 'border-emerald-800/50 bg-emerald-950/30 text-emerald-400'
                  : status === 'running'
                  ? 'border-cyan-800/50 bg-cyan-950/30 text-cyan-400'
                  : 'border-zinc-800 bg-zinc-900/30 text-zinc-600'
              }`}
            >
              <p className="mb-1 font-semibold uppercase tracking-wider">{step}</p>
              {status === 'running' && (
                <div className="mt-1 flex justify-center">
                  <div className="h-3 w-3 animate-spin rounded-full border-2 border-cyan-500 border-t-transparent" />
                </div>
              )}
              {status === 'done' && <p className="mt-1">Complete</p>}
              {status === 'pending' && <p className="mt-1">Waiting</p>}
            </div>
          );
        })}
      </div>

      <div className="mb-6">
        <div className="flex flex-wrap gap-1 border-b border-zinc-800">
          {tabs.map((tab) => (
            <button
              key={tab.key}
              onClick={() => setActiveTab(tab.key)}
              className={`px-4 py-2.5 text-sm font-medium transition-colors ${
                activeTab === tab.key
                  ? 'border-b-2 border-cyan-500 text-cyan-400'
                  : 'text-zinc-500 hover:text-zinc-300'
              }`}
            >
              {tab.label}
            </button>
          ))}
        </div>
      </div>

      {activeTab === 'overview' && (
        <div className="space-y-4">
          <ResultCard title="Entity Overview">
            <div className="space-y-3">
              <div className="grid grid-cols-2 gap-3">
                <div className="rounded-md bg-zinc-900/50 p-3">
                  <p className="text-xs text-zinc-500">Entity ID</p>
                  <p className="mt-1 font-mono text-sm text-zinc-200">{entityId}</p>
                </div>
                <div className="rounded-md bg-zinc-900/50 p-3">
                  <p className="text-xs text-zinc-500">Label</p>
                  <p className="mt-1 text-sm text-zinc-200">{nodeInfo?.label || '—'}</p>
                </div>
              </div>
              {nodeInfo && (
                <div className="rounded-md bg-zinc-900/50 p-3">
                  <p className="text-xs text-zinc-500">PageRank</p>
                  <p className="mt-1 text-sm text-zinc-200">{nodeInfo.pagerank.toFixed(4)}</p>
                </div>
              )}
            </div>
          </ResultCard>

          {entityMeta && (String(entityMeta['country'] ?? '') || String(entityMeta['city'] ?? '')) && (
            <ResultCard title="Geolocation">
              <div className="space-y-2">
                <div className="grid grid-cols-2 gap-2">
                  {entityMeta['country'] ? (
                    <div className="rounded-md bg-zinc-900/50 p-2">
                      <p className="text-xs text-zinc-500">Country</p>
                      <p className="text-sm font-semibold text-zinc-200">{String(entityMeta['country'])} {entityMeta['country_code'] ? `(${String(entityMeta['country_code'])})` : ''}</p>
                    </div>
                  ) : null}
                  {entityMeta['city'] ? (
                    <div className="rounded-md bg-zinc-900/50 p-2">
                      <p className="text-xs text-zinc-500">City</p>
                      <p className="text-sm font-semibold text-zinc-200">{String(entityMeta['city'])}</p>
                    </div>
                  ) : null}
                  {entityMeta['isp'] ? (
                    <div className="rounded-md bg-zinc-900/50 p-2">
                      <p className="text-xs text-zinc-500">ISP</p>
                      <p className="text-sm text-zinc-200">{String(entityMeta['isp'])}</p>
                    </div>
                  ) : null}
                  {entityMeta['asn'] ? (
                    <div className="rounded-md bg-zinc-900/50 p-2">
                      <p className="text-xs text-zinc-500">ASN</p>
                      <p className="text-sm text-zinc-200">{String(entityMeta['asn'])}</p>
                    </div>
                  ) : null}
                  {entityMeta['lat'] && entityMeta['lon'] ? (
                    <div className="rounded-md bg-zinc-900/50 p-2 col-span-2">
                      <p className="text-xs text-zinc-500">Coordinates</p>
                      <p className="text-sm text-zinc-200">
                        {String(entityMeta['lat'])}, {String(entityMeta['lon'])}
                      </p>
                      <div className="mt-2 flex gap-2">
                        <a
                          href={`https://www.openstreetmap.org/?mlat=${String(entityMeta['lat'])}&mlon=${String(entityMeta['lon'])}&zoom=12`}
                          target="_blank"
                          rel="noopener noreferrer"
                          className="inline-block rounded bg-cyan-600 px-2 py-1 text-xs text-white hover:bg-cyan-700"
                        >
                          Open in OpenStreetMap
                        </a>
                        <a
                          href={`https://www.google.com/maps?q=${String(entityMeta['lat'])},${String(entityMeta['lon'])}`}
                          target="_blank"
                          rel="noopener noreferrer"
                          className="inline-block rounded bg-zinc-700 px-2 py-1 text-xs text-white hover:bg-zinc-600"
                        >
                          Open in Google Maps
                        </a>
                      </div>
                    </div>
                  ) : null}
                </div>
              </div>
            </ResultCard>
          )}

          {!iocLoading && iocMatches.length > 0 && (
            <ResultCard title="Threat Intel IOC Matches">
              <div className="space-y-2">
                {iocMatches.map((m) => (
                  <div key={m.id} className="flex items-center justify-between rounded bg-red-950/30 px-3 py-2 text-sm">
                    <div className="flex items-center gap-2">
                      <span className="h-2 w-2 rounded-full bg-red-500" />
                      <span className="font-mono text-xs text-red-300">{m.match_type}: {m.match_value}</span>
                    </div>
                    <span className="text-xs text-zinc-500">{new Date(m.matched_at).toLocaleString()}</span>
                  </div>
                ))}
              </div>
            </ResultCard>
          )}

          <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
            <ResultCard title="Overall Risk Score">
              {analysis.identity ? (
                <p className={`text-3xl font-bold ${scoreColor(analysis.identity.risk_score)}`}>
                  {(analysis.identity.risk_score * 100).toFixed(0)}%
                </p>
              ) : (
                <LoadingSpinner text="Loading..." />
              )}
            </ResultCard>
            <ResultCard title="Graph Score">
              {analysis.graph ? (
                <p className={`text-3xl font-bold ${scoreColor(analysis.graph.graph_score)}`}>
                  {(analysis.graph.graph_score * 100).toFixed(0)}%
                </p>
              ) : (
                <LoadingSpinner text="Loading..." />
              )}
            </ResultCard>
            <ResultCard title="Decision">
              {analysis.decision ? (
                <p className={`text-lg font-bold ${analysis.decision.decision === 'block' || analysis.decision.decision === 'escalate' ? 'text-red-400' : analysis.decision.decision === 'review' ? 'text-yellow-400' : 'text-emerald-400'}`}>
                  {analysis.decision.decision.toUpperCase()}
                </p>
              ) : (
                <LoadingSpinner text="Loading..." />
              )}
            </ResultCard>
          </div>

          {analysis.decision && (
            <ResultCard title="Reasoning">
              <p className="text-sm text-zinc-300">{analysis.decision.reasoning}</p>
            </ResultCard>
          )}
        </div>
      )}

      {activeTab === 'identity' && (
        <div className="space-y-4">
          {loading.identity && <LoadingSpinner text="Loading identity analysis..." />}
          {analysis.identity && (
            <>
              <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                <ResultCard title="Identity Score">
                  <p className={`text-2xl font-bold ${scoreColor(analysis.identity.risk_score)}`}>
                    {(analysis.identity.risk_score * 100).toFixed(0)}%
                  </p>
                </ResultCard>
                <ResultCard title="Confidence">
                  <p className="text-2xl font-bold text-zinc-100">
                    {(analysis.identity.confidence * 100).toFixed(0)}%
                  </p>
                </ResultCard>
                <ResultCard title="Classification">
                  <p className={`text-lg font-semibold ${analysis.identity.is_anomalous ? 'text-red-400' : 'text-emerald-400'}`}>
                    {analysis.identity.classification}
                  </p>
                </ResultCard>
              </div>

              {analysis.identity.risk_factors.length > 0 && (
                <ResultCard title="Risk Factors">
                  <ul className="list-inside list-disc space-y-1 text-sm text-zinc-300">
                    {analysis.identity.risk_factors.map((f, i) => (
                      <li key={i}>{f}</li>
                    ))}
                  </ul>
                </ResultCard>
              )}

              {analysis.identity.similar_entities.length > 0 && (
                <ResultCard title="Similar Entities">
                  <div className="space-y-2">
                    {analysis.identity.similar_entities.map((e, i) => (
                      <div key={i} className="flex items-center justify-between rounded bg-zinc-900/50 px-3 py-2 text-sm">
                        <span className="text-zinc-300">{e.entity_id}</span>
                        <span className="text-zinc-500">{(e.similarity * 100).toFixed(0)}% match</span>
                      </div>
                    ))}
                  </div>
                </ResultCard>
              )}

              <ResultCard title="Raw Identity Response">
                <JsonBlock data={analysis.identity} />
              </ResultCard>
            </>
          )}
        </div>
      )}

      {activeTab === 'graph' && (
        <div className="space-y-4">
          {loading.graph && <LoadingSpinner text="Loading graph data..." />}
          {analysis.graph && (
            <>
              <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                <ResultCard title="Graph Score">
                  <p className={`text-2xl font-bold ${scoreColor(analysis.graph.graph_score)}`}>
                    {(analysis.graph.graph_score * 100).toFixed(0)}%
                  </p>
                </ResultCard>
                <ResultCard title="Nodes">
                  <p className="text-2xl font-bold text-zinc-100">{analysis.graph.node_count}</p>
                </ResultCard>
                <ResultCard title="Edges">
                  <p className="text-2xl font-bold text-zinc-100">{analysis.graph.edge_count}</p>
                </ResultCard>
              </div>

              <ResultCard title="Graph Visualization">
                <div ref={graphRef} className="h-96 w-full rounded bg-zinc-950" />
              </ResultCard>

              {analysis.graph.centrality_scores.length > 0 && (
                <ResultCard title="Centrality Scores">
                  <div className="max-h-60 space-y-1 overflow-y-auto">
                    {analysis.graph.centrality_scores.map((c, i) => (
                      <div key={i} className="flex items-center justify-between rounded bg-zinc-900/50 px-2 py-1 text-xs">
                        <span className="text-zinc-300">{c.node_id}</span>
                        <span className="text-cyan-400">{c.pagerank.toFixed(4)}</span>
                      </div>
                    ))}
                  </div>
                </ResultCard>
              )}

              {analysis.graph.top_risk_nodes.length > 0 && (
                <ResultCard title="Top Risk Nodes">
                  <div className="flex flex-wrap gap-2">
                    {analysis.graph.top_risk_nodes.map((label, i) => (
                      <span key={i} className="rounded bg-zinc-800 px-2 py-1 text-xs text-zinc-300">{label}</span>
                    ))}
                  </div>
                </ResultCard>
              )}

              <ResultCard title="Raw Graph Response">
                <JsonBlock data={analysis.graph} />
              </ResultCard>
            </>
          )}
        </div>
      )}

      {activeTab === 'temporal' && (
        <div className="space-y-4">
          {loading.temporal && <LoadingSpinner text="Loading temporal analysis..." />}
          {analysis.temporal && (
            <>
              <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                <ResultCard title="Current Score">
                  <p className={`text-2xl font-bold ${scoreColor(analysis.temporal.current_score)}`}>
                    {(analysis.temporal.current_score * 100).toFixed(0)}%
                  </p>
                </ResultCard>
                <ResultCard title="Trend">
                  <p className="text-2xl font-bold text-cyan-400">{analysis.temporal.trend}</p>
                </ResultCard>
                <ResultCard title="Entity">
                  <p className="text-lg font-semibold text-zinc-100">{analysis.temporal.entity_id}</p>
                </ResultCard>
              </div>

              {analysis.temporal.forecast.length > 0 && (
                <ResultCard title={`Forecast (${analysis.temporal.forecast.length} points)`}>
                  <div className="max-h-48 space-y-1 overflow-y-auto">
                    {analysis.temporal.forecast.map((p, i) => (
                      <div key={i} className="flex items-center justify-between rounded bg-zinc-900/50 px-2 py-1 text-xs">
                        <span className="text-zinc-400">{new Date(p.timestamp).toLocaleString()}</span>
                        <span className="text-cyan-400">{p.value.toFixed(4)}</span>
                      </div>
                    ))}
                  </div>
                </ResultCard>
              )}

              {analysis.temporal.future_risk_scores.length > 0 && (
                <ResultCard title="Future Risk Scores">
                  <div className="max-h-48 space-y-1 overflow-y-auto">
                    {analysis.temporal.future_risk_scores.map((r, i) => (
                      <div key={i} className="flex items-center justify-between rounded bg-zinc-900/50 px-2 py-1 text-xs">
                        <span className="text-zinc-400">{new Date(r.timestamp).toLocaleString()}</span>
                        <span className={`font-semibold ${scoreColor(r.probability)}`}>
                          {(r.probability * 100).toFixed(0)}%
                        </span>
                        <span className="text-zinc-500">{r.severity}</span>
                      </div>
                    ))}
                  </div>
                </ResultCard>
              )}

              {analysis.temporal.attack_chains.length > 0 && (
                <ResultCard title="Attack Chains">
                  <div className="space-y-3">
                    {analysis.temporal.attack_chains.map((chain, i) => (
                      <div key={i} className="rounded bg-zinc-900/50 p-3">
                        <p className="mb-1 text-xs text-zinc-500">Chain {i + 1}</p>
                        <div className="flex flex-wrap gap-1">
                          {chain.stages.map((stage, j) => (
                            <span key={j} className="rounded bg-zinc-800 px-2 py-0.5 text-xs text-zinc-300">
                              {stage}
                            </span>
                          ))}
                        </div>
                        <p className="mt-1 text-xs text-zinc-500">
                          Probability: {(chain.probability * 100).toFixed(0)}%
                        </p>
                      </div>
                    ))}
                  </div>
                </ResultCard>
              )}

              <ResultCard title="Raw Temporal Response">
                <JsonBlock data={analysis.temporal} />
              </ResultCard>
            </>
          )}
        </div>
      )}

      {activeTab === 'risk' && (
        <div className="space-y-4">
          {loading.probability && <LoadingSpinner text="Loading risk assessment..." />}
          {analysis.probability && (
            <>
              <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                <ResultCard title="Overall Probability">
                  <p className={`text-3xl font-bold ${scoreColor(analysis.probability.overall_probability)}`}>
                    {(analysis.probability.overall_probability * 100).toFixed(0)}%
                  </p>
                </ResultCard>
                <ResultCard title="Confidence">
                  <p className="text-3xl font-bold text-zinc-100">
                    {(analysis.probability.confidence * 100).toFixed(0)}%
                  </p>
                </ResultCard>
              </div>

              {analysis.probability.assessments.length > 0 && (
                <ResultCard title="Assessments">
                  <div className="space-y-3">
                    {analysis.probability.assessments.map((a, i) => (
                      <div key={i} className="rounded bg-zinc-900/50 p-3">
                        <div className="flex items-center justify-between">
                          <span className="font-medium text-zinc-200">{a.scenario}</span>
                          <span className={`font-semibold ${scoreColor(a.probability)}`}>
                            {(a.probability * 100).toFixed(0)}%
                          </span>
                        </div>
                        <p className="mt-1 text-xs text-zinc-500">Impact: {a.impact}</p>
                        {a.explainability.length > 0 && (
                          <div className="mt-2 space-y-1 border-t border-zinc-800 pt-2">
                            {a.explainability.map((e, j) => (
                              <div key={j} className="flex items-center justify-between text-xs">
                                <span className="text-zinc-400">{e.factor}</span>
                                <span className={e.contribution > 0 ? 'text-red-400' : 'text-emerald-400'}>
                                  {(e.contribution * 100).toFixed(0)}%
                                </span>
                              </div>
                            ))}
                          </div>
                        )}
                      </div>
                    ))}
                  </div>
                </ResultCard>
              )}

              <ResultCard title="Raw Probability Response">
                <JsonBlock data={analysis.probability} />
              </ResultCard>
            </>
          )}
        </div>
      )}

      {activeTab === 'decision' && (
        <div className="space-y-4">
          {loading.decision && <LoadingSpinner text="Generating decision..." />}
          {analysis.decision && (
            <>
              <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                <ResultCard title="Decision Action">
                  <p className={`text-lg font-bold ${analysis.decision.decision === 'block' || analysis.decision.decision === 'escalate' ? 'text-red-400' : analysis.decision.decision === 'review' ? 'text-yellow-400' : 'text-emerald-400'}`}>
                    {analysis.decision.decision.toUpperCase()}
                  </p>
                </ResultCard>
                <ResultCard title="Confidence">
                  <p className="text-2xl font-bold text-zinc-100">
                    {(analysis.decision.confidence * 100).toFixed(0)}%
                  </p>
                </ResultCard>
                <ResultCard title="Quorum Consensus">
                  <p className={`text-lg font-semibold ${analysis.decision.quorum.consensus === 'unanimous' ? 'text-emerald-400' : 'text-yellow-400'}`}>
                    {analysis.decision.quorum.consensus}
                  </p>
                </ResultCard>
              </div>

              <ResultCard title="Reasoning">
                <p className="text-sm text-zinc-300">{analysis.decision.reasoning}</p>
              </ResultCard>

              <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
                <ResultCard title={`Votes (${analysis.decision.votes.length})`}>
                  <div className="space-y-2">
                    {analysis.decision.votes.map((v, i) => (
                      <div key={i} className="rounded bg-zinc-900/50 px-3 py-2">
                        <div className="flex items-center justify-between">
                          <span className="text-sm font-medium text-zinc-200">{v.voter}</span>
                          <span className={`text-sm font-semibold ${v.vote === 'approve' || v.vote === 'block' ? 'text-red-400' : 'text-emerald-400'}`}>
                            {v.vote.toUpperCase()}
                          </span>
                        </div>
                        <p className="mt-0.5 text-xs text-zinc-500">{v.rationale}</p>
                      </div>
                    ))}
                  </div>
                </ResultCard>
                <ResultCard title="Vote Distribution">
                  <div className="h-64">
                    <ResponsiveContainer width="100%" height="100%">
                      <PieChart>
                        <Pie data={analysis.decision.votes.map(v => ({ name: v.voter, value: v.weight * 100 }))}
                          dataKey="value" nameKey="name" cx="50%" cy="50%" outerRadius={70} innerRadius={35}
                          label={({ name, value }) => `${name}: ${value.toFixed(0)}%`}>
                          {analysis.decision.votes.map((_, i) => (
                            <Cell key={i} fill={COLORS[i % COLORS.length]} />
                          ))}
                        </Pie>
                        <Tooltip contentStyle={{ background: '#18181b', border: '1px solid #27272a', fontSize: 12 }} />
                      </PieChart>
                    </ResponsiveContainer>
                  </div>
                </ResultCard>
              </div>

              <ResultCard title="Raw Decision Response">
                <JsonBlock data={analysis.decision} />
              </ResultCard>
            </>
          )}
        </div>
      )}
    </div>
  );
}
