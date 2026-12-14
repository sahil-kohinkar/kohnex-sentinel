'use client';

import { useEffect, useState } from 'react';

const API_BASE = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';
const API_KEY = process.env.NEXT_PUBLIC_API_KEY;

interface Ioc {
  id: string;
  indicator_type: string;
  indicator_value: string;
  confidence: number;
  severity: string;
  source: string;
  description: string | null;
  first_seen: string;
  last_seen: string;
  expires_at: string | null;
  tags: string[] | null;
  active: boolean;
}

interface IocMatch {
  id: string;
  ioc_id: string;
  entity_id: string | null;
  match_type: string;
  match_value: string;
  context: Record<string, unknown> | null;
  matched_at: string;
}

const SEVERITY_COLORS: Record<string, string> = {
  critical: '#ef4444',
  high: '#f97316',
  medium: '#eab308',
  low: '#22c55e',
};

const TYPE_COLORS: Record<string, string> = {
  ip: '#06b6d4',
  ipv4: '#06b6d4',
  ipv6: '#0891b2',
  domain: '#8b5cf6',
  url: '#ec4899',
  hash_md5: '#22c55e',
  hash_sha256: '#16a34a',
  email: '#f59e0b',
};

export default function ThreatIntelPage() {
  const [iocs, setIocs] = useState<Ioc[]>([]);
  const [matches, setMatches] = useState<IocMatch[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [showForm, setShowForm] = useState(false);
  const [form, setForm] = useState({
    indicator_type: 'ip',
    indicator_value: '',
    severity: 'medium',
    confidence: 0.5,
    source: 'manual',
    description: '',
    tags: '',
  });

  const apiGet = async (path: string) => {
    const res = await fetch(`${API_BASE}${path}`, {
      headers: { ...(API_KEY ? { 'X-API-Key': API_KEY } : {}) },
    });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    return res.json();
  };

  const apiPost = async (path: string, body: unknown) => {
    const res = await fetch(`${API_BASE}${path}`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        ...(API_KEY ? { 'X-API-Key': API_KEY } : {}),
      },
      body: JSON.stringify(body),
    });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    return res.json();
  };

  const fetchData = async () => {
    setLoading(true);
    setError('');
    try {
      const [iocData, matchData] = await Promise.all([
        apiGet('/threat-intel/iocs'),
        apiGet('/threat-intel/matches'),
      ]);
      setIocs(iocData);
      setMatches(matchData);
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : 'Failed to load data');
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => { fetchData(); }, []);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await apiPost('/threat-intel/iocs', {
        indicator_type: form.indicator_type,
        indicator_value: form.indicator_value,
        severity: form.severity,
        confidence: form.confidence,
        source: form.source || 'manual',
        description: form.description || null,
        tags: form.tags ? form.tags.split(',').map((t: string) => t.trim()) : null,
      });
      setShowForm(false);
      setForm({ indicator_type: 'ip', indicator_value: '', severity: 'medium', confidence: 0.5, source: 'manual', description: '', tags: '' });
      fetchData();
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : 'Failed to add IOC');
    }
  };

  const severityCount = (sev: string) => iocs.filter(i => i.severity === sev).length;
  const typeCount = (t: string) => iocs.filter(i => i.indicator_type === t).length;

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-zinc-100">Threat Intelligence</h1>
          <p className="mt-1 text-sm text-zinc-500">IOC management & indicator matching</p>
        </div>
        <div className="flex items-center gap-3">
          <span className="text-xs text-zinc-500">{iocs.length} IOCs</span>
          <span className="text-xs text-zinc-500">{matches.length} matches</span>
          <button
            onClick={() => setShowForm(!showForm)}
            className="rounded-md bg-cyan-600 px-3 py-1.5 text-xs font-medium text-white hover:bg-cyan-500"
          >
            {showForm ? 'Cancel' : '+ Add IOC'}
          </button>
        </div>
      </div>

      {error && (
        <div className="rounded-lg border border-red-800 bg-red-950/30 px-4 py-3 text-sm text-red-400">
          {error}
        </div>
      )}

      {showForm && (
        <form onSubmit={handleSubmit} className="rounded-lg border border-zinc-800 bg-zinc-900/40 p-4">
          <h3 className="mb-3 text-xs font-semibold uppercase tracking-wider text-zinc-500">New Indicator</h3>
          <div className="grid grid-cols-2 gap-4">
            <div>
              <label className="mb-1 block text-xs text-zinc-400">Type</label>
              <select
                value={form.indicator_type}
                onChange={e => setForm({ ...form, indicator_type: e.target.value })}
                className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-xs text-zinc-200"
              >
                {['ip', 'ipv4', 'ipv6', 'domain', 'url', 'hash_md5', 'hash_sha256', 'email'].map(t => (
                  <option key={t} value={t}>{t}</option>
                ))}
              </select>
            </div>
            <div>
              <label className="mb-1 block text-xs text-zinc-400">Value</label>
              <input
                type="text"
                value={form.indicator_value}
                onChange={e => setForm({ ...form, indicator_value: e.target.value })}
                placeholder="10.0.0.1"
                className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-xs text-zinc-200"
                required
              />
            </div>
            <div>
              <label className="mb-1 block text-xs text-zinc-400">Severity</label>
              <select
                value={form.severity}
                onChange={e => setForm({ ...form, severity: e.target.value })}
                className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-xs text-zinc-200"
              >
                {['low', 'medium', 'high', 'critical'].map(s => (
                  <option key={s} value={s}>{s}</option>
                ))}
              </select>
            </div>
            <div>
              <label className="mb-1 block text-xs text-zinc-400">Confidence (0–1)</label>
              <input
                type="range"
                min="0"
                max="1"
                step="0.05"
                value={form.confidence}
                onChange={e => setForm({ ...form, confidence: parseFloat(e.target.value) })}
                className="w-full"
              />
              <span className="text-xs text-zinc-500">{form.confidence.toFixed(2)}</span>
            </div>
            <div>
              <label className="mb-1 block text-xs text-zinc-400">Source</label>
              <input
                type="text"
                value={form.source}
                onChange={e => setForm({ ...form, source: e.target.value })}
                placeholder="manual"
                className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-xs text-zinc-200"
              />
            </div>
            <div>
              <label className="mb-1 block text-xs text-zinc-400">Tags (comma-separated)</label>
              <input
                type="text"
                value={form.tags}
                onChange={e => setForm({ ...form, tags: e.target.value })}
                placeholder="c2, malware"
                className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-xs text-zinc-200"
              />
            </div>
          </div>
          <div className="mt-3">
            <label className="mb-1 block text-xs text-zinc-400">Description</label>
            <textarea
              value={form.description}
              onChange={e => setForm({ ...form, description: e.target.value })}
              placeholder="Optional description"
              className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-xs text-zinc-200"
              rows={2}
            />
          </div>
          <div className="mt-4 flex justify-end">
            <button type="submit" className="rounded-md bg-cyan-600 px-4 py-2 text-xs font-medium text-white hover:bg-cyan-500">
              Add Indicator
            </button>
          </div>
        </form>
      )}

      {loading ? (
        <div className="flex items-center justify-center py-20">
          <div className="h-6 w-6 animate-spin rounded-full border-2 border-cyan-500 border-t-transparent" />
        </div>
      ) : (
        <>
          <div className="grid grid-cols-2 gap-4">
            <div className="rounded-lg border border-zinc-800 bg-zinc-900/40 p-4">
              <h3 className="mb-2 text-xs font-semibold uppercase tracking-wider text-zinc-500">By Severity</h3>
              <div className="space-y-2">
                {['critical', 'high', 'medium', 'low'].map(s => (
                  <div key={s} className="flex items-center justify-between">
                    <div className="flex items-center gap-2">
                      <span className="h-2 w-2 rounded-full" style={{ backgroundColor: SEVERITY_COLORS[s] }} />
                      <span className="text-xs capitalize text-zinc-400">{s}</span>
                    </div>
                    <span className="text-xs font-medium text-zinc-200">{severityCount(s)}</span>
                  </div>
                ))}
              </div>
            </div>
            <div className="rounded-lg border border-zinc-800 bg-zinc-900/40 p-4">
              <h3 className="mb-2 text-xs font-semibold uppercase tracking-wider text-zinc-500">By Type</h3>
              <div className="space-y-2">
                {Object.keys(TYPE_COLORS).map(t => (
                  <div key={t} className="flex items-center justify-between">
                    <div className="flex items-center gap-2">
                      <span className="h-2 w-2 rounded-full" style={{ backgroundColor: TYPE_COLORS[t] }} />
                      <span className="text-xs text-zinc-400">{t}</span>
                    </div>
                    <span className="text-xs font-medium text-zinc-200">{typeCount(t)}</span>
                  </div>
                ))}
              </div>
            </div>
          </div>

          {iocs.length > 0 && (
            <div className="overflow-x-auto rounded-lg border border-zinc-800">
              <table className="w-full text-left text-sm">
                <thead className="border-b border-zinc-800 bg-zinc-900/60">
                  <tr>
                    <th className="px-4 py-3 font-medium text-zinc-400">Type</th>
                    <th className="px-4 py-3 font-medium text-zinc-400">Value</th>
                    <th className="px-4 py-3 font-medium text-zinc-400">Severity</th>
                    <th className="px-4 py-3 font-medium text-zinc-400">Confidence</th>
                    <th className="px-4 py-3 font-medium text-zinc-400">Source</th>
                    <th className="px-4 py-3 font-medium text-zinc-400">Tags</th>
                    <th className="px-4 py-3 font-medium text-zinc-400">Last Seen</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-zinc-800/50">
                  {iocs.map(ioc => (
                    <tr key={ioc.id} className="transition-colors hover:bg-zinc-800/20">
                      <td className="px-4 py-3">
                        <span
                          className="rounded px-2 py-0.5 text-xs font-medium"
                          style={{ backgroundColor: `${TYPE_COLORS[ioc.indicator_type] ?? '#06b6d4'}20`, color: TYPE_COLORS[ioc.indicator_type] ?? '#06b6d4' }}
                        >
                          {ioc.indicator_type}
                        </span>
                      </td>
                      <td className="px-4 py-3 font-mono text-xs text-zinc-200">{ioc.indicator_value}</td>
                      <td className="px-4 py-3">
                        <span
                          className="rounded px-2 py-0.5 text-xs font-medium capitalize"
                          style={{ backgroundColor: `${SEVERITY_COLORS[ioc.severity]}20`, color: SEVERITY_COLORS[ioc.severity] }}
                        >
                          {ioc.severity}
                        </span>
                      </td>
                      <td className="px-4 py-3 text-xs text-zinc-400">{(ioc.confidence * 100).toFixed(0)}%</td>
                      <td className="px-4 py-3 text-xs text-zinc-400">{ioc.source}</td>
                      <td className="px-4 py-3 text-xs text-zinc-400">
                        {ioc.tags?.map(t => (
                          <span key={t} className="mr-1 rounded bg-zinc-800 px-1.5 py-0.5 text-xs text-zinc-400">{t}</span>
                        ))}
                      </td>
                      <td className="whitespace-nowrap px-4 py-3 font-mono text-xs text-zinc-500">
                        {new Date(ioc.last_seen).toLocaleString()}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}

          {matches.length > 0 && (
            <div>
              <h2 className="mb-3 text-lg font-semibold text-zinc-100">Recent Matches</h2>
              <div className="overflow-x-auto rounded-lg border border-zinc-800">
                <table className="w-full text-left text-sm">
                  <thead className="border-b border-zinc-800 bg-zinc-900/60">
                    <tr>
                      <th className="px-4 py-3 font-medium text-zinc-400">Time</th>
                      <th className="px-4 py-3 font-medium text-zinc-400">Match Type</th>
                      <th className="px-4 py-3 font-medium text-zinc-400">Value</th>
                      <th className="px-4 py-3 font-medium text-zinc-400">Entity</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-zinc-800/50">
                    {matches.map(m => (
                      <tr key={m.id} className="transition-colors hover:bg-zinc-800/20">
                        <td className="whitespace-nowrap px-4 py-3 font-mono text-xs text-zinc-500">
                          {new Date(m.matched_at).toLocaleString()}
                        </td>
                        <td className="px-4 py-3 text-xs text-zinc-400">{m.match_type}</td>
                        <td className="px-4 py-3 font-mono text-xs text-zinc-200">{m.match_value}</td>
                        <td className="px-4 py-3 font-mono text-xs text-zinc-400">{m.entity_id?.slice(0, 8) ?? '—'}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>
          )}
        </>
      )}
    </div>
  );
}
