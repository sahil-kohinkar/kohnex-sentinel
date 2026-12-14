'use client';

import { useEffect, useState } from 'react';
import { listEntities } from '@/lib/api';
import type { EntityRecord } from '@/lib/types';
import LoadingSpinner from '@/components/LoadingSpinner';
import ErrorAlert from '@/components/ErrorAlert';
import Link from 'next/link';

export default function EntitiesPage() {
  const [entities, setEntities] = useState<EntityRecord[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');

  useEffect(() => {
    listEntities()
      .then(setEntities)
      .catch((err: Error) => setError(err.message))
      .finally(() => setLoading(false));
  }, []);

  return (
    <div>
      <div className="mb-8">
        <h1 className="text-2xl font-bold text-zinc-100">Entity Browser</h1>
        <p className="mt-1 text-sm text-zinc-500">
          {entities.length} entit{entities.length === 1 ? 'y' : 'ies'} in the system
        </p>
      </div>

      {error && <ErrorAlert message={error} autoHide={8000} />}
      {loading && <LoadingSpinner text="Loading entities..." />}

      {!loading && entities.length > 0 && (
        <div className="overflow-x-auto rounded-lg border border-zinc-800 bg-zinc-900/30">
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b border-zinc-800 text-left text-xs uppercase text-zinc-500">
                <th className="px-4 pb-3 pt-3 font-medium">IP Address</th>
                <th className="px-4 pb-3 pt-3 font-medium">Risk Score</th>
                <th className="px-4 pb-3 pt-3 font-medium">User Agent</th>
                <th className="px-4 pb-3 pt-3 font-medium">Last Seen</th>
                <th className="px-4 pb-3 pt-3 font-medium">Actions</th>
              </tr>
            </thead>
            <tbody>
              {entities.map((e) => (
                <tr key={e.id} className="border-b border-zinc-800/50 text-zinc-300 last:border-0 hover:bg-zinc-800/30">
                  <td className="px-4 py-3 font-mono text-xs text-zinc-400">{e.ip_address}</td>
                  <td className="px-4 py-3">
                    <span className={`font-semibold ${e.risk_score > 0.7 ? 'text-red-400' : e.risk_score > 0.4 ? 'text-yellow-400' : 'text-emerald-400'}`}>
                      {(e.risk_score * 100).toFixed(0)}%
                    </span>
                  </td>
                  <td className="max-w-xs truncate px-4 py-3 text-xs text-zinc-500">{e.user_agent || '—'}</td>
                  <td className="px-4 py-3 text-xs text-zinc-500">{new Date(e.last_seen).toLocaleString()}</td>
                  <td className="px-4 py-3">
                    <Link
                      href={`/entities/${encodeURIComponent(e.id)}`}
                      className="rounded bg-cyan-600/20 px-3 py-1 text-xs font-medium text-cyan-400 transition-colors hover:bg-cyan-600/40"
                    >
                      Analyze
                    </Link>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {!loading && entities.length === 0 && !error && (
        <p className="text-center text-sm text-zinc-600">No entities found. Seed the database first.</p>
      )}
    </div>
  );
}
