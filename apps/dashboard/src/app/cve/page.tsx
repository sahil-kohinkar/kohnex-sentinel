'use client';

import { useEffect, useState } from 'react';

const API_BASE = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';
const API_KEY = process.env.NEXT_PUBLIC_API_KEY;

interface CveMapping {
  id: string;
  ioc_id: string | null;
  cve_id: string;
  description: string | null;
  cvss_score: number | null;
  severity: string | null;
  affected_product: string | null;
  vector_string: string | null;
  matched_at: string;
}

const SEVERITY_COLORS: Record<string, string> = {
  critical: '#ef4444',
  high: '#f97316',
  medium: '#eab308',
  low: '#22c55e',
  none: '#6b7280',
};

function cvssColor(score: number | null): string {
  if (score == null) return '#6b7280';
  if (score >= 9.0) return '#ef4444';
  if (score >= 7.0) return '#f97316';
  if (score >= 4.0) return '#eab308';
  return '#22c55e';
}

export default function CvePage() {
  const [mappings, setMappings] = useState<CveMapping[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [searchQuery, setSearchQuery] = useState('');
  const [searchResults, setSearchResults] = useState<Record<string, unknown> | null>(null);
  const [showForm, setShowForm] = useState(false);
  const [form, setForm] = useState({
    ioc_id: '',
    cve_id: '',
    description: '',
    cvss_score: '',
    severity: 'medium',
    affected_product: '',
  });

  const headers: Record<string, string> = { 'Content-Type': 'application/json' };
  if (API_KEY) headers['X-API-Key'] = API_KEY;

  const fetchMappings = async () => {
    try {
      const res = await fetch(`${API_BASE}/cve/mappings?limit=100&offset=0`, { headers });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const data = await res.json();
      setMappings(data);
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : 'Failed to load');
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => { fetchMappings(); }, []);

  const handleSearch = async () => {
    if (!searchQuery.trim()) return;
    try {
      const res = await fetch(`${API_BASE}/cve/search?q=${encodeURIComponent(searchQuery)}`, { headers });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const data = await res.json();
      setSearchResults(data);
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : 'Search failed');
    }
  };

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const body: Record<string, unknown> = { cve_id: form.cve_id };
      if (form.ioc_id) body.ioc_id = form.ioc_id;
      if (form.description) body.description = form.description;
      if (form.cvss_score) body.cvss_score = parseFloat(form.cvss_score);
      if (form.severity) body.severity = form.severity;
      if (form.affected_product) body.affected_product = form.affected_product;

      const res = await fetch(`${API_BASE}/cve/mappings`, {
        method: 'POST',
        headers,
        body: JSON.stringify(body),
      });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      setShowForm(false);
      setForm({ ioc_id: '', cve_id: '', description: '', cvss_score: '', severity: 'medium', affected_product: '' });
      fetchMappings();
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : 'Create failed');
    }
  };

  const handleDelete = async (id: string) => {
    try {
      const res = await fetch(`${API_BASE}/cve/mappings/${id}`, { method: 'DELETE', headers });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      fetchMappings();
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : 'Delete failed');
    }
  };

  const nvdUrl = (cveId: string) => `https://nvd.nist.gov/vuln/detail/${cveId}`;

  return (
    <div style={{ padding: '24px' }}>
      <h1 style={{ fontSize: '1.5rem', fontWeight: 700, marginBottom: '16px' }}>CVE Management</h1>

      {error && (
        <div style={{ background: '#fef2f2', color: '#991b1b', padding: '8px 16px', borderRadius: '6px', marginBottom: '16px', fontSize: '0.875rem' }}>
          {error}
        </div>
      )}

      {/* NVD Search */}
      <div style={{ background: '#1e293b', borderRadius: '8px', padding: '16px', marginBottom: '16px' }}>
        <h2 style={{ fontSize: '1rem', fontWeight: 600, marginBottom: '8px' }}>Search NVD Database</h2>
        <div style={{ display: 'flex', gap: '8px' }}>
          <input
            type="text"
            placeholder="Search CVEs (e.g. CVE-2024-0001)"
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            onKeyDown={(e) => e.key === 'Enter' && handleSearch()}
            style={{
              flex: 1, padding: '8px 12px', borderRadius: '6px', border: '1px solid #334155',
              background: '#0f172a', color: '#e2e8f0', fontSize: '0.875rem',
            }}
          />
          <button onClick={handleSearch} style={{
            padding: '8px 16px', borderRadius: '6px', border: 'none',
            background: '#3b82f6', color: '#fff', cursor: 'pointer', fontWeight: 600, fontSize: '0.875rem',
          }}>
            Search
          </button>
        </div>
        {searchResults && (
          <details style={{ marginTop: '12px' }}>
            <summary style={{ cursor: 'pointer', color: '#93c5fd', fontSize: '0.875rem' }}>
              NVD Search Results for &quot;{searchQuery}&quot;
            </summary>
            <pre style={{ marginTop: '8px', fontSize: '0.75rem', color: '#94a3b8', maxHeight: '400px', overflow: 'auto', whiteSpace: 'pre-wrap' }}>
              {JSON.stringify(searchResults, null, 2)}
            </pre>
          </details>
        )}
      </div>

      {/* Mappings List */}
      <div style={{ background: '#1e293b', borderRadius: '8px', padding: '16px' }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '12px' }}>
          <h2 style={{ fontSize: '1rem', fontWeight: 600 }}>CVE Mappings ({mappings.length})</h2>
          <button onClick={() => setShowForm(!showForm)} style={{
            padding: '6px 12px', borderRadius: '6px', border: 'none',
            background: showForm ? '#ef4444' : '#22c55e', color: '#fff', cursor: 'pointer', fontWeight: 600, fontSize: '0.8rem',
          }}>
            {showForm ? 'Cancel' : '+ Add Mapping'}
          </button>
        </div>

        {showForm && (
          <form onSubmit={handleCreate} style={{ background: '#0f172a', padding: '12px', borderRadius: '6px', marginBottom: '12px', display: 'flex', flexDirection: 'column', gap: '8px' }}>
            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '8px' }}>
              <div>
                <label style={{ fontSize: '0.75rem', color: '#94a3b8' }}>CVE ID *</label>
                <input type="text" required value={form.cve_id} onChange={(e) => setForm({ ...form, cve_id: e.target.value })}
                  style={{ width: '100%', padding: '6px 8px', borderRadius: '4px', border: '1px solid #334155', background: '#1e293b', color: '#e2e8f0', fontSize: '0.8rem' }} />
              </div>
              <div>
                <label style={{ fontSize: '0.75rem', color: '#94a3b8' }}>IOC ID</label>
                <input type="text" value={form.ioc_id} onChange={(e) => setForm({ ...form, ioc_id: e.target.value })}
                  style={{ width: '100%', padding: '6px 8px', borderRadius: '4px', border: '1px solid #334155', background: '#1e293b', color: '#e2e8f0', fontSize: '0.8rem' }} />
              </div>
              <div>
                <label style={{ fontSize: '0.75rem', color: '#94a3b8' }}>Severity</label>
                <select value={form.severity} onChange={(e) => setForm({ ...form, severity: e.target.value })}
                  style={{ width: '100%', padding: '6px 8px', borderRadius: '4px', border: '1px solid #334155', background: '#1e293b', color: '#e2e8f0', fontSize: '0.8rem' }}>
                  <option value="low">Low</option><option value="medium">Medium</option><option value="high">High</option><option value="critical">Critical</option>
                </select>
              </div>
              <div>
                <label style={{ fontSize: '0.75rem', color: '#94a3b8' }}>CVSS Score</label>
                <input type="number" step="0.1" min="0" max="10" value={form.cvss_score} onChange={(e) => setForm({ ...form, cvss_score: e.target.value })}
                  style={{ width: '100%', padding: '6px 8px', borderRadius: '4px', border: '1px solid #334155', background: '#1e293b', color: '#e2e8f0', fontSize: '0.8rem' }} />
              </div>
              <div>
                <label style={{ fontSize: '0.75rem', color: '#94a3b8' }}>Affected Product</label>
                <input type="text" value={form.affected_product} onChange={(e) => setForm({ ...form, affected_product: e.target.value })}
                  style={{ width: '100%', padding: '6px 8px', borderRadius: '4px', border: '1px solid #334155', background: '#1e293b', color: '#e2e8f0', fontSize: '0.8rem' }} />
              </div>
              <div style={{ gridColumn: 'span 2' }}>
                <label style={{ fontSize: '0.75rem', color: '#94a3b8' }}>Description</label>
                <input type="text" value={form.description} onChange={(e) => setForm({ ...form, description: e.target.value })}
                  style={{ width: '100%', padding: '6px 8px', borderRadius: '4px', border: '1px solid #334155', background: '#1e293b', color: '#e2e8f0', fontSize: '0.8rem' }} />
              </div>
            </div>
            <button type="submit" style={{
              padding: '8px', borderRadius: '6px', border: 'none',
              background: '#3b82f6', color: '#fff', cursor: 'pointer', fontWeight: 600,
            }}>
              Create Mapping
            </button>
          </form>
        )}

        {loading ? (
          <div style={{ color: '#94a3b8', fontSize: '0.875rem' }}>Loading mappings...</div>
        ) : mappings.length === 0 ? (
          <div style={{ color: '#64748b', fontSize: '0.875rem' }}>No CVE mappings yet. Add one above.</div>
        ) : (
          <div style={{ overflowX: 'auto' }}>
            <table style={{ width: '100%', fontSize: '0.8rem', borderCollapse: 'collapse' }}>
              <thead>
                <tr style={{ borderBottom: '1px solid #334155', color: '#94a3b8' }}>
                  <th style={{ textAlign: 'left', padding: '8px 4px' }}>CVE ID</th>
                  <th style={{ textAlign: 'left', padding: '8px 4px' }}>Severity</th>
                  <th style={{ textAlign: 'left', padding: '8px 4px' }}>CVSS</th>
                  <th style={{ textAlign: 'left', padding: '8px 4px' }}>Product</th>
                  <th style={{ textAlign: 'left', padding: '8px 4px' }}>Description</th>
                  <th style={{ textAlign: 'left', padding: '8px 4px' }}>IOC ID</th>
                  <th style={{ textAlign: 'right', padding: '8px 4px' }}>Actions</th>
                </tr>
              </thead>
              <tbody>
                {mappings.map((m) => (
                  <tr key={m.id} style={{ borderBottom: '1px solid #1e293b' }}>
                    <td style={{ padding: '8px 4px' }}>
                      <a href={nvdUrl(m.cve_id)} target="_blank" rel="noopener noreferrer"
                        style={{ color: '#60a5fa', textDecoration: 'none' }}>
                        {m.cve_id}
                      </a>
                    </td>
                    <td style={{ padding: '8px 4px' }}>
                      <span style={{
                        display: 'inline-block', padding: '2px 8px', borderRadius: '4px',
                        background: SEVERITY_COLORS[m.severity || 'none'] + '33',
                        color: SEVERITY_COLORS[m.severity || 'none'],
                        fontWeight: 600, fontSize: '0.75rem',
                      }}>
                        {m.severity || 'N/A'}
                      </span>
                    </td>
                    <td style={{ padding: '8px 4px' }}>
                      <span style={{ color: cvssColor(m.cvss_score), fontWeight: 600 }}>
                        {m.cvss_score != null ? m.cvss_score.toFixed(1) : 'N/A'}
                      </span>
                    </td>
                    <td style={{ padding: '8px 4px', color: '#e2e8f0' }}>{m.affected_product || '-'}</td>
                    <td style={{ padding: '8px 4px', color: '#94a3b8', maxWidth: '200px', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                      {m.description || '-'}
                    </td>
                    <td style={{ padding: '8px 4px', color: '#94a3b8', fontSize: '0.7rem' }}>
                      {m.ioc_id ? m.ioc_id.substring(0, 8) + '...' : '-'}
                    </td>
                    <td style={{ padding: '8px 4px', textAlign: 'right' }}>
                      <button onClick={() => handleDelete(m.id)} style={{
                        padding: '4px 8px', borderRadius: '4px', border: 'none',
                        background: '#ef4444', color: '#fff', cursor: 'pointer', fontSize: '0.75rem',
                      }}>
                        Delete
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  );
}
