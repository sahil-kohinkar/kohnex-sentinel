'use client';

import { useEffect, useState } from 'react';
import { getAuthToken } from '@/lib/api';

const API_BASE = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';

interface Webhook {
  id: string;
  name: string;
  url: string;
  event_type: string;
  secret: string | null;
  enabled: boolean;
  created_at: string;
  updated_at: string;
}

function apiHeaders() {
  const h: Record<string, string> = { 'Content-Type': 'application/json' };
  const token = getAuthToken();
  if (token) h['Authorization'] = `Bearer ${token}`;
  return h;
}

export default function WebhooksPage() {
  const [webhooks, setWebhooks] = useState<Webhook[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [showForm, setShowForm] = useState(false);
  const [form, setForm] = useState({ name: '', url: '', event_type: 'all', secret: '' });

  const fetchWebhooks = async () => {
    setLoading(true);
    try {
      const res = await fetch(`${API_BASE}/webhooks`, { headers: apiHeaders() });
      if (res.ok) setWebhooks(await res.json());
      else setError(`HTTP ${res.status}`);
    } catch { setError('Failed to load webhooks'); }
    finally { setLoading(false); }
  };

  useEffect(() => { fetchWebhooks(); }, []);

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    try {
      const res = await fetch(`${API_BASE}/webhooks`, {
        method: 'POST',
        headers: apiHeaders(),
        body: JSON.stringify({
          name: form.name,
          url: form.url,
          event_type: form.event_type || 'all',
          secret: form.secret || null,
        }),
      });
      if (res.ok) {
        setShowForm(false);
        setForm({ name: '', url: '', event_type: 'all', secret: '' });
        fetchWebhooks();
      } else {
        const d = await res.json();
        setError(d.error || 'Failed to create webhook');
      }
    } catch { setError('Failed to create webhook'); }
  };

  const handleDelete = async (id: string) => {
    try {
      await fetch(`${API_BASE}/webhooks/${id}`, { method: 'DELETE', headers: apiHeaders() });
      fetchWebhooks();
    } catch { setError('Failed to delete webhook'); }
  };

  const handleToggle = async (id: string, enabled: boolean) => {
    try {
      await fetch(`${API_BASE}/webhooks/${id}/toggle`, {
        method: 'PATCH',
        headers: apiHeaders(),
        body: JSON.stringify({ enabled: !enabled }),
      });
      fetchWebhooks();
    } catch { setError('Failed to toggle webhook'); }
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-zinc-100">Webhooks</h1>
          <p className="mt-1 text-sm text-zinc-500">Send alerts on block/escalate decisions</p>
        </div>
        <button
          onClick={() => setShowForm(!showForm)}
          className="rounded-md bg-cyan-600 px-3 py-1.5 text-xs font-medium text-white hover:bg-cyan-500"
        >
          {showForm ? 'Cancel' : '+ Add Webhook'}
        </button>
      </div>

      {error && (
        <div className="rounded-lg border border-red-800 bg-red-950/30 px-4 py-3 text-sm text-red-400">{error}</div>
      )}

      {showForm && (
        <form onSubmit={handleCreate} className="rounded-lg border border-zinc-800 bg-zinc-900/40 p-4">
          <h3 className="mb-3 text-xs font-semibold uppercase tracking-wider text-zinc-500">New Webhook</h3>
          <div className="grid grid-cols-2 gap-4">
            <div>
              <label className="mb-1 block text-xs text-zinc-400">Name</label>
              <input type="text" value={form.name} onChange={e => setForm({ ...form, name: e.target.value })}
                className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-xs text-zinc-200" required />
            </div>
            <div>
              <label className="mb-1 block text-xs text-zinc-400">URL</label>
              <input type="url" value={form.url} onChange={e => setForm({ ...form, url: e.target.value })}
                placeholder="https://hooks.slack.com/..."
                className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-xs text-zinc-200" required />
            </div>
            <div>
              <label className="mb-1 block text-xs text-zinc-400">Event Type</label>
              <select value={form.event_type} onChange={e => setForm({ ...form, event_type: e.target.value })}
                className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-xs text-zinc-200">
                <option value="all">All events</option>
                <option value="decision_generated">Block/Escalate decisions</option>
              </select>
            </div>
            <div>
              <label className="mb-1 block text-xs text-zinc-400">Secret (optional)</label>
              <input type="text" value={form.secret} onChange={e => setForm({ ...form, secret: e.target.value })}
                placeholder="for X-Webhook-Secret header"
                className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-2 text-xs text-zinc-200" />
            </div>
          </div>
          <div className="mt-4 flex justify-end">
            <button type="submit" className="rounded-md bg-cyan-600 px-4 py-2 text-xs font-medium text-white hover:bg-cyan-500">
              Create Webhook
            </button>
          </div>
        </form>
      )}

      {loading ? (
        <div className="flex items-center justify-center py-20">
          <div className="h-6 w-6 animate-spin rounded-full border-2 border-cyan-500 border-t-transparent" />
        </div>
      ) : webhooks.length === 0 ? (
        <div className="rounded-lg border border-dashed border-zinc-700 py-16 text-center">
          <p className="text-sm text-zinc-500">No webhooks configured.</p>
          <p className="mt-1 text-xs text-zinc-600">Add a webhook to receive alerts when decisions block or escalate.</p>
        </div>
      ) : (
        <div className="space-y-3">
          {webhooks.map(wh => (
            <div key={wh.id} className="flex items-center justify-between rounded-lg border border-zinc-800 bg-zinc-900/40 px-4 py-3">
              <div className="flex-1">
                <div className="flex items-center gap-2">
                  <span className={`h-2 w-2 rounded-full ${wh.enabled ? 'bg-emerald-500' : 'bg-zinc-600'}`} />
                  <span className="text-sm font-medium text-zinc-200">{wh.name}</span>
                  <span className="rounded bg-zinc-800 px-1.5 py-0.5 text-xs text-zinc-500">{wh.event_type}</span>
                </div>
                <p className="mt-0.5 font-mono text-xs text-zinc-500">{wh.url}</p>
                {wh.secret && <p className="mt-0.5 text-xs text-zinc-600">Secret configured</p>}
              </div>
              <div className="flex items-center gap-2">
                <button
                  onClick={() => handleToggle(wh.id, wh.enabled)}
                  className={`rounded px-2 py-1 text-xs font-medium ${
                    wh.enabled ? 'bg-zinc-800 text-zinc-400 hover:text-zinc-200' : 'bg-emerald-900/30 text-emerald-400 hover:text-emerald-300'
                  }`}
                >
                  {wh.enabled ? 'Disable' : 'Enable'}
                </button>
                <button
                  onClick={() => handleDelete(wh.id)}
                  className="rounded bg-zinc-800 px-2 py-1 text-xs text-red-400 hover:text-red-300"
                >
                  Delete
                </button>
              </div>
            </div>
          ))}
        </div>
      )}

      <div className="rounded-lg border border-zinc-800 bg-zinc-900/40 p-4">
        <h3 className="mb-2 text-xs font-semibold uppercase tracking-wider text-zinc-500">How It Works</h3>
        <ul className="space-y-1 text-xs text-zinc-400">
          <li>• Webhooks fire automatically on <span className="font-mono text-cyan-400">block</span> or <span className="font-mono text-cyan-400">escalate</span> decisions</li>
          <li>• Payload includes: event, timestamp, entity_id, decision, confidence, reasoning, risk_scores</li>
          <li>• Compatible with Slack, Discord, PagerDuty, and custom endpoints</li>
          <li>• Timeout: 10 seconds. Failed deliveries are logged (no retry).</li>
        </ul>
      </div>
    </div>
  );
}
