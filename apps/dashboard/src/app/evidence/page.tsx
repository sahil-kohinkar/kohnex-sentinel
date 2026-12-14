'use client';

import { useEffect, useState, useMemo } from 'react';
import { buildGraph, analyzeGraph, analyzeTemporal, analyzeProbability, generateDecision } from '@/lib/api';
import type {
  GraphBuildResponse,
  GraphAnalysisResponse,
  TemporalAnalysisResponse,
  ProbabilityAnalysisResponse,
  DecisionResponse,
} from '@/lib/types';
import LoadingSpinner from '@/components/LoadingSpinner';
import ErrorAlert from '@/components/ErrorAlert';
import ResultCard from '@/components/ResultCard';
import JsonBlock from '@/components/JsonBlock';

interface EvidenceRecord {
  id: string;
  source_layer: string;
  evidence_type: string;
  score: number;
  timestamp: string;
  evidence_data: Record<string, unknown>;
  expanded: boolean;
}

const SOURCE_LAYERS = ['identity', 'graph', 'temporal', 'probability', 'oracle'] as const;

export default function EvidencePage() {
  const [records, setRecords] = useState<EvidenceRecord[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [filterLayer, setFilterLayer] = useState<string>('all');
  const [minScore, setMinScore] = useState(0);
  const [sortOrder, setSortOrder] = useState<'newest' | 'oldest'>('newest');

  useEffect(() => {
    loadEvidence();
  }, []);

  const loadEvidence = async () => {
    setError('');
    setLoading(true);
    try {
      const items: EvidenceRecord[] = [];

      const graphAnalysis = await analyzeGraph();
      items.push({
        id: 'graph-analysis',
        source_layer: 'graph',
        evidence_type: 'graph_analysis',
        score: graphAnalysis.graph_score,
        timestamp: new Date().toISOString(),
        evidence_data: graphAnalysis as unknown as Record<string, unknown>,
        expanded: false,
      });

      const graphBuild = await buildGraph({ entity_id: '05abe677-a468-449f-a853-465e94e10576', depth: 1 });
      items.push({
        id: 'graph-build',
        source_layer: 'graph',
        evidence_type: 'graph_build',
        score: graphBuild.graph_score,
        timestamp: new Date().toISOString(),
        evidence_data: graphBuild as unknown as Record<string, unknown>,
        expanded: false,
      });

      items.push({
        id: 'graph-nodes',
        source_layer: 'graph',
        evidence_type: 'node_count',
        score: graphBuild.node_count > 0 ? 0.5 : 0,
        timestamp: new Date().toISOString(),
        evidence_data: { count: graphBuild.node_count, centrality_scores: graphBuild.centrality_scores, top_risk_nodes: graphBuild.top_risk_nodes } as unknown as Record<string, unknown>,
        expanded: false,
      });

      const tempResult = await analyzeTemporal({ entity_id: '05abe677-a468-449f-a853-465e94e10576', lookback_hours: 24, forecast_hours: 48 });
      items.push({
        id: 'temporal-analysis',
        source_layer: 'temporal',
        evidence_type: 'temporal_analysis',
        score: tempResult.current_score,
        timestamp: new Date().toISOString(),
        evidence_data: tempResult as unknown as Record<string, unknown>,
        expanded: false,
      });

      const probResult = await analyzeProbability({ entity_id: '05abe677-a468-449f-a853-465e94e10576', include_explainability: true });
      items.push({
        id: 'probability-analysis',
        source_layer: 'probability',
        evidence_type: 'probability_analysis',
        score: probResult.overall_probability,
        timestamp: new Date().toISOString(),
        evidence_data: probResult as unknown as Record<string, unknown>,
        expanded: false,
      });

      const decResult = await generateDecision({ entity_id: '05abe677-a468-449f-a853-465e94e10576', risk_score: 0.5, anomaly_score: 0.3, threat_score: 0.4 });
      items.push({
        id: 'oracle-decision',
        source_layer: 'oracle',
        evidence_type: 'decision',
        score: decResult.confidence,
        timestamp: new Date().toISOString(),
        evidence_data: decResult as unknown as Record<string, unknown>,
        expanded: false,
      });

      setRecords(items);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to load evidence');
    } finally {
      setLoading(false);
    }
  };

  const toggleExpand = (id: string) => {
    setRecords((prev) =>
      prev.map((r) => (r.id === id ? { ...r, expanded: !r.expanded } : r))
    );
  };

  const filteredRecords = useMemo(() => {
    let filtered = [...records];
    if (filterLayer !== 'all') {
      filtered = filtered.filter((r) => r.source_layer === filterLayer);
    }
    filtered = filtered.filter((r) => r.score >= minScore);
    filtered.sort((a, b) => {
      const da = new Date(a.timestamp).getTime();
      const db = new Date(b.timestamp).getTime();
      return sortOrder === 'newest' ? db - da : da - db;
    });
    return filtered;
  }, [records, filterLayer, minScore, sortOrder]);

  const scoreColor = (score: number) =>
    score > 0.7 ? 'text-red-400' : score > 0.4 ? 'text-yellow-400' : 'text-emerald-400';

  return (
    <div>
      <div className="mb-8 flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-zinc-100">Evidence Timeline</h1>
          <p className="mt-1 text-sm text-zinc-500">
            Preserved evidence records across all analysis layers
          </p>
        </div>
        <button
          onClick={loadEvidence}
          disabled={loading}
          className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50"
        >
          {loading ? 'Loading...' : 'Refresh Evidence'}
        </button>
      </div>

      {error && <ErrorAlert message={error} autoHide={8000} />}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-4">
        <div className="flex flex-wrap items-center gap-4">
          <div>
            <label className="mr-2 text-xs font-medium text-zinc-500">Source Layer</label>
            <select
              value={filterLayer}
              onChange={(e) => setFilterLayer(e.target.value)}
              className="rounded-md border border-zinc-700 bg-zinc-800 px-2 py-1.5 text-sm text-zinc-100 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
            >
              <option value="all">All Layers</option>
              {SOURCE_LAYERS.map((l) => (
                <option key={l} value={l}>
                  {l.charAt(0).toUpperCase() + l.slice(1)}
                </option>
              ))}
            </select>
          </div>

          <div>
            <label className="mr-2 text-xs font-medium text-zinc-500">Min Score</label>
            <input
              type="number"
              min={0}
              max={1}
              step={0.05}
              value={minScore}
              onChange={(e) => setMinScore(Number(e.target.value))}
              className="w-20 rounded-md border border-zinc-700 bg-zinc-800 px-2 py-1.5 text-sm text-zinc-100 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
            />
          </div>

          <div>
            <label className="mr-2 text-xs font-medium text-zinc-500">Sort</label>
            <select
              value={sortOrder}
              onChange={(e) => setSortOrder(e.target.value as 'newest' | 'oldest')}
              className="rounded-md border border-zinc-700 bg-zinc-800 px-2 py-1.5 text-sm text-zinc-100 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
            >
              <option value="newest">Newest First</option>
              <option value="oldest">Oldest First</option>
            </select>
          </div>
        </div>
      </div>

      {loading && <LoadingSpinner text="Loading evidence..." />}

      {!loading && filteredRecords.length === 0 && !error && (
        <p className="text-center text-sm text-zinc-600">No evidence records match the current filters</p>
      )}

      {!loading && filteredRecords.length > 0 && (
        <div className="space-y-3">
          {filteredRecords.map((record) => (
            <div
              key={record.id}
              className="rounded-lg border border-zinc-800 bg-zinc-900/30 transition-colors hover:border-zinc-700"
            >
              <button
                onClick={() => toggleExpand(record.id)}
                className="flex w-full items-center gap-4 px-4 py-3 text-left"
              >
                <div className="flex h-8 w-8 items-center justify-center rounded bg-zinc-800 text-xs font-bold text-zinc-500">
                  {record.source_layer.charAt(0).toUpperCase()}
                </div>

                <div className="flex-1 min-w-0">
                  <div className="flex items-center gap-2">
                    <span className="rounded bg-zinc-800 px-2 py-0.5 text-xs font-medium text-zinc-400">
                      {record.source_layer}
                    </span>
                    <span className="truncate text-sm font-medium text-zinc-200">
                      {record.evidence_type}
                    </span>
                  </div>
                  <p className="mt-0.5 text-xs text-zinc-500">
                    {new Date(record.timestamp).toLocaleString()}
                  </p>
                </div>

                <span className={`text-lg font-bold ${scoreColor(record.score)}`}>
                  {(record.score * 100).toFixed(0)}%
                </span>

                <svg
                  className={`h-4 w-4 text-zinc-500 transition-transform ${record.expanded ? 'rotate-180' : ''}`}
                  fill="none"
                  stroke="currentColor"
                  viewBox="0 0 24 24"
                >
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
                </svg>
              </button>

              {record.expanded && (
                <div className="border-t border-zinc-800 px-4 py-3">
                  <JsonBlock data={record.evidence_data} />
                </div>
              )}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
