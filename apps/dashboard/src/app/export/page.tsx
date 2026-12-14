'use client';

import { useState } from 'react';

const API_BASE = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';
const API_KEY = process.env.NEXT_PUBLIC_API_KEY;

const exportTypes = [
  { id: 'entities', label: 'Entities', description: 'IP, user agent, risk score, first/last seen' },
  { id: 'iocs', label: 'Indicators of Compromise', description: 'Type, value, confidence, severity, source' },
  { id: 'campaigns', label: 'Campaigns', description: 'Name, type, risk score, entity count, detection dates' },
  { id: 'audit-logs', label: 'Audit Logs', description: 'Action, resource, IP, entity ID, timestamp' },
];

export default function ExportPage() {
  const [downloading, setDownloading] = useState<string | null>(null);
  const [error, setError] = useState('');

  const handleExport = async (type: string) => {
    setDownloading(type);
    setError('');
    try {
      const headers: Record<string, string> = {};
      if (API_KEY) headers['X-API-Key'] = API_KEY;

      const res = await fetch(`${API_BASE}/export/${type}`, { headers });
      if (!res.ok) {
        const err = await res.json().catch(() => ({ error: 'Export failed' }));
        throw new Error(err.error || `HTTP ${res.status}`);
      }
      const blob = await res.blob();
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `${type}-${new Date().toISOString().split('T')[0]}.csv`;
      document.body.appendChild(a);
      a.click();
      document.body.removeChild(a);
      URL.revokeObjectURL(url);
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : 'Download failed');
    } finally {
      setDownloading(null);
    }
  };

  return (
    <div style={{ padding: '24px' }}>
      <h1 style={{ fontSize: '1.5rem', fontWeight: 700, marginBottom: '8px' }}>Data Export</h1>
      <p style={{ color: '#94a3b8', fontSize: '0.875rem', marginBottom: '24px' }}>
        Download CSV exports of system data for reporting and analysis.
      </p>

      {error && (
        <div style={{
          background: '#fef2f2', color: '#991b1b', padding: '8px 16px',
          borderRadius: '6px', marginBottom: '16px', fontSize: '0.875rem',
        }}>
          {error}
        </div>
      )}

      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(280px, 1fr))', gap: '16px' }}>
        {exportTypes.map((et) => (
          <div key={et.id} style={{
            background: '#1e293b', borderRadius: '8px', padding: '20px',
            display: 'flex', flexDirection: 'column', gap: '12px',
          }}>
            <div>
              <h3 style={{ fontSize: '1rem', fontWeight: 600, margin: 0 }}>{et.label}</h3>
              <p style={{ fontSize: '0.8rem', color: '#94a3b8', marginTop: '4px' }}>{et.description}</p>
            </div>
            <button
              onClick={() => handleExport(et.id)}
              disabled={downloading === et.id}
              style={{
                padding: '10px 16px', borderRadius: '6px', border: 'none',
                background: downloading === et.id ? '#475569' : '#3b82f6',
                color: '#fff', cursor: 'pointer', fontWeight: 600, fontSize: '0.875rem',
                display: 'flex', alignItems: 'center', justifyContent: 'center', gap: '8px',
              }}
            >
              {downloading === et.id ? 'Downloading...' : 'Download CSV'}
              <span style={{ fontSize: '1.1rem' }}>&darr;</span>
            </button>
          </div>
        ))}
      </div>
    </div>
  );
}
