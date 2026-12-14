'use client';

import { useState } from 'react';
import { buildGraph, analyzeGraph } from '@/lib/api';
import type { GraphBuildResponse, GraphAnalysisResponse } from '@/lib/types';
import LoadingSpinner from '@/components/LoadingSpinner';
import ErrorAlert from '@/components/ErrorAlert';
import ResultCard from '@/components/ResultCard';
import JsonBlock from '@/components/JsonBlock';

export default function GraphPage() {
  const [entityId, setEntityId] = useState('');
  const [depth, setDepth] = useState(2);
  const [buildResult, setBuildResult] = useState<GraphBuildResponse | null>(null);
  const [analysisResult, setAnalysisResult] = useState<GraphAnalysisResponse | null>(null);
  const [loadingBuild, setLoadingBuild] = useState(false);
  const [loadingAnalysis, setLoadingAnalysis] = useState(false);
  const [error, setError] = useState('');

  const handleBuild = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoadingBuild(true);
    setAnalysisResult(null);
    try {
      const data = await buildGraph({ entity_id: entityId, depth });
      setBuildResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoadingBuild(false);
    }
  };

  const handleAnalyze = async () => {
    setError('');
    setLoadingAnalysis(true);
    try {
      const data = await analyzeGraph();
      setAnalysisResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoadingAnalysis(false);
    }
  };

  return (
    <div>
      <div className="mb-8">
        <h1 className="text-2xl font-bold text-zinc-100">Graph Analysis</h1>
        <p className="mt-1 text-sm text-zinc-500">Entity relationship graph exploration and analysis</p>
      </div>

      {error && <ErrorAlert message={error} autoHide={8000} />}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <form onSubmit={handleBuild} className="space-y-4">
          <div>
            <label className="block text-sm font-medium text-zinc-400">Entity ID *</label>
            <input
              type="text"
              required
              value={entityId}
              onChange={(e) => setEntityId(e.target.value)}
              placeholder="ent_abc123"
              className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
            />
          </div>
          <div>
            <label className="block text-sm font-medium text-zinc-400">Depth</label>
            <input
              type="number"
              min={1}
              max={5}
              value={depth}
              onChange={(e) => setDepth(Number(e.target.value))}
              className="mt-1 w-32 rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
            />
          </div>
          <div className="flex gap-3">
            <button
              type="submit"
              disabled={loadingBuild}
              className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50"
            >
              {loadingBuild ? 'Building...' : 'Build Graph'}
            </button>
            <button
              type="button"
              onClick={handleAnalyze}
              disabled={loadingAnalysis}
              className="rounded-md border border-zinc-600 px-4 py-2 text-sm font-semibold text-zinc-300 transition-colors hover:bg-zinc-800 disabled:opacity-50"
            >
              {loadingAnalysis ? 'Analyzing...' : 'Default Analysis'}
            </button>
          </div>
        </form>
      </div>

      {loadingBuild && <LoadingSpinner text="Building graph..." />}
      {loadingAnalysis && <LoadingSpinner text="Analyzing graph..." />}

      {analysisResult && (
        <div className="mb-6 space-y-4">
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
            <ResultCard title="Nodes">
              <p className="text-2xl font-bold text-zinc-100">{analysisResult.node_count}</p>
            </ResultCard>
            <ResultCard title="Edges">
              <p className="text-2xl font-bold text-zinc-100">{analysisResult.edge_count}</p>
            </ResultCard>
            <ResultCard title="Graph Score">
              <p className="text-2xl font-bold text-cyan-400">{analysisResult.graph_score.toFixed(4)}</p>
            </ResultCard>
          </div>
          <ResultCard title="Top Risk Nodes">
            <p className="text-sm text-zinc-300">{analysisResult.top_risk_nodes.join(', ') || 'None'}</p>
          </ResultCard>
        </div>
      )}

      {buildResult && (
        <div className="space-y-4">
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <ResultCard title="Nodes ({buildResult.node_count})">
              <div className="max-h-60 space-y-1 overflow-y-auto">
                {buildResult.top_risk_nodes.map((label, i) => (
                  <div key={i} className="flex items-center justify-between rounded bg-zinc-900/50 px-2 py-1 text-xs">
                    <span className="text-zinc-300">{label}</span>
                  </div>
                ))}
              </div>
            </ResultCard>
            <ResultCard title="Centrality Scores">
              <div className="max-h-60 space-y-1 overflow-y-auto">
                {buildResult.centrality_scores.map((c, i) => (
                  <div key={i} className="flex items-center justify-between rounded bg-zinc-900/50 px-2 py-1 text-xs">
                    <span className="text-zinc-300">{c.node_id}</span>
                    <span className="text-cyan-400">{c.pagerank.toFixed(4)}</span>
                  </div>
                ))}
              </div>
            </ResultCard>
          </div>
          <ResultCard title="Raw Response">
            <JsonBlock data={buildResult} />
          </ResultCard>
        </div>
      )}
    </div>
  );
}
