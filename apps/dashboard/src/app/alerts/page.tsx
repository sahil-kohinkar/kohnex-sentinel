'use client';

import { useEffect, useState, useRef, useCallback } from 'react';
import { BarChart, Bar, XAxis, YAxis, Tooltip, ResponsiveContainer } from 'recharts';

const API_BASE = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';
const API_KEY = process.env.NEXT_PUBLIC_API_KEY;

interface Alert {
  id: string;
  entity_id: string | null;
  action: string;
  resource: string;
  details: Record<string, unknown> | null;
  ip_address: string | null;
  user_agent: string | null;
  actor_type: string;
  actor_id: string | null;
  created_at: string;
}

const ACTION_COLORS: Record<string, string> = {
  'nats.decision': '#06b6d4',
  'nats.threat': '#ef4444',
  'nats.risk': '#f59e0b',
  'nats.campaign': '#8b5cf6',
  'nats.identity': '#22c55e',
  'nats.evidence': '#ec4899',
};

const actionLabel = (a: string) => a.replace('nats.', '').replace('.', ' ');

export default function AlertsPage() {
  const [alerts, setAlerts] = useState<Alert[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [filter, setFilter] = useState<string>('all');
  const [connected, setConnected] = useState(false);
  const esRef = useRef<EventSource | null>(null);

  const fetchAlerts = useCallback(async () => {
    try {
      const url = `${API_BASE}/alerts/recent`;
      const res = await fetch(url, {
        headers: { ...(API_KEY ? { 'X-API-Key': API_KEY } : {}) },
      });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const data = await res.json();
      setAlerts(data);
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : 'Failed to load alerts');
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    fetchAlerts();

    const qp = API_KEY ? `?api_key=${encodeURIComponent(API_KEY)}` : '';
    const es = new EventSource(`${API_BASE}/events${qp}`);
    esRef.current = es;
    es.onopen = () => setConnected(true);
    es.onerror = () => setConnected(false);

    es.addEventListener('nats', (e: MessageEvent) => {
      try {
        const parsed = JSON.parse(e.data);
        const subject = parsed.subject as string;
        const data = parsed.data as Record<string, unknown> | null;
        if (!subject || !data) return;

        const newAlert: Alert = {
          id: crypto.randomUUID(),
          entity_id: (data.entity_id as string) ?? null,
          action: `nats.${subject.split('.').pop() ?? subject}`,
          resource: subject,
          details: data,
          ip_address: (data.ip_address as string) ?? null,
          user_agent: null,
          actor_type: 'nats',
          actor_id: subject.split('.')[0] ?? null,
          created_at: (parsed.timestamp as string) ?? new Date().toISOString(),
        };
        setAlerts(prev => [newAlert, ...prev].slice(0, 500));
      } catch { /* ignore */ }
    });

    return () => { es.close(); };
  }, [fetchAlerts]);

  const filtered = filter === 'all' ? alerts : alerts.filter(a => a.action === filter);
  const actionCounts = alerts.reduce<Record<string, number>>((acc, a) => {
    acc[a.action] = (acc[a.action] || 0) + 1;
    return acc;
  }, {});

  const chartData = Object.entries(actionCounts)
    .map(([name, count]) => ({ name: actionLabel(name), count }))
    .sort((a, b) => b.count - a.count);

  const uniqueActions = [...new Set(alerts.map(a => a.action))];

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-zinc-100">Alerts</h1>
          <p className="mt-1 text-sm text-zinc-500">Security event log & real-time feed</p>
        </div>
        <div className="flex items-center gap-3">
          <span className={`h-2 w-2 rounded-full ${connected ? 'bg-emerald-400' : 'bg-red-400'}`} />
          <span className="text-xs text-zinc-500">{connected ? 'Live' : 'Disconnected'}</span>
          <span className="text-xs text-zinc-600">{alerts.length} alerts</span>
        </div>
      </div>

      {error && (
        <div className="rounded-lg border border-red-800 bg-red-950/30 px-4 py-3 text-sm text-red-400">
          {error}
        </div>
      )}

      {chartData.length > 0 && (
        <div className="rounded-lg border border-zinc-800 bg-zinc-900/40 p-4">
          <h3 className="mb-3 text-xs font-semibold uppercase tracking-wider text-zinc-500">Alert Distribution</h3>
          <div className="h-40">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={chartData}>
                <XAxis dataKey="name" tick={{ fontSize: 10, fill: '#71717a' }} />
                <YAxis tick={{ fontSize: 10, fill: '#71717a' }} />
                <Tooltip contentStyle={{ background: '#18181b', border: '1px solid #27272a', fontSize: 12 }} />
                <Bar dataKey="count" radius={[4, 4, 0, 0]}>
                  {chartData.map((entry) => (
                    <rect key={entry.name} fill={ACTION_COLORS[entry.name] ?? '#06b6d4'} />
                  ))}
                </Bar>
              </BarChart>
            </ResponsiveContainer>
          </div>
        </div>
      )}

      <div className="flex flex-wrap gap-2">
        <button
          onClick={() => setFilter('all')}
          className={`rounded-md px-3 py-1.5 text-xs font-medium transition-colors ${
            filter === 'all' ? 'bg-cyan-600/20 text-cyan-400' : 'bg-zinc-800 text-zinc-400 hover:text-zinc-200'
          }`}
        >
          All
        </button>
        {uniqueActions.map(action => (
          <button
            key={action}
            onClick={() => setFilter(action)}
            className={`rounded-md px-3 py-1.5 text-xs font-medium transition-colors ${
              filter === action ? 'bg-cyan-600/20 text-cyan-400' : 'bg-zinc-800 text-zinc-400 hover:text-zinc-200'
            }`}
          >
            {actionLabel(action)}
          </button>
        ))}
      </div>

      {loading ? (
        <div className="flex items-center justify-center py-20">
          <div className="h-6 w-6 animate-spin rounded-full border-2 border-cyan-500 border-t-transparent" />
          <span className="ml-3 text-sm text-zinc-500">Loading alerts...</span>
        </div>
      ) : filtered.length === 0 ? (
        <div className="flex items-center justify-center py-20">
          <p className="text-sm text-zinc-600">No alerts found</p>
        </div>
      ) : (
        <div className="overflow-x-auto rounded-lg border border-zinc-800">
          <table className="w-full text-left text-sm">
            <thead className="border-b border-zinc-800 bg-zinc-900/60">
              <tr>
                <th className="px-4 py-3 font-medium text-zinc-400">Time</th>
                <th className="px-4 py-3 font-medium text-zinc-400">Action</th>
                <th className="px-4 py-3 font-medium text-zinc-400">Resource</th>
                <th className="px-4 py-3 font-medium text-zinc-400">Entity</th>
                <th className="px-4 py-3 font-medium text-zinc-400">Details</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-zinc-800/50">
              {filtered.map((alert) => (
                <tr key={alert.id} className="transition-colors hover:bg-zinc-800/20">
                  <td className="whitespace-nowrap px-4 py-3 font-mono text-xs text-zinc-500">
                    {new Date(alert.created_at).toLocaleString()}
                  </td>
                  <td className="px-4 py-3">
                    <span
                      className="rounded px-2 py-0.5 text-xs font-medium"
                      style={{
                        backgroundColor: `${ACTION_COLORS[alert.action] ?? '#06b6d4'}20`,
                        color: ACTION_COLORS[alert.action] ?? '#06b6d4',
                      }}
                    >
                      {actionLabel(alert.action)}
                    </span>
                  </td>
                  <td className="px-4 py-3 font-mono text-xs text-zinc-400">
                    {alert.resource}
                  </td>
                  <td className="px-4 py-3 font-mono text-xs text-zinc-400">
                    {alert.entity_id?.slice(0, 8) ?? '—'}
                  </td>
                  <td className="max-w-xs truncate px-4 py-3 text-xs text-zinc-500">
                    {alert.details ? JSON.stringify(alert.details).slice(0, 120) : '—'}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
