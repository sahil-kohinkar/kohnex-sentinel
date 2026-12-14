'use client';

import { useState } from 'react';
import { evaluateNoise, registerPattern, getPatternStats } from '@/lib/api';
import type { NoiseResult, RegisterPatternResponse, PatternStatsResponse } from '@/lib/types';
import LoadingSpinner from '@/components/LoadingSpinner';
import ErrorAlert from '@/components/ErrorAlert';
import ResultCard from '@/components/ResultCard';

export default function HabituationPage() {
  const [evalForm, setEvalForm] = useState({ pattern_hash: '', risk_score: 0.5, event_count: 100 });
  const [regForm, setRegForm] = useState({ pattern_hash: '', risk_score: 0.5 });
  const [statHash, setStatHash] = useState('');

  const [noiseResult, setNoiseResult] = useState<NoiseResult | null>(null);
  const [regResult, setRegResult] = useState<RegisterPatternResponse | null>(null);
  const [statsResult, setStatsResult] = useState<PatternStatsResponse | null>(null);

  const [loadingEval, setLoadingEval] = useState(false);
  const [loadingReg, setLoadingReg] = useState(false);
  const [loadingStats, setLoadingStats] = useState(false);
  const [error, setError] = useState('');

  const handleEvaluate = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoadingEval(true);
    try {
      const data = await evaluateNoise(evalForm);
      setNoiseResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoadingEval(false);
    }
  };

  const handleRegister = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoadingReg(true);
    try {
      const data = await registerPattern(regForm);
      setRegResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoadingReg(false);
    }
  };

  const handleStats = async () => {
    if (!statHash.trim()) return;
    setError('');
    setLoadingStats(true);
    try {
      const data = await getPatternStats(statHash.trim());
      setStatsResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoadingStats(false);
    }
  };

  return (
    <div>
      <div className="mb-8">
        <h1 className="text-2xl font-bold text-zinc-100">Habituation Engine</h1>
        <p className="mt-1 text-sm text-zinc-500">Rotifer noise suppression and pattern habituation analysis</p>
      </div>

      {error && <ErrorAlert message={error} autoHide={8000} />}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <h2 className="mb-4 text-sm font-semibold uppercase tracking-wider text-zinc-400">Evaluate Noise</h2>
        <form onSubmit={handleEvaluate} className="space-y-4">
          <div>
            <label className="block text-sm font-medium text-zinc-400">Pattern Hash *</label>
            <input type="text" required value={evalForm.pattern_hash}
              onChange={(e) => setEvalForm({ ...evalForm, pattern_hash: e.target.value })}
              placeholder="sha256:..." className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600" />
          </div>
          <div className="grid grid-cols-2 gap-4">
            <div>
              <label className="block text-sm font-medium text-zinc-400">Risk Score</label>
              <input type="number" min={0} max={1} step={0.05} value={evalForm.risk_score}
                onChange={(e) => setEvalForm({ ...evalForm, risk_score: Number(e.target.value) })}
                className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600" />
            </div>
            <div>
              <label className="block text-sm font-medium text-zinc-400">Event Count</label>
              <input type="number" min={0} value={evalForm.event_count}
                onChange={(e) => setEvalForm({ ...evalForm, event_count: Number(e.target.value) })}
                className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600" />
            </div>
          </div>
          <button type="submit" disabled={loadingEval}
            className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50">
            {loadingEval ? 'Evaluating...' : 'Evaluate Noise'}
          </button>
        </form>
      </div>

      {loadingEval && <LoadingSpinner text="Evaluating habituation..." />}

      {noiseResult && (
        <div className="mb-6 grid grid-cols-1 gap-4 sm:grid-cols-3">
          <ResultCard title="Noise Score">
            <p className="text-2xl font-bold text-zinc-100">{(noiseResult.noise_score * 100).toFixed(0)}%</p>
          </ResultCard>
          <ResultCard title="Suppress">
            <p className={`text-2xl font-bold ${noiseResult.suppress ? 'text-emerald-400' : 'text-zinc-400'}`}>
              {noiseResult.suppress ? 'YES' : 'NO'}
            </p>
          </ResultCard>
          <ResultCard title="Confidence">
            <p className="text-2xl font-bold text-zinc-100">{(noiseResult.confidence * 100).toFixed(0)}%</p>
          </ResultCard>
        </div>
      )}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <h2 className="mb-4 text-sm font-semibold uppercase tracking-wider text-zinc-400">Register Pattern</h2>
        <form onSubmit={handleRegister} className="space-y-4">
          <div>
            <label className="block text-sm font-medium text-zinc-400">Pattern Hash *</label>
            <input type="text" required value={regForm.pattern_hash}
              onChange={(e) => setRegForm({ ...regForm, pattern_hash: e.target.value })}
              placeholder="sha256:..." className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600" />
          </div>
          <div>
            <label className="block text-sm font-medium text-zinc-400">Risk Score</label>
            <input type="number" min={0} max={1} step={0.05} value={regForm.risk_score}
              onChange={(e) => setRegForm({ ...regForm, risk_score: Number(e.target.value) })}
              className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600" />
          </div>
          <button type="submit" disabled={loadingReg}
            className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50">
            {loadingReg ? 'Registering...' : 'Register Pattern'}
          </button>
        </form>
      </div>

      {regResult && (
        <div className="mb-6">
          <ResultCard title="Registration Result">
            <p className="text-sm text-zinc-300">Status: <span className="font-semibold text-emerald-400">{regResult.status}</span></p>
          </ResultCard>
        </div>
      )}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <h2 className="mb-4 text-sm font-semibold uppercase tracking-wider text-zinc-400">Pattern Stats</h2>
        <div className="flex gap-3">
          <div className="flex-1">
            <input type="text" value={statHash}
              onChange={(e) => setStatHash(e.target.value)}
              onKeyDown={(e) => { if (e.key === 'Enter') handleStats(); }}
              placeholder="Enter pattern hash..." className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600" />
          </div>
          <button onClick={handleStats} disabled={loadingStats || !statHash.trim()}
            className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50">
            {loadingStats ? 'Loading...' : 'Get Stats'}
          </button>
        </div>
      </div>

      {loadingStats && <LoadingSpinner text="Loading pattern stats..." />}

      {statsResult && (
        <div className="mb-6 grid grid-cols-1 gap-4 sm:grid-cols-3">
          <ResultCard title="Occurrence Count">
            <p className="text-2xl font-bold text-zinc-100">{statsResult.occurrence_count}</p>
          </ResultCard>
          <ResultCard title="Suppression Score">
            <p className="text-2xl font-bold text-zinc-100">{(statsResult.suppression_score * 100).toFixed(0)}%</p>
          </ResultCard>
          <ResultCard title="Confidence">
            <p className="text-2xl font-bold text-zinc-100">{(statsResult.confidence * 100).toFixed(0)}%</p>
          </ResultCard>
        </div>
      )}
    </div>
  );
}
