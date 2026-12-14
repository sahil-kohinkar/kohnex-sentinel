'use client';

import { useEffect, useState, useCallback } from 'react';
import { buildGraph, analyzeGraph, getPredictions } from '@/lib/api';
import type { GraphBuildResponse, GraphAnalysisResponse, TemporalAnalysisResponse } from '@/lib/types';
import LoadingSpinner from '@/components/LoadingSpinner';
import ErrorAlert from '@/components/ErrorAlert';
import ResultCard from '@/components/ResultCard';
import Link from 'next/link';

interface EntityRow {
  id: string;
  label: string;
  type: string;
  risk_score: number;
  centrality_score?: number;
  identity_score?: number;
}

export default function ThreatsPage() {
  const [search, setSearch] = useState('');
  const [entities, setEntities] = useState<EntityRow[]>([]);
  const [loading, setLoading] = useState(false);
  const [initialLoading, setInitialLoading] = useState(true);
  const [error, setError] = useState('');
  const [graphStats, setGraphStats] = useState<GraphAnalysisResponse | null>(null);

  useEffect(() => {
    analyzeGraph()
      .then(setGraphStats)
      .catch(() => {})
      .finally(() => setInitialLoading(false));
  }, []);

  const handleSearch = useCallback(async (e?: React.FormEvent) => {
    e?.preventDefault();
    if (!search.trim()) return;
    setError('');
    setLoading(true);
    try {
      const data: GraphBuildResponse = await buildGraph({
        entity_id: search.trim(),
        depth: 2,
      });
      const rows: EntityRow[] = data.centrality_scores.map((c) => ({
        id: c.node_id,
        label: c.label,
        type: 'entity',
        risk_score: c.pagerank,
        centrality_score: c.pagerank,
      }));
      setEntities(rows);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoading(false);
    }
  }, [search]);

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter') {
      handleSearch();
    }
  };

  return (
    <div>
      <div className="mb-8">
        <h1 className="text-2xl font-bold text-zinc-100">Threats</h1>
        <p className="mt-1 text-sm text-zinc-500">
          Browse entities with identity &amp; risk scores
        </p>
      </div>

      {error && <ErrorAlert message={error} autoHide={8000} />}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <div className="flex gap-3">
          <div className="flex-1">
            <input
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              onKeyDown={handleKeyDown}
              placeholder="Search by entity ID or IP address..."
              className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
            />
          </div>
          <button
            onClick={() => handleSearch()}
            disabled={loading || !search.trim()}
            className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50"
          >
            Search
          </button>
        </div>
      </div>

      {initialLoading && <LoadingSpinner text="Loading threats..." />}

      {graphStats && entities.length === 0 && !loading && !initialLoading && (
        <div className="mb-8">
          <ResultCard title="Graph Summary">
            <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
              <div className="rounded-md bg-zinc-900/50 p-3">
                <p className="text-xs text-zinc-500">Nodes</p>
                <p className="mt-1 text-lg font-semibold text-zinc-100">{graphStats.node_count}</p>
              </div>
              <div className="rounded-md bg-zinc-900/50 p-3">
                <p className="text-xs text-zinc-500">Edges</p>
                <p className="mt-1 text-lg font-semibold text-zinc-100">{graphStats.edge_count}</p>
              </div>
              <div className="rounded-md bg-zinc-900/50 p-3">
                <p className="text-xs text-zinc-500">Density</p>
                <p className="mt-1 text-lg font-semibold text-cyan-400">{graphStats.graph_score.toFixed(4)}</p>
              </div>
            </div>
          </ResultCard>
        </div>
      )}

      {loading && <LoadingSpinner text="Searching entities..." />}

      {entities.length > 0 && (
        <ResultCard title={`Entities (${entities.length})`}>
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b border-zinc-800 text-left text-xs uppercase text-zinc-500">
                  <th className="pb-2 pr-4 font-medium">Entity ID</th>
                  <th className="pb-2 pr-4 font-medium">Label / IP</th>
                  <th className="pb-2 pr-4 font-medium">Type</th>
                  <th className="pb-2 pr-4 font-medium">Risk Score</th>
                  <th className="pb-2 pr-4 font-medium">Centrality</th>
                  <th className="pb-2 font-medium">Actions</th>
                </tr>
              </thead>
              <tbody>
                {entities.map((row, i) => (
                  <tr key={i} className="border-b border-zinc-800/50 text-zinc-300 last:border-0">
                    <td className="py-2 pr-4 font-mono text-xs text-zinc-400">{row.id}</td>
                    <td className="py-2 pr-4">{row.label}</td>
                    <td className="py-2 pr-4">
                      <span className="rounded bg-zinc-800 px-2 py-0.5 text-xs text-zinc-400">
                        {row.type}
                      </span>
                    </td>
                    <td className="py-2 pr-4">
                      <span className={`font-semibold ${row.risk_score > 0.7 ? 'text-red-400' : row.risk_score > 0.4 ? 'text-yellow-400' : 'text-emerald-400'}`}>
                        {(row.risk_score * 100).toFixed(0)}%
                      </span>
                    </td>
                    <td className="py-2 pr-4">
                      {row.centrality_score !== undefined ? (
                        <span className="text-cyan-400">{row.centrality_score.toFixed(4)}</span>
                      ) : (
                        <span className="text-zinc-600">—</span>
                      )}
                    </td>
                    <td className="py-2">
                      <Link
                        href={`/entities/${encodeURIComponent(row.id)}`}
                        className="rounded bg-cyan-600/20 px-3 py-1 text-xs font-medium text-cyan-400 transition-colors hover:bg-cyan-600/40"
                      >
                        Analyze
                      </Link>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </ResultCard>
      )}

      {!loading && !initialLoading && entities.length === 0 && !error && (
        <p className="text-center text-sm text-zinc-600">
          Search for an entity above to see threat data
        </p>
      )}
    </div>
  );
}
