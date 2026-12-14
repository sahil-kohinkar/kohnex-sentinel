'use client';

import { useSearchParams } from 'next/navigation';
import { useEffect, useState } from 'react';
import Link from 'next/link';
import { globalSearch } from '@/lib/api';
import type { SearchResults } from '@/lib/types';

export default function SearchPage() {
  const searchParams = useSearchParams();
  const q = searchParams.get('q') || '';
  const [data, setData] = useState<SearchResults | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (!q) return;
    setLoading(true);
    globalSearch(q, 20, 0)
      .then(setData)
      .catch(() => setData(null))
      .finally(() => setLoading(false));
  }, [q]);

  const total = data
    ? data.entities.length + data.iocs.length + data.campaigns.length
    : 0;

  return (
    <div>
      <h1 className="mb-6 text-2xl font-bold text-zinc-100">
        Search{ q ? `: "${q}"` : '' }
      </h1>

      {loading && (
        <div className="flex items-center gap-2 text-zinc-400">
          <div className="h-4 w-4 animate-spin rounded-full border-2 border-cyan-500 border-t-transparent" />
          Searching...
        </div>
      )}

      {!loading && data && total === 0 && (
        <p className="text-zinc-500">No results found for &quot;{q}&quot;.</p>
      )}

      {!loading && data && total > 0 && (
        <p className="mb-4 text-sm text-zinc-500">{total} result(s) found.</p>
      )}

      {!loading && data && data.entities.length > 0 && (
        <section className="mb-8">
          <h2 className="mb-3 text-lg font-semibold text-cyan-400">
            Entities ({data.entities.length})
          </h2>
          <div className="space-y-2">
            {data.entities.map((e) => (
              <Link
                key={e.id}
                href={`/entities?id=${e.id}`}
                className="block rounded-lg border border-zinc-800 bg-zinc-900 p-3 transition hover:border-zinc-700"
              >
                <div className="flex items-center justify-between">
                  <span className="font-mono text-sm text-zinc-200">{e.ip_address}</span>
                  <span className={`rounded px-2 py-0.5 text-xs font-medium ${
                    e.risk_score > 0.7 ? 'bg-red-900/50 text-red-400' :
                    e.risk_score > 0.4 ? 'bg-yellow-900/50 text-yellow-400' :
                    'bg-green-900/50 text-green-400'
                  }`}>
                    {(e.risk_score * 100).toFixed(0)}
                  </span>
                </div>
                {e.user_agent && (
                  <p className="mt-1 truncate text-xs text-zinc-500">{e.user_agent}</p>
                )}
              </Link>
            ))}
          </div>
        </section>
      )}

      {!loading && data && data.iocs.length > 0 && (
        <section className="mb-8">
          <h2 className="mb-3 text-lg font-semibold text-purple-400">
            IOCs ({data.iocs.length})
          </h2>
          <div className="space-y-2">
            {data.iocs.map((ioc) => (
              <div
                key={ioc.id}
                className="rounded-lg border border-zinc-800 bg-zinc-900 p-3"
              >
                <div className="flex items-center gap-3">
                  <span className="rounded bg-zinc-800 px-2 py-0.5 text-xs font-mono text-zinc-400">
                    {ioc.indicator_type}
                  </span>
                  <span className="font-mono text-sm text-zinc-200">{ioc.indicator_value}</span>
                  <span className="ml-auto text-xs text-zinc-500">{ioc.source}</span>
                </div>
              </div>
            ))}
          </div>
        </section>
      )}

      {!loading && data && data.campaigns.length > 0 && (
        <section className="mb-8">
          <h2 className="mb-3 text-lg font-semibold text-orange-400">
            Campaigns ({data.campaigns.length})
          </h2>
          <div className="space-y-2">
            {data.campaigns.map((c) => (
              <div
                key={c.id}
                className="rounded-lg border border-zinc-800 bg-zinc-900 p-3"
              >
                <div className="flex items-center justify-between">
                  <span className="text-sm text-zinc-200">{c.name || c.campaign_type || 'Unnamed'}</span>
                  <span className="text-xs text-zinc-500">{c.campaign_type}</span>
                </div>
              </div>
            ))}
          </div>
        </section>
      )}

      {!q && (
        <p className="text-zinc-500">Type a search query in the sidebar to find entities, IOCs, or campaigns.</p>
      )}
    </div>
  );
}
