'use client';

import { useState } from 'react';
import { analyzeTemporal, getPredictions } from '@/lib/api';
import type { TemporalAnalysisResponse } from '@/lib/types';
import LoadingSpinner from '@/components/LoadingSpinner';
import ErrorAlert from '@/components/ErrorAlert';
import ResultCard from '@/components/ResultCard';
import JsonBlock from '@/components/JsonBlock';

export default function TemporalPage() {
  const [form, setForm] = useState({ entity_id: '', lookback_hours: 24, forecast_hours: 48 });
  const [result, setResult] = useState<TemporalAnalysisResponse | null>(null);
  const [loading, setLoading] = useState(false);
  const [loadingPredictions, setLoadingPredictions] = useState(false);
  const [error, setError] = useState('');

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoading(true);
    try {
      const data = await analyzeTemporal({
        entity_id: form.entity_id,
        lookback_hours: form.lookback_hours,
        forecast_hours: form.forecast_hours,
      });
      setResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoading(false);
    }
  };

  const handlePredictions = async () => {
    setError('');
    setLoadingPredictions(true);
    try {
      const data = await getPredictions();
      setResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoadingPredictions(false);
    }
  };

  return (
    <div>
      <div className="mb-8">
        <h1 className="text-2xl font-bold text-zinc-100">Temporal Analysis</h1>
        <p className="mt-1 text-sm text-zinc-500">Time-series threat forecasting and attack chain prediction</p>
      </div>

      {error && <ErrorAlert message={error} autoHide={8000} />}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <form onSubmit={handleSubmit} className="space-y-4">
          <div>
            <label className="block text-sm font-medium text-zinc-400">Entity ID *</label>
            <input
              type="text"
              required
              value={form.entity_id}
              onChange={(e) => setForm({ ...form, entity_id: e.target.value })}
              placeholder="ent_abc123"
              className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
            />
          </div>
          <div className="grid grid-cols-2 gap-4">
            <div>
              <label className="block text-sm font-medium text-zinc-400">Lookback (hours)</label>
              <input
                type="number"
                min={1}
                value={form.lookback_hours}
                onChange={(e) => setForm({ ...form, lookback_hours: Number(e.target.value) })}
                className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-zinc-400">Forecast (hours)</label>
              <input
                type="number"
                min={1}
                value={form.forecast_hours}
                onChange={(e) => setForm({ ...form, forecast_hours: Number(e.target.value) })}
                className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
              />
            </div>
          </div>
          <div className="flex gap-3">
            <button
              type="submit"
              disabled={loading}
              className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50"
            >
              {loading ? 'Analyzing...' : 'Analyze Temporal'}
            </button>
            <button
              type="button"
              onClick={handlePredictions}
              disabled={loadingPredictions}
              className="rounded-md border border-zinc-600 px-4 py-2 text-sm font-semibold text-zinc-300 transition-colors hover:bg-zinc-800 disabled:opacity-50"
            >
              {loadingPredictions ? 'Loading...' : 'Stub Predictions'}
            </button>
          </div>
        </form>
      </div>

      {(loading || loadingPredictions) && <LoadingSpinner text="Running temporal analysis..." />}

      {result && (
        <div className="space-y-4">
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
            <ResultCard title="Current Score">
              <p className={`text-2xl font-bold ${result.current_score > 0.7 ? 'text-red-400' : result.current_score > 0.4 ? 'text-yellow-400' : 'text-emerald-400'}`}>
                {(result.current_score * 100).toFixed(0)}%
              </p>
            </ResultCard>
            <ResultCard title="Trend">
              <p className="text-2xl font-bold text-cyan-400">{result.trend}</p>
            </ResultCard>
            <ResultCard title="Entity">
              <p className="text-lg font-semibold text-zinc-100">{result.entity_id}</p>
            </ResultCard>
          </div>

          {result.forecast.length > 0 && (
            <ResultCard title="Forecast ({result.forecast.length} points)">
              <div className="max-h-48 space-y-1 overflow-y-auto">
                {result.forecast.map((p, i) => (
                  <div key={i} className="flex items-center justify-between rounded bg-zinc-900/50 px-2 py-1 text-xs">
                    <span className="text-zinc-400">{new Date(p.timestamp).toLocaleString()}</span>
                    <span className="text-cyan-400">{p.value.toFixed(4)}</span>
                  </div>
                ))}
              </div>
            </ResultCard>
          )}

          {result.future_risk_scores.length > 0 && (
            <ResultCard title="Future Risk Scores">
              <div className="max-h-48 space-y-1 overflow-y-auto">
                {result.future_risk_scores.map((r, i) => (
                  <div key={i} className="flex items-center justify-between rounded bg-zinc-900/50 px-2 py-1 text-xs">
                    <span className="text-zinc-400">{new Date(r.timestamp).toLocaleString()}</span>
                    <span className={`font-semibold ${r.probability > 0.7 ? 'text-red-400' : r.probability > 0.4 ? 'text-yellow-400' : 'text-emerald-400'}`}>
                      {(r.probability * 100).toFixed(0)}%
                    </span>
                    <span className="text-zinc-500">{r.severity}</span>
                  </div>
                ))}
              </div>
            </ResultCard>
          )}

          {result.attack_chains.length > 0 && (
            <ResultCard title="Attack Chains">
              <div className="space-y-3">
                {result.attack_chains.map((chain, i) => (
                  <div key={i} className="rounded bg-zinc-900/50 p-3">
                    <p className="mb-1 text-xs text-zinc-500">Chain {i + 1}</p>
                    <div className="flex flex-wrap gap-1">
                      {chain.stages.map((stage, j) => (
                        <span key={j} className="rounded bg-zinc-800 px-2 py-0.5 text-xs text-zinc-300">
                          {stage}
                        </span>
                      ))}
                    </div>
                    {chain.probability !== undefined && (
                      <p className="mt-1 text-xs text-zinc-500">
                        Probability: {(chain.probability * 100).toFixed(0)}%
                      </p>
                    )}
                  </div>
                ))}
              </div>
            </ResultCard>
          )}

          <ResultCard title="Raw Response">
            <JsonBlock data={result} />
          </ResultCard>
        </div>
      )}
    </div>
  );
}
