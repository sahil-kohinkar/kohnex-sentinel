'use client';

import { useState } from 'react';
import { analyzeProbability, calculateRisk } from '@/lib/api';
import type { ProbabilityAnalysisResponse, RiskAssessmentResponse } from '@/lib/types';
import LoadingSpinner from '@/components/LoadingSpinner';
import ErrorAlert from '@/components/ErrorAlert';
import ResultCard from '@/components/ResultCard';
import JsonBlock from '@/components/JsonBlock';

export default function ProbabilityPage() {
  const [entityId, setEntityId] = useState('');
  const [threatType, setThreatType] = useState('');
  const [horizonHours, setHorizonHours] = useState(72);

  const [probResult, setProbResult] = useState<ProbabilityAnalysisResponse | null>(null);
  const [riskResult, setRiskResult] = useState<RiskAssessmentResponse | null>(null);

  const [loadingProb, setLoadingProb] = useState(false);
  const [loadingRisk, setLoadingRisk] = useState(false);
  const [error, setError] = useState('');

  const handleProbability = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoadingProb(true);
    try {
      const data = await analyzeProbability({
        entity_id: entityId,
        threat_type: threatType || undefined,
        include_explainability: true,
      });
      setProbResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoadingProb(false);
    }
  };

  const handleRisk = async () => {
    setError('');
    setLoadingRisk(true);
    try {
      const data = await calculateRisk({
        entity_id: entityId,
        horizon_hours: horizonHours,
        include_markov: true,
      });
      setRiskResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoadingRisk(false);
    }
  };

  return (
    <div>
      <div className="mb-8">
        <h1 className="text-2xl font-bold text-zinc-100">Risk & Probability</h1>
        <p className="mt-1 text-sm text-zinc-500">Probability analysis and risk assessment with Markov modeling</p>
      </div>

      {error && <ErrorAlert message={error} autoHide={8000} />}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <form onSubmit={handleProbability} className="space-y-4">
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
          <div className="grid grid-cols-2 gap-4">
            <div>
              <label className="block text-sm font-medium text-zinc-400">Threat Type (optional)</label>
              <input
                type="text"
                value={threatType}
                onChange={(e) => setThreatType(e.target.value)}
                placeholder="malware, phishing, etc."
                className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-zinc-400">Horizon (hours)</label>
              <input
                type="number"
                min={1}
                value={horizonHours}
                onChange={(e) => setHorizonHours(Number(e.target.value))}
                className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600"
              />
            </div>
          </div>
          <div className="flex gap-3">
            <button
              type="submit"
              disabled={loadingProb}
              className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50"
            >
              {loadingProb ? 'Analyzing...' : 'Probability Analysis'}
            </button>
            <button
              type="button"
              onClick={handleRisk}
              disabled={loadingRisk}
              className="rounded-md border border-zinc-600 px-4 py-2 text-sm font-semibold text-zinc-300 transition-colors hover:bg-zinc-800 disabled:opacity-50"
            >
              {loadingRisk ? 'Calculating...' : 'Calculate Risk'}
            </button>
          </div>
        </form>
      </div>

      {(loadingProb || loadingRisk) && <LoadingSpinner text="Processing..." />}

      {probResult && (
        <div className="mb-6 space-y-4">
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <ResultCard title="Overall Probability">
              <p className={`text-3xl font-bold ${probResult.overall_probability > 0.7 ? 'text-red-400' : probResult.overall_probability > 0.4 ? 'text-yellow-400' : 'text-emerald-400'}`}>
                {(probResult.overall_probability * 100).toFixed(0)}%
              </p>
            </ResultCard>
            <ResultCard title="Confidence">
              <p className="text-3xl font-bold text-zinc-100">{(probResult.confidence * 100).toFixed(0)}%</p>
            </ResultCard>
          </div>

          {probResult.assessments.length > 0 && (
            <ResultCard title="Assessments">
              <div className="space-y-3">
                {probResult.assessments.map((a, i) => (
                  <div key={i} className="rounded bg-zinc-900/50 p-3">
                    <div className="flex items-center justify-between">
                      <span className="font-medium text-zinc-200">{a.scenario}</span>
                      <span className={`font-semibold ${a.probability > 0.7 ? 'text-red-400' : a.probability > 0.4 ? 'text-yellow-400' : 'text-emerald-400'}`}>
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
            <JsonBlock data={probResult} />
          </ResultCard>
        </div>
      )}

      {riskResult && (
        <div className="space-y-4">
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
            <ResultCard title="Current Risk">
              <p className={`text-2xl font-bold ${riskResult.current_risk > 0.7 ? 'text-red-400' : riskResult.current_risk > 0.4 ? 'text-yellow-400' : 'text-emerald-400'}`}>
                {(riskResult.current_risk * 100).toFixed(0)}%
              </p>
            </ResultCard>
            <ResultCard title="Projected Risk">
              <p className={`text-2xl font-bold ${riskResult.projected_risk > 0.7 ? 'text-red-400' : riskResult.projected_risk > 0.4 ? 'text-yellow-400' : 'text-emerald-400'}`}>
                {(riskResult.projected_risk * 100).toFixed(0)}%
              </p>
            </ResultCard>
            <ResultCard title="Confidence">
              <p className="text-2xl font-bold text-zinc-100">{(riskResult.confidence * 100).toFixed(0)}%</p>
            </ResultCard>
          </div>

          {riskResult.markov_chain.length > 0 && (
            <ResultCard title="Markov Chain States">
              <div className="max-h-48 space-y-1 overflow-y-auto">
                {riskResult.markov_chain.map((m, i) => (
                  <div key={i} className="flex items-center justify-between rounded bg-zinc-900/50 px-3 py-2 text-sm">
                    <div>
                      <span className="text-zinc-300">{m.state}</span>
                      <span className="ml-2 text-xs text-zinc-600">from {m.transition_from}</span>
                    </div>
                    <span className="text-cyan-400">{(m.probability * 100).toFixed(1)}%</span>
                  </div>
                ))}
              </div>
            </ResultCard>
          )}

          <ResultCard title="Raw Risk Response">
            <JsonBlock data={riskResult} />
          </ResultCard>
        </div>
      )}
    </div>
  );
}
