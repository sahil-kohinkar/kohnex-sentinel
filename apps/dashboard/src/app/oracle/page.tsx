'use client';

import { useState } from 'react';
import { generateDecision, preserveEvidence } from '@/lib/api';
import type { DecisionResponse, EvidenceResponse } from '@/lib/types';
import LoadingSpinner from '@/components/LoadingSpinner';
import ErrorAlert from '@/components/ErrorAlert';
import ResultCard from '@/components/ResultCard';
import JsonBlock from '@/components/JsonBlock';

export default function OraclePage() {
  const [form, setForm] = useState({
    entity_id: '',
    risk_score: 0.5,
    anomaly_score: 0.5,
    threat_score: 0.5,
  });
  const [evidForm, setEvidForm] = useState({
    entity_id: '',
    evidence_type: 'log',
    data_json: '{}',
  });

  const [decisionResult, setDecisionResult] = useState<DecisionResponse | null>(null);
  const [evidenceResult, setEvidenceResult] = useState<EvidenceResponse | null>(null);

  const [loadingDecision, setLoadingDecision] = useState(false);
  const [loadingEvidence, setLoadingEvidence] = useState(false);
  const [error, setError] = useState('');

  const handleDecision = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoadingDecision(true);
    try {
      const data = await generateDecision(form);
      setDecisionResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoadingDecision(false);
    }
  };

  const handleEvidence = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoadingEvidence(true);
    try {
      const data = await preserveEvidence({
        entity_id: evidForm.entity_id,
        evidence_type: evidForm.evidence_type,
        data: JSON.parse(evidForm.data_json || '{}'),
      });
      setEvidenceResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoadingEvidence(false);
    }
  };

  return (
    <div>
      <div className="mb-8">
        <h1 className="text-2xl font-bold text-zinc-100">Oracle Decision Engine</h1>
        <p className="mt-1 text-sm text-zinc-500">AI-powered threat decisions and evidence preservation</p>
      </div>

      {error && <ErrorAlert message={error} autoHide={8000} />}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <h2 className="mb-4 text-sm font-semibold uppercase tracking-wider text-zinc-400">Generate Decision</h2>
        <form onSubmit={handleDecision} className="space-y-4">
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
          <div className="grid grid-cols-3 gap-4">
            <div>
              <label className="block text-sm font-medium text-zinc-400">Risk Score</label>
              <input
                type="number"
                min={0}
                max={1}
                step={0.05}
                value={form.risk_score}
                onChange={(e) => setForm({ ...form, risk_score: Number(e.target.value) })}
                className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-zinc-400">Anomaly Score</label>
              <input
                type="number"
                min={0}
                max={1}
                step={0.05}
                value={form.anomaly_score}
                onChange={(e) => setForm({ ...form, anomaly_score: Number(e.target.value) })}
                className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-zinc-400">Threat Score</label>
              <input
                type="number"
                min={0}
                max={1}
                step={0.05}
                value={form.threat_score}
                onChange={(e) => setForm({ ...form, threat_score: Number(e.target.value) })}
                className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
              />
            </div>
          </div>
          <button
            type="submit"
            disabled={loadingDecision}
            className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50"
          >
            {loadingDecision ? 'Generating...' : 'Generate Decision'}
          </button>
        </form>
      </div>

      {loadingDecision && <LoadingSpinner text="Consulting oracle..." />}

      {decisionResult && (
        <div className="mb-6 space-y-4">
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
            <ResultCard title="Decision">
              <p className={`text-lg font-bold ${decisionResult.decision === 'block' || decisionResult.decision === 'escalate' ? 'text-red-400' : decisionResult.decision === 'review' ? 'text-yellow-400' : 'text-emerald-400'}`}>
                {decisionResult.decision.toUpperCase()}
              </p>
            </ResultCard>
            <ResultCard title="Confidence">
              <p className="text-2xl font-bold text-zinc-100">{(decisionResult.confidence * 100).toFixed(0)}%</p>
            </ResultCard>
            <ResultCard title="Quorum Consensus">
              <p className={`text-lg font-semibold ${decisionResult.quorum.consensus === 'unanimous' ? 'text-emerald-400' : 'text-yellow-400'}`}>
                {decisionResult.quorum.consensus}
              </p>
            </ResultCard>
          </div>

          <ResultCard title="Reasoning">
            <p className="text-sm text-zinc-300">{decisionResult.reasoning}</p>
          </ResultCard>

          <ResultCard title="Votes ({decisionResult.votes.length})">
            <div className="space-y-2">
              {decisionResult.votes.map((v, i) => (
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

          <ResultCard title="Raw Decision Response">
            <JsonBlock data={decisionResult} />
          </ResultCard>
        </div>
      )}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <h2 className="mb-4 text-sm font-semibold uppercase tracking-wider text-zinc-400">Preserve Evidence</h2>
        <form onSubmit={handleEvidence} className="space-y-4">
          <div className="grid grid-cols-2 gap-4">
            <div>
              <label className="block text-sm font-medium text-zinc-400">Entity ID *</label>
              <input
                type="text"
                required
                value={evidForm.entity_id}
                onChange={(e) => setEvidForm({ ...evidForm, entity_id: e.target.value })}
                placeholder="ent_abc123"
                className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-zinc-400">Evidence Type *</label>
              <input
                type="text"
                required
                value={evidForm.evidence_type}
                onChange={(e) => setEvidForm({ ...evidForm, evidence_type: e.target.value })}
                placeholder="log, packet, alert"
                className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
              />
            </div>
          </div>
          <div>
            <label className="block text-sm font-medium text-zinc-400">Data (JSON)</label>
            <textarea
              rows={4}
              value={evidForm.data_json}
              onChange={(e) => setEvidForm({ ...evidForm, data_json: e.target.value })}
              className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
            />
          </div>
          <button
            type="submit"
            disabled={loadingEvidence}
            className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50"
          >
            {loadingEvidence ? 'Preserving...' : 'Preserve Evidence'}
          </button>
        </form>
      </div>

      {loadingEvidence && <LoadingSpinner text="Preserving evidence..." />}

      {evidenceResult && (
        <div className="space-y-4">
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
            <ResultCard title="Preserved">
              <p className={`text-2xl font-bold ${evidenceResult.preserved ? 'text-emerald-400' : 'text-red-400'}`}>
                {evidenceResult.preserved ? 'Yes' : 'No'}
              </p>
            </ResultCard>
            <ResultCard title="Hash">
              <p className="break-all text-sm font-mono text-zinc-300">{evidenceResult.hash}</p>
            </ResultCard>
            <ResultCard title="Timestamp">
              <p className="text-sm text-zinc-300">{new Date(evidenceResult.timestamp).toLocaleString()}</p>
            </ResultCard>
          </div>
          <ResultCard title="Raw Evidence Response">
            <JsonBlock data={evidenceResult} />
          </ResultCard>
        </div>
      )}
    </div>
  );
}
