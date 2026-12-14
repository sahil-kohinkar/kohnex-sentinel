'use client';

import { useEffect, useState } from 'react';
import { getAuthToken } from '@/lib/api';

const API_BASE = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';

interface RetentionConfig {
  retain_audit_days: number;
  retain_risk_days: number;
  retain_ioc_days: number;
}

function apiHeaders() {
  const h: Record<string, string> = { 'Content-Type': 'application/json' };
  const token = getAuthToken();
  if (token) h['Authorization'] = `Bearer ${token}`;
  return h;
}

export default function DataRetentionPage() {
  const [config, setConfig] = useState<RetentionConfig | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');

  useEffect(() => {
    const fetchConfig = async () => {
      setLoading(true);
      try {
        const res = await fetch(`${API_BASE}/settings/retention`, { headers: apiHeaders() });
        if (res.ok) setConfig(await res.json());
        else setError(`HTTP ${res.status}`);
      } catch { setError('Failed to load retention settings'); }
      finally { setLoading(false); }
    };
    fetchConfig();
  }, []);

  const items = config
    ? [
        { label: 'Audit Log Retention', value: config.retain_audit_days, desc: 'How long audit logs are preserved before automatic cleanup.' },
        { label: 'Risk Score Retention', value: config.retain_risk_days, desc: 'How long historical risk scores are retained for analysis.' },
        { label: 'IOC Retention', value: config.retain_ioc_days, desc: 'How long indicators of compromise are stored before purging.' },
      ]
    : [];

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-zinc-100">Data Retention</h1>
        <p className="mt-1 text-sm text-zinc-500">Configure how long platform data is retained before automatic cleanup</p>
      </div>

      {error && (
        <div className="rounded-lg border border-red-800 bg-red-950/30 px-4 py-3 text-sm text-red-400">{error}</div>
      )}

      {loading ? (
        <div className="flex items-center justify-center py-20">
          <div className="h-6 w-6 animate-spin rounded-full border-2 border-cyan-500 border-t-transparent" />
        </div>
      ) : config ? (
        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
          {items.map((item) => (
            <div key={item.label} className="rounded-lg border border-zinc-800 bg-zinc-900/40 p-5">
              <p className="text-xs font-semibold uppercase tracking-wider text-zinc-500">{item.label}</p>
              <p className="mt-3 text-3xl font-bold text-cyan-400">{item.value}<span className="ml-1 text-sm font-normal text-zinc-500">days</span></p>
              <p className="mt-3 text-xs leading-relaxed text-zinc-500">{item.desc}</p>
            </div>
          ))}
        </div>
      ) : null}
    </div>
  );
}
