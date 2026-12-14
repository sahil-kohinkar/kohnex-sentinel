'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import { getLlmStats, analyzePrompt, listLlmLogs } from '@/lib/api';
import type { LlmPromptStats, LlmAnalyzeResponse, LlmPromptLogRow } from '@/lib/types';

export default function LlmGatewayPage() {
  const [stats, setStats] = useState<LlmPromptStats | null>(null);
  const [prompt, setPrompt] = useState('');
  const [analysis, setAnalysis] = useState<LlmAnalyzeResponse | null>(null);
  const [analyzing, setAnalyzing] = useState(false);
  const [recentLogs, setRecentLogs] = useState<LlmPromptLogRow[]>([]);

  useEffect(() => {
    getLlmStats().then(setStats).catch(() => {});
    listLlmLogs(10).then(setRecentLogs).catch(() => {});
  }, []);

  async function handleAnalyze() {
    if (!prompt.trim()) return;
    setAnalyzing(true);
    try {
      const res = await analyzePrompt({ prompt });
      setAnalysis(res);
      setStats(prev => prev ? {
        ...prev,
        total: prev.total + 1,
        blocked: prev.blocked + (res.decision === 'block' ? 1 : 0),
        escalated: prev.escalated + (res.decision === 'escalate' ? 1 : 0),
        high_risk: prev.high_risk + (res.risk_score >= 0.7 ? 1 : 0),
      } : null);
      listLlmLogs(10).then(setRecentLogs).catch(() => {});
    } catch {
      // ignore
    }
    setAnalyzing(false);
  }

  return (
    <div className="space-y-6">
      <h1 className="text-2xl font-bold text-zinc-100">LLM Security Gateway</h1>

      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <div className="rounded-lg border border-zinc-700 bg-zinc-800/50 p-4">
          <p className="text-xs text-zinc-500 uppercase tracking-wide">Total Analyzed</p>
          <p className="mt-1 text-2xl font-bold text-zinc-100">{stats?.total ?? '-'}</p>
        </div>
        <div className="rounded-lg border border-zinc-700 bg-zinc-800/50 p-4">
          <p className="text-xs text-zinc-500 uppercase tracking-wide">Blocked</p>
          <p className="mt-1 text-2xl font-bold text-red-400">{stats?.blocked ?? '-'}</p>
        </div>
        <div className="rounded-lg border border-zinc-700 bg-zinc-800/50 p-4">
          <p className="text-xs text-zinc-500 uppercase tracking-wide">Escalated</p>
          <p className="mt-1 text-2xl font-bold text-yellow-400">{stats?.escalated ?? '-'}</p>
        </div>
        <div className="rounded-lg border border-zinc-700 bg-zinc-800/50 p-4">
          <p className="text-xs text-zinc-500 uppercase tracking-wide">High Risk</p>
          <p className="mt-1 text-2xl font-bold text-orange-400">{stats?.high_risk ?? '-'}</p>
        </div>
      </div>

      <div className="rounded-lg border border-zinc-700 bg-zinc-800/50 p-4">
        <h2 className="mb-3 text-lg font-semibold text-zinc-200">Test Prompt Analysis</h2>
        <textarea
          value={prompt}
          onChange={e => setPrompt(e.target.value)}
          placeholder="Enter a prompt to analyze for security risks..."
          className="mb-3 w-full rounded-md border border-zinc-700 bg-zinc-900 p-3 text-sm text-zinc-200 placeholder-zinc-500 focus:border-cyan-600 focus:outline-none"
          rows={4}
        />
        <button
          onClick={handleAnalyze}
          disabled={analyzing || !prompt.trim()}
          className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-medium text-white hover:bg-cyan-500 disabled:opacity-50"
        >
          {analyzing ? 'Analyzing...' : 'Analyze'}
        </button>

        {analysis && (
          <div className={`mt-4 rounded-md border p-3 ${analysis.decision === 'block' ? 'border-red-700 bg-red-900/20' : analysis.decision === 'escalate' ? 'border-yellow-700 bg-yellow-900/20' : 'border-green-700 bg-green-900/20'}`}>
            <div className="flex items-center gap-3">
              <span className={`text-sm font-bold ${analysis.decision === 'block' ? 'text-red-400' : analysis.decision === 'escalate' ? 'text-yellow-400' : 'text-green-400'}`}>
                {analysis.decision.toUpperCase()}
              </span>
              <span className="text-xs text-zinc-400">Risk: {(analysis.risk_score * 100).toFixed(0)}%</span>
              <span className="text-xs text-zinc-400">Confidence: {(analysis.confidence * 100).toFixed(0)}%</span>
              <span className="text-xs text-zinc-400">Latency: {analysis.latency_ms}ms</span>
            </div>
            {analysis.findings.length > 0 && (
              <div className="mt-2 space-y-1">
                {analysis.findings.map((f, i) => (
                  <div key={i} className="flex items-center gap-2 text-xs">
                    <span className={`px-1.5 py-0.5 rounded font-medium ${f.severity === 'critical' ? 'bg-red-800 text-red-200' : f.severity === 'high' ? 'bg-orange-800 text-orange-200' : 'bg-yellow-800 text-yellow-200'}`}>
                      {f.severity}
                    </span>
                    <span className="text-zinc-300">{f.detector}: {f.pattern}</span>
                  </div>
                ))}
              </div>
            )}
          </div>
        )}
      </div>

      <div className="flex gap-3">
        <Link href="/llm/logs" className="rounded-md border border-zinc-600 px-4 py-2 text-sm text-zinc-300 hover:bg-zinc-700">View All Logs</Link>
        <Link href="/llm/rules" className="rounded-md border border-zinc-600 px-4 py-2 text-sm text-zinc-300 hover:bg-zinc-700">Manage Rules</Link>
      </div>

      {recentLogs.length > 0 && (
        <div className="rounded-lg border border-zinc-700 bg-zinc-800/50 p-4">
          <h2 className="mb-3 text-lg font-semibold text-zinc-200">Recent Prompts</h2>
          <div className="space-y-2">
            {recentLogs.map(log => (
              <div key={log.id} className="flex items-center gap-3 rounded-md bg-zinc-900/50 p-2 text-sm">
                <span className={`px-1.5 py-0.5 rounded text-xs font-medium ${log.decision === 'block' ? 'bg-red-800 text-red-200' : log.decision === 'escalate' ? 'bg-yellow-800 text-yellow-200' : 'bg-green-800 text-green-200'}`}>
                  {log.decision}
                </span>
                <span className="text-zinc-400 flex-1 truncate">{log.prompt_preview}</span>
                <span className="text-xs text-zinc-500">{(log.risk_score * 100).toFixed(0)}%</span>
                <span className="text-xs text-zinc-600">{new Date(log.created_at).toLocaleString()}</span>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
