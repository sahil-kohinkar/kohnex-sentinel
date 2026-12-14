'use client';

import { useEffect, useState } from 'react';
import { getAuthToken } from '@/lib/api';

const API_BASE = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';

interface MitreTtp {
  id: string;
  tactic: string;
  technique_name: string;
  technique_id: string;
  description: string;
  url: string | null;
}

interface MitreMapping {
  id: string;
  mitre_id: string;
  entity_id: string | null;
  campaign_id: string | null;
  confidence: number;
  source: string;
  tactic: string;
  technique_name: string;
  technique_id: string;
}

const TACTICS_ORDER = [
  'Reconnaissance', 'Resource Development', 'Initial Access', 'Execution',
  'Persistence', 'Privilege Escalation', 'Defense Evasion', 'Credential Access',
  'Discovery', 'Lateral Movement', 'Collection', 'Command and Control',
  'Exfiltration', 'Impact',
];

const TACTIC_COLORS: Record<string, string> = {
  Reconnaissance: '#6366f1',
  'Resource Development': '#8b5cf6',
  'Initial Access': '#ef4444',
  Execution: '#f97316',
  Persistence: '#eab308',
  'Privilege Escalation': '#f97316',
  'Defense Evasion': '#06b6d4',
  'Credential Access': '#ec4899',
  Discovery: '#22c55e',
  'Lateral Movement': '#14b8a6',
  Collection: '#06b6d4',
  'Command and Control': '#ef4444',
  Exfiltration: '#8b5cf6',
  Impact: '#dc2626',
};

function apiHeaders() {
  const h: Record<string, string> = { 'Content-Type': 'application/json' };
  const token = getAuthToken();
  if (token) h['Authorization'] = `Bearer ${token}`;
  return h;
}

