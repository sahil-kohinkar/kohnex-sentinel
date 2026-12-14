'use client';

import { useState } from 'react';
import { predictVector, getVectorPath, getNeighbors } from '@/lib/api';
import type { VectorPrediction, VectorPathResponse, NeighborsResponse } from '@/lib/types';
import LoadingSpinner from '@/components/LoadingSpinner';
import ErrorAlert from '@/components/ErrorAlert';
import ResultCard from '@/components/ResultCard';

export default function VectorPage() {
  const [predForm, setPredForm] = useState({ current_node: '', depth: 5 });
  const [pathNodeId, setPathNodeId] = useState('');
  const [neighborNodeId, setNeighborNodeId] = useState('');

  const [predResult, setPredResult] = useState<VectorPrediction | null>(null);
  const [pathResult, setPathResult] = useState<VectorPathResponse | null>(null);
  const [neighborResult, setNeighborResult] = useState<NeighborsResponse | null>(null);

  const [loadingPred, setLoadingPred] = useState(false);
  const [loadingPath, setLoadingPath] = useState(false);
  const [loadingNeighbor, setLoadingNeighbor] = useState(false);
  const [error, setError] = useState('');

  const handlePredict = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoadingPred(true);
    try {
      const data = await predictVector(predForm);
      setPredResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoadingPred(false);
    }
  };

  const handlePath = async () => {
    if (!pathNodeId.trim()) return;
    setError('');
    setLoadingPath(true);
    try {
      const data = await getVectorPath(pathNodeId.trim());
      setPathResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoadingPath(false);
    }
  };

  const handleNeighbors = async () => {
    if (!neighborNodeId.trim()) return;
    setError('');
    setLoadingNeighbor(true);
    try {
      const data = await getNeighbors(neighborNodeId.trim());
      setNeighborResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoadingNeighbor(false);
    }
  };

  return (
    <div>
      <div className="mb-8">
        <h1 className="text-2xl font-bold text-zinc-100">Threat Vector Engine</h1>
        <p className="mt-1 text-sm text-zinc-500">Copepod threat path prediction and graph traversal</p>
      </div>

      {error && <ErrorAlert message={error} autoHide={8000} />}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <h2 className="mb-4 text-sm font-semibold uppercase tracking-wider text-zinc-400">Predict Threat Path</h2>
        <form onSubmit={handlePredict} className="space-y-4">
          <div>
            <label className="block text-sm font-medium text-zinc-400">Current Node ID *</label>
            <input type="text" required value={predForm.current_node}
              onChange={(e) => setPredForm({ ...predForm, current_node: e.target.value })}
              placeholder="uuid of current node" className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600" />
          </div>
          <div>
            <label className="block text-sm font-medium text-zinc-400">Search Depth</label>
            <input type="number" min={1} max={20} value={predForm.depth}
              onChange={(e) => setPredForm({ ...predForm, depth: Number(e.target.value) })}
              className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600" />
          </div>
          <button type="submit" disabled={loadingPred}
            className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50">
            {loadingPred ? 'Predicting...' : 'Predict'}
          </button>
        </form>
      </div>

      {loadingPred && <LoadingSpinner text="Predicting threat vector..." />}

      {predResult && (
        <div className="mb-6 grid grid-cols-1 gap-4 sm:grid-cols-3">
          <ResultCard title="Predicted Target">
            <p className="break-all text-sm font-mono text-zinc-100">{predResult.predicted_target}</p>
          </ResultCard>
          <ResultCard title="Confidence">
            <p className="text-2xl font-bold text-zinc-100">{(predResult.confidence * 100).toFixed(0)}%</p>
          </ResultCard>
          <ResultCard title="Path Length">
            <p className="text-2xl font-bold text-zinc-100">{predResult.path_length}</p>
          </ResultCard>
        </div>
      )}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <h2 className="mb-4 text-sm font-semibold uppercase tracking-wider text-zinc-400">Find Threat Path</h2>
        <div className="flex gap-3">
          <div className="flex-1">
            <input type="text" value={pathNodeId}
              onChange={(e) => setPathNodeId(e.target.value)}
              onKeyDown={(e) => { if (e.key === 'Enter') handlePath(); }}
              placeholder="Enter node UUID..." className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600" />
          </div>
          <button onClick={handlePath} disabled={loadingPath || !pathNodeId.trim()}
            className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50">
            {loadingPath ? 'Loading...' : 'Get Path'}
          </button>
        </div>
      </div>

      {loadingPath && <LoadingSpinner text="Loading threat path..." />}

      {pathResult && (
        <div className="mb-6">
          <ResultCard title={`Path (${pathResult.nodes.length} nodes)`}>
            {pathResult.nodes.length > 0 ? (
              <div className="space-y-1">
                {pathResult.nodes.map((n, i) => (
                  <div key={i} className="flex items-center gap-2 text-sm">
                    <span className="text-zinc-500">{i}.</span>
                    <span className="font-mono text-xs text-cyan-400">{n}</span>
                  </div>
                ))}
              </div>
            ) : (
              <p className="text-sm text-zinc-500">No path found</p>
            )}
          </ResultCard>
        </div>
      )}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <h2 className="mb-4 text-sm font-semibold uppercase tracking-wider text-zinc-400">Find Neighbors</h2>
        <div className="flex gap-3">
          <div className="flex-1">
            <input type="text" value={neighborNodeId}
              onChange={(e) => setNeighborNodeId(e.target.value)}
              onKeyDown={(e) => { if (e.key === 'Enter') handleNeighbors(); }}
              placeholder="Enter node UUID..." className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600" />
          </div>
          <button onClick={handleNeighbors} disabled={loadingNeighbor || !neighborNodeId.trim()}
            className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50">
            {loadingNeighbor ? 'Loading...' : 'Get Neighbors'}
          </button>
        </div>
      </div>

      {loadingNeighbor && <LoadingSpinner text="Loading neighbors..." />}

      {neighborResult && (
        <div className="mb-6">
          <ResultCard title={`Neighbors (${neighborResult.neighbors.length})`}>
            {neighborResult.neighbors.length > 0 ? (
              <div className="space-y-2">
                {neighborResult.neighbors.map((n, i) => (
                  <div key={i} className="flex items-center justify-between rounded bg-zinc-900/50 px-3 py-2">
                    <span className="font-mono text-xs text-cyan-400">{n.node}</span>
                    <span className="text-sm font-semibold text-zinc-300">{(n.weight * 100).toFixed(0)}%</span>
                  </div>
                ))}
              </div>
            ) : (
              <p className="text-sm text-zinc-500">No neighbors found</p>
            )}
          </ResultCard>
        </div>
      )}
    </div>
  );
}
