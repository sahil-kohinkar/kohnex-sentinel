'use client';

import { useEffect, useState, useCallback } from 'react';
import Link from 'next/link';
import { listAuditLogs, countAuditLogs } from '@/lib/api';
import type { AuditLogRow } from '@/lib/types';

const API_BASE = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';
const API_KEY = process.env.NEXT_PUBLIC_API_KEY;

const ACTION_COLORS: Record<string, string> = {
  POST: '#22c55e',
  GET: '#06b6d4',
  PUT: '#f59e0b',
  PATCH: '#8b5cf6',
  DELETE: '#ef4444',
};

function actionColor(action: string): string {
  const method = action.split(' ')[0];
  return ACTION_COLORS[method] ?? '#71717a';
}

export default function AuditPage() {
  const [logs, setLogs] = useState<AuditLogRow[]>([]);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [page, setPage] = useState(0);
  const [actionFilter, setActionFilter] = useState('');
  const [entitySearch, setEntitySearch] = useState('');
  const [actionSearch, setActionSearch] = useState('');
  const pageSize = 50;

  const fetchLogs = useCallback(async () => {
    setLoading(true);
    setError('');
    try {
      const action = actionSearch || undefined;
      const [data, totalCount] = await Promise.all([
        listAuditLogs(pageSize, page * pageSize, action),
        countAuditLogs(action),
      ]);
      setLogs(data);
      setTotal(totalCount);
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : 'Failed to load audit logs');
    } finally {
      setLoading(false);
    }
  }, [page, actionSearch]);

  useEffect(() => { fetchLogs(); }, [fetchLogs]);

  const totalPages = Math.ceil(total / pageSize);

  const exportCsv = async () => {
    const headers: Record<string, string> = {};
    if (API_KEY) headers['X-API-Key'] = API_KEY;
    const res = await fetch(`${API_BASE}/export/audit-logs`, { headers });
    const blob = await res.blob();
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `audit-logs-${new Date().toISOString().split('T')[0]}.csv`;
    a.click();
    URL.revokeObjectURL(url);
  };

  const filteredByEntity = entitySearch
    ? logs.filter(l => l.entity_id?.toLowerCase().includes(entitySearch.toLowerCase()))
    : logs;

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between flex-wrap gap-4">
        <div>
          <h1 className="text-2xl font-bold text-zinc-100">Audit Log</h1>
          <p className="mt-1 text-sm text-zinc-500">Full historical record of all API actions</p>
        </div>
        <div className="flex items-center gap-3">
          <span className="text-xs text-zinc-500">{total} total entries</span>
          <button
            onClick={exportCsv}
            className="rounded-md bg-zinc-800 px-3 py-1.5 text-xs font-medium text-zinc-300 hover:bg-zinc-700 transition-colors"
          >
            Export CSV
          </button>
        </div>
      </div>

      {error && (
        <div className="rounded-lg border border-red-800 bg-red-950/30 px-4 py-3 text-sm text-red-400">
          {error}
        </div>
      )}

      <div className="flex flex-wrap gap-3">
        <input
          type="text"
          value={actionSearch}
          onChange={(e) => { setActionSearch(e.target.value); setPage(0); }}
          placeholder="Filter by action..."
          className="rounded-md border border-zinc-700 bg-zinc-800 px-3 py-1.5 text-sm text-zinc-200 placeholder-zinc-500 focus:border-cyan-600 focus:outline-none w-48"
        />
        <input
          type="text"
          value={entitySearch}
          onChange={(e) => setEntitySearch(e.target.value)}
          placeholder="Filter by entity ID..."
          className="rounded-md border border-zinc-700 bg-zinc-800 px-3 py-1.5 text-sm text-zinc-200 placeholder-zinc-500 focus:border-cyan-600 focus:outline-none w-60"
        />
      </div>

      {loading ? (
        <div className="flex items-center justify-center py-20">
          <div className="h-6 w-6 animate-spin rounded-full border-2 border-cyan-500 border-t-transparent" />
          <span className="ml-3 text-sm text-zinc-500">Loading audit logs...</span>
        </div>
      ) : filteredByEntity.length === 0 ? (
        <div className="flex items-center justify-center py-20">
          <p className="text-sm text-zinc-600">No audit logs found</p>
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
                <th className="px-4 py-3 font-medium text-zinc-400">IP</th>
                <th className="px-4 py-3 font-medium text-zinc-400">Actor</th>
                <th className="px-4 py-3 font-medium text-zinc-400">Details</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-zinc-800/50">
              {filteredByEntity.map((log) => (
                <tr key={log.id} className="transition-colors hover:bg-zinc-800/20">
                  <td className="whitespace-nowrap px-4 py-3 font-mono text-xs text-zinc-500">
                    {new Date(log.created_at).toLocaleString()}
                  </td>
                  <td className="px-4 py-3">
                    <span
                      className="rounded px-2 py-0.5 text-xs font-medium"
                      style={{
                        backgroundColor: `${actionColor(log.action)}20`,
                        color: actionColor(log.action),
                      }}
                    >
                      {log.action.length > 40 ? log.action.slice(0, 40) + '…' : log.action}
                    </span>
                  </td>
                  <td className="px-4 py-3 font-mono text-xs text-zinc-400">
                    {log.resource}
                  </td>
                  <td className="px-4 py-3 font-mono text-xs">
                    {log.entity_id ? (
                      <Link
                        href={`/entities/${log.entity_id}`}
                        className="text-cyan-500 hover:text-cyan-400 underline underline-offset-2"
                      >
                        {log.entity_id.slice(0, 8)}…
                      </Link>
                    ) : (
                      <span className="text-zinc-600">—</span>
                    )}
                  </td>
                  <td className="px-4 py-3 font-mono text-xs text-zinc-500">
                    {log.ip_address ?? '—'}
                  </td>
                  <td className="px-4 py-3 text-xs text-zinc-400">
                    {log.actor_type}:{log.actor_id?.slice(0, 8) ?? '—'}
                  </td>
                  <td className="max-w-xs truncate px-4 py-3 text-xs text-zinc-500">
                    {log.details ? JSON.stringify(log.details).slice(0, 100) : '—'}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      <div className="flex items-center justify-between">
        <button
          onClick={() => setPage(p => Math.max(0, p - 1))}
          disabled={page === 0}
          className="rounded-md bg-zinc-800 px-3 py-1.5 text-xs font-medium text-zinc-300 hover:bg-zinc-700 transition-colors disabled:opacity-40 disabled:cursor-not-allowed"
        >
          ← Previous
        </button>
        <span className="text-xs text-zinc-500">
          Page {page + 1} of {Math.max(1, totalPages)} ({filteredByEntity.length} shown)
        </span>
        <button
          onClick={() => setPage(p => Math.min(totalPages - 1, p + 1))}
          disabled={page >= totalPages - 1}
          className="rounded-md bg-zinc-800 px-3 py-1.5 text-xs font-medium text-zinc-300 hover:bg-zinc-700 transition-colors disabled:opacity-40 disabled:cursor-not-allowed"
        >
          Next →
        </button>
      </div>
    </div>
  );
}
