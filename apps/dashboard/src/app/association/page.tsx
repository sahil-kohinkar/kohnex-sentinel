'use client';

import { useState } from 'react';
import { learnPattern, queryPattern, getAssociationStats } from '@/lib/api';
import type { LearnPatternResponse, AssociationResult, AssociationStatsResponse } from '@/lib/types';
import LoadingSpinner from '@/components/LoadingSpinner';
import ErrorAlert from '@/components/ErrorAlert';
import ResultCard from '@/components/ResultCard';

export default function AssociationPage() {
  const [learnForm, setLearnForm] = useState({ attack_type: '', events: '' });
  const [queryForm, setQueryForm] = useState({ events: '' });
  const [statId, setStatId] = useState('');

  const [learnResult, setLearnResult] = useState<LearnPatternResponse | null>(null);
  const [queryResult, setQueryResult] = useState<AssociationResult | null>(null);
  const [statsResult, setStatsResult] = useState<AssociationStatsResponse | null>(null);

  const [loadingLearn, setLoadingLearn] = useState(false);
  const [loadingQuery, setLoadingQuery] = useState(false);
  const [loadingStats, setLoadingStats] = useState(false);
  const [error, setError] = useState('');

  const parseEvents = (s: string) => s.split(',').map((x) => x.trim()).filter(Boolean);

  const handleLearn = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoadingLearn(true);
    try {
      const data = await learnPattern({
        attack_type: learnForm.attack_type,
        event_sequence: parseEvents(learnForm.events),
      });
      setLearnResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoadingLearn(false);
    }
  };

  const handleQuery = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoadingQuery(true);
    try {
      const data = await queryPattern({ event_sequence: parseEvents(queryForm.events) });
      setQueryResult(data);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Request failed');
    } finally {
      setLoadingQuery(false);
    }
  };

  const handleStats = async () => {
    if (!statId.trim()) return;
    setError('');
    setLoadingStats(true);
    try {
      const data = await getAssociationStats(statId.trim());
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
        <h1 className="text-2xl font-bold text-zinc-100">Associative Memory Engine</h1>
        <p className="mt-1 text-sm text-zinc-500">Nematode pattern learning and threat association recall</p>
      </div>

      {error && <ErrorAlert message={error} autoHide={8000} />}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <h2 className="mb-4 text-sm font-semibold uppercase tracking-wider text-zinc-400">Learn Attack Pattern</h2>
        <form onSubmit={handleLearn} className="space-y-4">
          <div>
            <label className="block text-sm font-medium text-zinc-400">Attack Type *</label>
            <input type="text" required value={learnForm.attack_type}
              onChange={(e) => setLearnForm({ ...learnForm, attack_type: e.target.value })}
              placeholder="credential_stuffing, privilege_escalation, ..."
              className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600" />
          </div>
          <div>
            <label className="block text-sm font-medium text-zinc-400">Event Sequence *</label>
            <input type="text" required value={learnForm.events}
              onChange={(e) => setLearnForm({ ...learnForm, events: e.target.value })}
              placeholder="recon, api_enumeration, admin_access (comma separated)"
              className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600" />
          </div>
          <button type="submit" disabled={loadingLearn}
            className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50">
            {loadingLearn ? 'Learning...' : 'Learn Pattern'}
          </button>
        </form>
      </div>

      {loadingLearn && <LoadingSpinner text="Learning attack pattern..." />}

      {learnResult && (
        <div className="mb-6 grid grid-cols-1 gap-4 sm:grid-cols-2">
          <ResultCard title="Status">
            <p className="text-lg font-semibold text-emerald-400">{learnResult.status}</p>
          </ResultCard>
          <ResultCard title="Pattern ID">
            <p className="break-all text-sm font-mono text-zinc-300">{learnResult.pattern_id}</p>
          </ResultCard>
        </div>
      )}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <h2 className="mb-4 text-sm font-semibold uppercase tracking-wider text-zinc-400">Query Pattern</h2>
        <form onSubmit={handleQuery} className="space-y-4">
          <div>
            <label className="block text-sm font-medium text-zinc-400">Event Sequence *</label>
            <input type="text" required value={queryForm.events}
              onChange={(e) => setQueryForm({ ...queryForm, events: e.target.value })}
              placeholder="recon, api_enumeration (comma separated)"
              className="mt-1 w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600" />
          </div>
          <button type="submit" disabled={loadingQuery}
            className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50">
            {loadingQuery ? 'Querying...' : 'Query'}
          </button>
        </form>
      </div>

      {loadingQuery && <LoadingSpinner text="Querying associative memory..." />}

      {queryResult && (
        <div className="mb-6 grid grid-cols-1 gap-4 sm:grid-cols-3">
          <ResultCard title="Attack Type">
            <p className="text-lg font-semibold text-zinc-100">{queryResult.attack_type}</p>
          </ResultCard>
          <ResultCard title="Confidence">
            <p className="text-2xl font-bold text-zinc-100">{(queryResult.confidence * 100).toFixed(0)}%</p>
          </ResultCard>
          <ResultCard title="Association Strength">
            <p className="text-2xl font-bold text-cyan-400">{(queryResult.association_strength * 100).toFixed(0)}%</p>
          </ResultCard>
        </div>
      )}

      <div className="mb-8 rounded-lg border border-zinc-800 bg-zinc-900/30 p-6">
        <h2 className="mb-4 text-sm font-semibold uppercase tracking-wider text-zinc-400">Pattern Stats</h2>
        <div className="flex gap-3">
          <div className="flex-1">
            <input type="text" value={statId}
              onChange={(e) => setStatId(e.target.value)}
              onKeyDown={(e) => { if (e.key === 'Enter') handleStats(); }}
              placeholder="Enter pattern ID (UUID)..." className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:border-cyan-600 focus:outline-none focus:ring-1 focus:ring-cyan-600" />
          </div>
          <button onClick={handleStats} disabled={loadingStats || !statId.trim()}
            className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-cyan-500 disabled:opacity-50">
            {loadingStats ? 'Loading...' : 'Get Stats'}
          </button>
        </div>
      </div>

      {loadingStats && <LoadingSpinner text="Loading pattern stats..." />}

      {statsResult && (
        <div className="mb-6 grid grid-cols-1 gap-4 sm:grid-cols-3">
          <ResultCard title="Frequency">
            <p className="text-2xl font-bold text-zinc-100">{statsResult.frequency}</p>
          </ResultCard>
          <ResultCard title="Association Strength">
            <p className="text-2xl font-bold text-cyan-400">{(statsResult.association_strength * 100).toFixed(0)}%</p>
          </ResultCard>
          <ResultCard title="Confidence">
            <p className="text-2xl font-bold text-zinc-100">{(statsResult.confidence * 100).toFixed(0)}%</p>
          </ResultCard>
        </div>
      )}
    </div>
  );
}