export default function MitrePage() {
  const [ttps, setTtps] = useState<MitreTtp[]>([]);
  const [mappings, setMappings] = useState<MitreMapping[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [selectedTtp, setSelectedTtp] = useState<MitreTtp | null>(null);
  const [mapEntityId, setMapEntityId] = useState('');
  const [mapConfidence, setMapConfidence] = useState('0.5');

  const fetchData = async () => {
    setLoading(true);
    try {
      const [tRes, mRes] = await Promise.all([
        fetch(`${API_BASE}/mitre/ttps`, { headers: apiHeaders() }),
        fetch(`${API_BASE}/mitre/mappings`, { headers: apiHeaders() }),
      ]);
      if (tRes.ok) setTtps(await tRes.json());
      if (mRes.ok) setMappings(await mRes.json());
    } catch { setError('Failed to load MITRE data'); }
    finally { setLoading(false); }
  };

  useEffect(() => { fetchData(); }, []);

  const handleMap = async (mitreId: string) => {
    if (!mapEntityId) return;
    try {
      const res = await fetch(`${API_BASE}/mitre/map`, {
        method: 'POST',
        headers: apiHeaders(),
        body: JSON.stringify({
          mitre_id: mitreId,
          entity_id: mapEntityId,
          confidence: parseFloat(mapConfidence),
          source: 'dashboard',
        }),
      });
      if (res.ok) {
        setSelectedTtp(null);
        setMapEntityId('');
        fetchData();
      } else {
        const d = await res.json();
        setError(d.error || 'Map failed');
      }
    } catch { setError('Map failed'); }
  };

  const handleUnmap = async (mappingId: string) => {
    try {
      await fetch(`${API_BASE}/mitre/mappings/${mappingId}`, {
        method: 'DELETE',
        headers: apiHeaders(),
      });
      fetchData();
    } catch { setError('Unmap failed'); }
  };

  const mappedByTtp = (ttpId: string) => mappings.filter(m => m.mitre_id === ttpId);

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-zinc-100">MITRE ATT&CK Matrix</h1>
        <p className="mt-1 text-sm text-zinc-500">Map entities and campaigns to adversary techniques</p>
      </div>

      {error && (
        <div className="rounded-lg border border-red-800 bg-red-950/30 px-4 py-3 text-sm text-red-400">{error}</div>
      )}

      {loading ? (
        <div className="flex items-center justify-center py-20">
          <div className="h-6 w-6 animate-spin rounded-full border-2 border-cyan-500 border-t-transparent" />
        </div>
      ) : (
        <div className="overflow-x-auto">
          <div className="flex gap-1 min-w-max">
            {TACTICS_ORDER.map(tactic => {
              const tacticsTtps = ttps.filter(t => t.tactic === tactic);
              return (
                <div key={tactic} className="w-40 flex-shrink-0">
                  <div
                    className="mb-1 rounded px-2 py-1.5 text-center text-xs font-bold text-white"
                    style={{ backgroundColor: TACTIC_COLORS[tactic] || '#52525b' }}
                  >
                    {tactic}
                  </div>
                  <div className="space-y-1">
                    {tacticsTtps.map(ttp => {
                      const ms = mappedByTtp(ttp.id);
                      const maxConf = ms.length > 0 ? Math.max(...ms.map(m => m.confidence)) : 0;
                      return (
                        <div key={ttp.id}>
                          <button
                            onClick={() => setSelectedTtp(selectedTtp?.id === ttp.id ? null : ttp)}
                            className="w-full rounded border border-zinc-700 bg-zinc-900/60 px-2 py-1.5 text-left transition-colors hover:bg-zinc-800"
                          >
                            <div className="flex items-center justify-between gap-1">
                              <span className="truncate text-xs text-zinc-300">{ttp.technique_name}</span>
                              <span className="shrink-0 font-mono text-[10px] text-zinc-500">{ttp.technique_id}</span>
                            </div>
                            {ms.length > 0 && (
                              <div className="mt-1">
                                <div className="h-1 w-full rounded-full bg-zinc-800">
                                  <div
                                    className="h-1 rounded-full"
                                    style={{ width: `${maxConf * 100}%`, backgroundColor: maxConf > 0.7 ? '#ef4444' : maxConf > 0.4 ? '#f59e0b' : '#22c55e' }}
                                  />
                                </div>
                                <p className="mt-0.5 text-[10px] text-zinc-500">{ms.length} mapped</p>
                              </div>
                            )}
                          </button>
                          {selectedTtp?.id === ttp.id && (
                            <div className="mt-1 rounded border border-zinc-700 bg-zinc-950 p-2">
                              <p className="mb-1 text-[10px] text-zinc-400">{ttp.description}</p>
                              <div className="mb-2 space-y-1">
                                {ms.map(m => (
                                  <div key={m.id} className="flex items-center justify-between text-[10px]">
                                    <span className="text-zinc-500">
                                      entity: {m.entity_id?.slice(0, 8) || 'campaign'}&nbsp;
                                      conf: {(m.confidence * 100).toFixed(0)}%
                                    </span>
                                    <button
                                      onClick={() => handleUnmap(m.id)}
                                      className="text-red-500 hover:text-red-400"
                                    >
                                      x
                                    </button>
                                  </div>
                                ))}
                              </div>
                              <div className="flex gap-1">
                                <input
                                  type="text"
                                  value={mapEntityId}
                                  onChange={e => setMapEntityId(e.target.value)}
                                  placeholder="entity_id"
                                  className="min-w-0 flex-1 rounded border border-zinc-700 bg-zinc-900 px-1.5 py-1 text-[10px] text-zinc-200"
                                />
                                <input
                                  type="number"
                                  min="0"
                                  max="1"
                                  step="0.05"
                                  value={mapConfidence}
                                  onChange={e => setMapConfidence(e.target.value)}
                                  className="w-14 rounded border border-zinc-700 bg-zinc-900 px-1 py-1 text-[10px] text-zinc-200"
                                />
                                <button
                                  onClick={() => handleMap(ttp.id)}
                                  className="rounded bg-cyan-600 px-2 py-1 text-[10px] text-white hover:bg-cyan-500"
                                >
                                  Map
                                </button>
                              </div>
                            </div>
                          )}
                        </div>
                      );
                    })}
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      )}

      <div className="rounded-lg border border-zinc-800 bg-zinc-900/40 p-4">
        <h3 className="mb-2 text-xs font-semibold uppercase tracking-wider text-zinc-500">Legend</h3>
        <div className="flex flex-wrap gap-4 text-xs text-zinc-400">
          <div className="flex items-center gap-2">
            <span className="h-2 w-2 rounded-full bg-red-500" />
            <span>&gt;70% confidence (high)</span>
          </div>
          <div className="flex items-center gap-2">
            <span className="h-2 w-2 rounded-full bg-amber-500" />
            <span>40–70% confidence (medium)</span>
          </div>
          <div className="flex items-center gap-2">
            <span className="h-2 w-2 rounded-full bg-emerald-500" />
            <span>&lt;40% confidence (low)</span>
          </div>
          <div className="flex items-center gap-2">
            <span className="rounded bg-zinc-800 px-1.5 py-0.5 text-[10px] text-zinc-500">T1190</span>
            <span>Click to map entities</span>
          </div>
        </div>
      </div>
    </div>
  );
}
