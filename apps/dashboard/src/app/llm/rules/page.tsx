'use client';

import { useEffect, useState, useCallback } from 'react';
import { listLlmRules, createLlmRule, deleteLlmRule, toggleLlmRule } from '@/lib/api';
import type { LlmSecurityRuleRow } from '@/lib/types';

export default function LlmRulesPage() {
  const [rules, setRules] = useState<LlmSecurityRuleRow[]>([]);
  const [loading, setLoading] = useState(true);
  const [showForm, setShowForm] = useState(false);
  const [ruleType, setRuleType] = useState('injection');
  const [pattern, setPattern] = useState('');
  const [action, setAction] = useState('block');
  const [severity, setSeverity] = useState('high');
  const [description, setDescription] = useState('');

  const fetchRules = useCallback(async () => {
    setLoading(true);
    try {
      const data = await listLlmRules();
      setRules(data);
    } catch {
      setRules([]);
    }
    setLoading(false);
  }, []);

  useEffect(() => { fetchRules(); }, [fetchRules]);

  async function handleCreate(e: React.FormEvent) {
    e.preventDefault();
    try {
      await createLlmRule({ rule_type: ruleType, pattern, action, severity, description: description || undefined });
      setShowForm(false);
      setPattern('');
      setDescription('');
      await fetchRules();
    } catch {
      // ignore
    }
  }

  async function handleToggle(id: string) {
    try {
      await toggleLlmRule(id);
      await fetchRules();
    } catch {
      // ignore
    }
  }

  async function handleDelete(id: string) {
    try {
      await deleteLlmRule(id);
      await fetchRules();
    } catch {
      // ignore
    }
  }

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <h1 className="text-2xl font-bold text-zinc-100">Security Rules</h1>
        <button
          onClick={() => setShowForm(!showForm)}
          className="rounded-md bg-cyan-600 px-4 py-2 text-sm font-medium text-white hover:bg-cyan-500"
        >
          {showForm ? 'Cancel' : 'Add Rule'}
        </button>
      </div>

      {showForm && (
        <form onSubmit={handleCreate} className="rounded-lg border border-zinc-700 bg-zinc-800/50 p-4 space-y-3">
          <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <div>
              <label className="block text-xs text-zinc-400 mb-1">Rule Type</label>
              <select value={ruleType} onChange={e => setRuleType(e.target.value)} className="w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2 text-sm text-zinc-200">
                <option value="injection">Injection</option>
                <option value="pii">PII</option>
                <option value="harmful">Harmful</option>
              </select>
            </div>
            <div>
              <label className="block text-xs text-zinc-400 mb-1">Action</label>
              <select value={action} onChange={e => setAction(e.target.value)} className="w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2 text-sm text-zinc-200">
                <option value="block">Block</option>
                <option value="escalate">Escalate</option>
                <option value="log">Log Only</option>
              </select>
            </div>
            <div>
              <label className="block text-xs text-zinc-400 mb-1">Severity</label>
              <select value={severity} onChange={e => setSeverity(e.target.value)} className="w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2 text-sm text-zinc-200">
                <option value="critical">Critical</option>
                <option value="high">High</option>
                <option value="medium">Medium</option>
                <option value="low">Low</option>
              </select>
            </div>
          </div>
          <div>
            <label className="block text-xs text-zinc-400 mb-1">Regex Pattern</label>
            <input
              type="text"
              value={pattern}
              onChange={e => setPattern(e.target.value)}
              placeholder="e.g. (?i)ignore\s+all\s+previous\s+instructions"
              required
              className="w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2 text-sm text-zinc-200 placeholder-zinc-500"
            />
          </div>
          <div>
            <label className="block text-xs text-zinc-400 mb-1">Description</label>
            <input
              type="text"
              value={description}
              onChange={e => setDescription(e.target.value)}
              placeholder="Optional description"
              className="w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2 text-sm text-zinc-200 placeholder-zinc-500"
            />
          </div>
          <button type="submit" className="rounded-md bg-green-600 px-4 py-2 text-sm font-medium text-white hover:bg-green-500">Create Rule</button>
        </form>
      )}

      {loading && <p className="text-sm text-zinc-500">Loading...</p>}

      <div className="space-y-2">
        {rules.map(rule => (
          <div key={rule.id} className="flex items-center gap-3 rounded-lg border border-zinc-700 bg-zinc-800/50 p-3">
            <span className={`px-1.5 py-0.5 rounded text-xs font-medium ${rule.severity === 'critical' ? 'bg-red-800 text-red-200' : rule.severity === 'high' ? 'bg-orange-800 text-orange-200' : rule.severity === 'medium' ? 'bg-yellow-800 text-yellow-200' : 'bg-blue-800 text-blue-200'}`}>
              {rule.severity}
            </span>
            <span className={`px-1.5 py-0.5 rounded text-xs font-medium ${rule.action === 'block' ? 'bg-red-900 text-red-200' : rule.action === 'escalate' ? 'bg-yellow-900 text-yellow-200' : 'bg-zinc-700 text-zinc-300'}`}>
              {rule.action}
            </span>
            <span className="text-xs text-zinc-500 uppercase">{rule.rule_type}</span>
            <code className="flex-1 text-xs text-zinc-300 truncate">{rule.pattern}</code>
            {rule.description && <span className="text-xs text-zinc-500 hidden sm:block">{rule.description}</span>}
            <button
              onClick={() => handleToggle(rule.id)}
              className={`px-2 py-0.5 rounded text-xs ${rule.enabled ? 'bg-green-800 text-green-200' : 'bg-zinc-700 text-zinc-400'}`}
            >
              {rule.enabled ? 'ON' : 'OFF'}
            </button>
            <button
              onClick={() => handleDelete(rule.id)}
              className="px-2 py-0.5 rounded text-xs bg-red-800 text-red-200 hover:bg-red-700"
            >
              Delete
            </button>
          </div>
        ))}
        {!loading && rules.length === 0 && <p className="text-sm text-zinc-500">No rules defined.</p>}
      </div>
    </div>
  );
}
