'use client';

import { useState } from 'react';
import { analyzeIdentity } from '@/lib/api';
import type { IdentityAnalysisRequest, IdentityAnalysisResponse } from '@/lib/types';
import LoadingSpinner from '@/components/LoadingSpinner';
import ErrorAlert from '@/components/ErrorAlert';
import ResultCard from '@/components/ResultCard';
import JsonBlock from '@/components/JsonBlock';

export default function IdentityPage() {
  const [form, setForm] = useState<IdentityAnalysisRequest>({
    ip_address: '',
    user_agent: '',
    entity_id: '',
    metadata: {},
  });
  const [result, setResult] = useState<IdentityAnalysisResponse | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoading(true);
    try {
      const data = await analyzeIdentity({
        ...form,
        metadata: form.metadata && Object.keys(form.metadata).length > 0 ? form.metadata : undefined,
      });
      setResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div>
      <div className="mb-8">
        <h1 className="text-2xl font-bold text-zinc-100">Identity Analysis</h1>
        <p className="mt-1 text-sm text-zinc-500">Analyze IP addresses, user agents, and entity identity</p>
      </div>

      {error && <ErrorAlert message={error} autoHide={8000} />}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <form onSubmit={handleSubmit} className="space-y-4">
          <div>
            <label className="block text-sm font-medium text-zinc-400">IP Address *</label>
            <input
              type="text"
              required
              value={form.ip_address}
              onChange={(e) => setForm({ ...form, ip_address: e.target.value })}
              placeholder="192.168.1.1"
              className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
            />
          </div>
          <div>
            <label className="block text-sm font-medium text-zinc-400">User Agent *</label>
            <input
              type="text"
              required
              value={form.user_agent}
              onChange={(e) => setForm({ ...form, user_agent: e.target.value })}
              placeholder="Mozilla/5.0..."
              className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
            />
          </div>
          <div>
            <label className="block text-sm font-medium text-zinc-400">Entity ID (optional)</label>
            <input
              type="text"
              value={form.entity_id || ''}
              onChange={(e) => setForm({ ...form, entity_id: e.target.value })}
              placeholder="ent_abc123"
              className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
            />
          </div>
          <button
            type="submit"
            disabled={loading}
            className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50"
          >
            {loading ? 'Analyzing...' : 'Analyze Identity'}
          </button>
        </form>
      </div>

      {loading && <LoadingSpinner text="Analyzing identity..." />}

      {result && (
        <div className="space-y-4">
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
            <ResultCard title="Risk Score">
              <p className={`text-2xl font-bold ${result.risk_score > 0.7 ? 'text-red-400' : result.risk_score > 0.4 ? 'text-yellow-400' : 'text-emerald-400'}`}>
                {(result.risk_score * 100).toFixed(0)}%
              </p>
            </ResultCard>
            <ResultCard title="Confidence">
              <p className="text-2xl font-bold text-zinc-100">{(result.confidence * 100).toFixed(0)}%</p>
            </ResultCard>
            <ResultCard title="Classification">
              <p className={`text-lg font-semibold ${result.is_anomalous ? 'text-red-400' : 'text-emerald-400'}`}>
                {result.classification}
              </p>
            </ResultCard>
          </div>

          {result.risk_factors.length > 0 && (
            <ResultCard title="Risk Factors">
              <ul className="list-inside list-disc space-y-1 text-sm text-zinc-300">
                {result.risk_factors.map((f, i) => (
                  <li key={i}>{f}</li>
                ))}
              </ul>
            </ResultCard>
          )}

          {result.similar_entities.length > 0 && (
            <ResultCard title="Similar Entities">
              <div className="space-y-2">
                {result.similar_entities.map((e, i) => (
                  <div key={i} className="flex items-center justify-between rounded bg-zinc-900/50 px-3 py-2 text-sm">
                    <span className="text-zinc-300">{e.entity_id}</span>
                    <span className="text-zinc-500">{(e.similarity * 100).toFixed(0)}% match</span>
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
