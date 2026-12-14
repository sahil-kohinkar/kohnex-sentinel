'use client';

import { useEffect, useState } from 'react';
import { healthCheck } from '@/lib/api';
import type { HealthResponse } from '@/lib/types';
import LoadingSpinner from '@/components/LoadingSpinner';
import ErrorAlert from '@/components/ErrorAlert';
import ResultCard from '@/components/ResultCard';
import Link from 'next/link';

const quickLinks = [
  { href: '/identity', label: 'Identity Analysis', desc: 'Analyze IP addresses and user agents' },
  { href: '/graph', label: 'Graph Analysis', desc: 'Entity relationship graph exploration' },
  { href: '/temporal', label: 'Temporal Analysis', desc: 'Time-series threat forecasting' },
  { href: '/probability', label: 'Risk Assessment', desc: 'Probability and risk scoring' },
  { href: '/oracle', label: 'Decision Engine', desc: 'AI-powered threat decisions' },
  { href: '/entities', label: 'Entity Browser', desc: 'Browse and search entities' },
];

export default function DashboardPage() {
  const [health, setHealth] = useState<HealthResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');

  useEffect(() => {
    healthCheck()
      .then(setHealth)
      .catch((e) => setError(e.message))
      .finally(() => setLoading(false));
  }, []);

  return (
    <div>
      <div className="mb-8">
        <h1 className="text-2xl font-bold text-zinc-100">Dashboard</h1>
        <p className="mt-1 text-sm text-zinc-500">Kohnex Sentinel VX — Cybersecurity Intelligence Platform</p>
      </div>

      {error && <ErrorAlert message={error} />}

      <div className="mb-8">
        <ResultCard title="API Health">
          {loading ? (
            <LoadingSpinner text="Checking API..." />
          ) : health ? (
            <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
              <div className="rounded-md bg-zinc-900/50 p-3">
                <p className="text-xs text-zinc-500">Status</p>
                <p className="mt-1 text-lg font-semibold text-emerald-400">{health.status}</p>
              </div>
              <div className="rounded-md bg-zinc-900/50 p-3">
                <p className="text-xs text-zinc-500">Version</p>
                <p className="mt-1 text-lg font-semibold text-zinc-100">{health.version}</p>
              </div>
              <div className="rounded-md bg-zinc-900/50 p-3">
                <p className="text-xs text-zinc-500">Uptime</p>
                <p className="mt-1 text-lg font-semibold text-zinc-100">{health.uptime}s</p>
              </div>
            </div>
          ) : (
            <p className="text-sm text-zinc-500">API unreachable</p>
          )}
        </ResultCard>
      </div>

      <div>
        <h2 className="mb-4 text-lg font-semibold text-zinc-200">Quick Actions</h2>
        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
          {quickLinks.map((link) => (
            <Link key={link.href} href={link.href}>
              <div className="cursor-pointer rounded-lg border border-zinc-800 bg-zinc-900/30 p-4 transition-colors hover:border-cyan-700 hover:bg-zinc-900/60">
                <h3 className="text-sm font-semibold text-cyan-400">{link.label}</h3>
                <p className="mt-1 text-xs text-zinc-500">{link.desc}</p>
              </div>
            </Link>
          ))}
        </div>
      </div>
    </div>
  );
}
