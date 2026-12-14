'use client';

import { useEffect, useRef, useState } from 'react';
import {
  LineChart, Line, BarChart, Bar, PieChart, Pie, Cell,
  XAxis, YAxis, Tooltip, ResponsiveContainer, AreaChart, Area,
} from 'recharts';

const API_BASE = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';
const API_KEY = process.env.NEXT_PUBLIC_API_KEY;

interface SseEvent {
  subject: string;
  data: Record<string, unknown> | null;
  raw: string;
  timestamp: string;
}

const COLORS = ['#06b6d4', '#f59e0b', '#ef4444', '#22c55e', '#8b5cf6', '#ec4899'];

export default function LiveDashboard() {
  const [events, setEvents] = useState<SseEvent[]>([]);
  const [connected, setConnected] = useState(false);
  const [rateData, setRateData] = useState<{ time: string; count: number }[]>([]);
  const [subjectCounts, setSubjectCounts] = useState<Record<string, number>>({});
  const feedRef = useRef<HTMLDivElement>(null);
  const rateBuckets = useRef<Record<string, number>>({});

  useEffect(() => {
    const qp = API_KEY ? `?api_key=${encodeURIComponent(API_KEY)}` : '';
    const url = `${API_BASE}/events${qp}`;
    const es = new EventSource(url);

    es.onopen = () => setConnected(true);
    es.onerror = () => setConnected(false);

    es.addEventListener('nats', (e: MessageEvent) => {
      try {
        const parsed: SseEvent = JSON.parse(e.data);
        setEvents(prev => [parsed, ...prev].slice(0, 200));

        const sec = new Date().toISOString().slice(0, 17) + '0s';
        rateBuckets.current[sec] = (rateBuckets.current[sec] || 0) + 1;

        setSubjectCounts(prev => ({
          ...prev,
          [parsed.subject]: (prev[parsed.subject] || 0) + 1,
        }));
      } catch { /* ignore malformed */ }
    });

    const rateInterval = setInterval(() => {
      const now = new Date().toISOString().slice(0, 17) + '0s';
      const buckets = rateBuckets.current;
      const points = Object.entries(buckets)
        .sort(([a], [b]) => a.localeCompare(b))
        .slice(-30)
        .map(([time, count]) => ({ time: time.slice(11, 19), count }));
      setRateData(points);
    }, 2000);

    return () => {
      es.close();
      clearInterval(rateInterval);
    };
  }, []);

  useEffect(() => {
    if (feedRef.current) {
      feedRef.current.scrollTop = 0;
    }
  }, [events]);

  const pieData = Object.entries(subjectCounts)
    .sort(([, a], [, b]) => b - a)
    .slice(0, 8)
    .map(([name, value]) => ({ name, value }));

  const latestDecision = events.find(e => e.subject === 'decision.generated')?.data;
  const latestThreat = events.find(e => e.subject === 'threat.created')?.data;

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-zinc-100">Live Dashboard</h1>
          <p className="mt-1 text-sm text-zinc-500">Real-time event stream</p>
        </div>
        <div className="flex items-center gap-2">
          <span className={`h-2 w-2 rounded-full ${connected ? 'bg-emerald-400' : 'bg-red-400'}`} />
          <span className="text-xs text-zinc-500">{connected ? 'Connected' : 'Disconnected'}</span>
          <span className="ml-4 text-xs text-zinc-600">{events.length} events</span>
        </div>
      </div>

      <div className="grid grid-cols-1 gap-6 lg:grid-cols-3">
        <div className="rounded-lg border border-zinc-800 bg-zinc-900/40 p-4">
          <h3 className="mb-2 text-xs font-semibold uppercase tracking-wider text-zinc-500">Event Rate</h3>
          <div className="h-32">
            <ResponsiveContainer width="100%" height="100%">
              <AreaChart data={rateData}>
                <defs>
                  <linearGradient id="rateGrad" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0%" stopColor="#06b6d4" stopOpacity={0.3} />
                    <stop offset="100%" stopColor="#06b6d4" stopOpacity={0} />
                  </linearGradient>
                </defs>
                <XAxis dataKey="time" tick={{ fontSize: 10, fill: '#71717a' }} />
                <YAxis tick={{ fontSize: 10, fill: '#71717a' }} />
                <Tooltip contentStyle={{ background: '#18181b', border: '1px solid #27272a', fontSize: 12 }} />
                <Area type="monotone" dataKey="count" stroke="#06b6d4" fill="url(#rateGrad)" strokeWidth={2} />
              </AreaChart>
            </ResponsiveContainer>
          </div>
        </div>

        <div className="rounded-lg border border-zinc-800 bg-zinc-900/40 p-4">
          <h3 className="mb-2 text-xs font-semibold uppercase tracking-wider text-zinc-500">Event Distribution</h3>
          <div className="h-32">
            <ResponsiveContainer width="100%" height="100%">
              <PieChart>
                <Pie data={pieData} dataKey="value" nameKey="name" cx="50%" cy="50%" outerRadius={50} innerRadius={25}>
                  {pieData.map((_, i) => (
                    <Cell key={i} fill={COLORS[i % COLORS.length]} />
                  ))}
                </Pie>
                <Tooltip contentStyle={{ background: '#18181b', border: '1px solid #27272a', fontSize: 12 }} />
              </PieChart>
            </ResponsiveContainer>
          </div>
          <div className="mt-2 flex flex-wrap gap-2">
            {pieData.slice(0, 4).map((d, i) => (
              <span key={d.name} className="flex items-center gap-1 text-[10px] text-zinc-500">
                <span className="h-2 w-2 rounded-full" style={{ backgroundColor: COLORS[i % COLORS.length] }} />
                {d.name.split('.').pop()} ({d.value})
              </span>
            ))}
          </div>
        </div>

        <div className="rounded-lg border border-zinc-800 bg-zinc-900/40 p-4">
          <h3 className="mb-2 text-xs font-semibold uppercase tracking-wider text-zinc-500">Latest Activity</h3>
          <div className="space-y-2">
            {latestDecision && (
              <div className="rounded bg-zinc-800/40 p-2">
                <p className="text-[10px] font-medium text-cyan-400">Decision Generated</p>
                <p className="text-[10px] text-zinc-500">
                  {(latestDecision as Record<string, unknown>).decision as string ?? ''} - {(latestDecision as Record<string, unknown>).confidence as number ?? 0}
                </p>
              </div>
            )}
            {latestThreat && (
              <div className="rounded bg-zinc-800/40 p-2">
                <p className="text-[10px] font-medium text-red-400">Threat Detected</p>
                <p className="text-[10px] text-zinc-500">{(latestThreat as Record<string, unknown>).entity_id as string ?? ''}</p>
              </div>
            )}
            {!latestDecision && !latestThreat && (
              <p className="text-xs text-zinc-600">Waiting for events...</p>
            )}
          </div>
        </div>
      </div>

      <div className="rounded-lg border border-zinc-800 bg-zinc-900/40">
        <div className="border-b border-zinc-800 px-4 py-3">
          <h3 className="text-sm font-semibold text-zinc-300">Event Feed</h3>
        </div>
        <div ref={feedRef} className="h-80 overflow-y-auto">
          {events.length === 0 ? (
            <div className="flex items-center justify-center h-full">
              <p className="text-sm text-zinc-600">Waiting for incoming events...</p>
            </div>
          ) : (
            events.map((ev, i) => (
              <div key={i} className="border-b border-zinc-800/50 px-4 py-2 hover:bg-zinc-800/20">
                <div className="flex items-center justify-between">
                  <span className="text-xs font-medium text-cyan-400">{ev.subject}</span>
                  <span className="text-[10px] text-zinc-600">{new Date(ev.timestamp).toLocaleTimeString()}</span>
                </div>
                <p className="mt-0.5 truncate text-[11px] text-zinc-500">
                  {ev.raw.slice(0, 200)}
                </p>
              </div>
            ))
          )}
        </div>
      </div>
    </div>
  );
}
