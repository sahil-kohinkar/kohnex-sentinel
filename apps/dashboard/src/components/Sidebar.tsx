'use client';

import Link from 'next/link';
import { usePathname, useRouter } from 'next/navigation';
import { useState } from 'react';
import { useAuth } from '@/lib/auth-context';

const navItems = [
  { href: '/', label: 'Dashboard', icon: '◈' },
  { href: '/live', label: 'Live', icon: '●' },
  { href: '/alerts', label: 'Alerts', icon: '⚑' },
  { href: '/audit', label: 'Audit Log', icon: '📋' },
  { href: '/threat-intel', label: 'Threat Intel', icon: '⚔' },
  { href: '/webhooks', label: 'Webhooks', icon: '↗' },
  { href: '/entities', label: 'Entities', icon: '⊞' },
  { href: '/threats', label: 'Threats', icon: '⚡' },
  { href: '/campaigns', label: 'Campaigns', icon: '⟐' },
  { href: '/evidence', label: 'Evidence', icon: '◈' },
  { href: '/identity', label: 'Identity', icon: '◎' },
  { href: '/graph', label: 'Graph', icon: '◉' },
  { href: '/temporal', label: 'Temporal', icon: '⟳' },
  { href: '/probability', label: 'Risk', icon: '⚠' },
  { href: '/oracle', label: 'Oracle', icon: '◈' },
  { href: '/habituation', label: 'Habituation', icon: '◎' },
  { href: '/vector', label: 'Vector', icon: '⚡' },
  { href: '/association', label: 'Memory', icon: '⟐' },
  { href: '/cve', label: 'CVEs', icon: '⬡' },
  { href: '/llm', label: 'LLM Gateway', icon: '🧠' },
  { href: '/export', label: 'Export', icon: '⇓' },
  { href: '/mitre', label: 'MITRE ATT&CK', icon: '◈' },
  { href: '/settings', label: 'Settings', icon: '⚙' },
  { href: '/settings/data-retention', label: 'Data Retention', icon: '⏱' },
];

export default function Sidebar() {
  const pathname = usePathname();
  const router = useRouter();
  const [collapsed, setCollapsed] = useState(false);
  const [searchQ, setSearchQ] = useState('');
  const { user, logout } = useAuth();

  function handleSearch(e: React.FormEvent) {
    e.preventDefault();
    if (searchQ.trim()) {
      router.push(`/search?q=${encodeURIComponent(searchQ.trim())}`);
      setSearchQ('');
    }
  }

  return (
    <>
      <button
        onClick={() => setCollapsed(!collapsed)}
        className="fixed left-4 top-4 z-50 rounded-md border border-zinc-700 bg-zinc-900 p-2 text-zinc-400 hover:text-zinc-200 lg:hidden"
        aria-label="Toggle sidebar"
      >
        <svg className="h-5 w-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          {collapsed ? (
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
          ) : (
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 6h16M4 12h16M4 18h16" />
          )}
        </svg>
      </button>

      {!collapsed && (
        <div
          className="fixed inset-0 z-30 bg-black/50 lg:hidden"
          onClick={() => setCollapsed(true)}
        />
      )}

      <aside
        className={`fixed left-0 top-0 z-40 flex h-full flex-col border-r border-zinc-800 bg-zinc-900 transition-all duration-200 ${
          collapsed ? '-translate-x-full lg:translate-x-0 lg:w-16' : 'w-60'
        }`}
      >
        <div className="flex items-center gap-3 border-b border-zinc-800 px-4 py-4">
          <div className="flex h-8 w-8 items-center justify-center rounded bg-cyan-600 text-xs font-bold text-white">
            KX
          </div>
          {!collapsed && (
            <div className="overflow-hidden">
              <p className="text-sm font-semibold text-zinc-100">Kohnex Sentinel</p>
              <p className="text-xs text-zinc-500">VX Platform</p>
            </div>
          )}
        </div>

        {!collapsed && (
          <form onSubmit={handleSearch} className="px-3 pt-2">
            <input
              type="text"
              value={searchQ}
              onChange={(e) => setSearchQ(e.target.value)}
              placeholder="Search entities, IOCs..."
              className="w-full rounded-md border border-zinc-700 bg-zinc-800 px-3 py-1.5 text-sm text-zinc-200 placeholder-zinc-500 focus:border-cyan-600 focus:outline-none"
            />
          </form>
        )}

        <nav className="flex-1 overflow-y-auto py-4">
          <ul className="space-y-1 px-2">
            {navItems.map((item) => {
              const isActive = pathname === item.href;
              return (
                <li key={item.href}>
                  <Link
                    href={item.href}
                    onClick={() => setCollapsed(true)}
                    className={`flex items-center gap-3 rounded-md px-3 py-2 text-sm transition-colors ${
                      isActive
                        ? 'bg-cyan-600/20 text-cyan-400'
                        : 'text-zinc-400 hover:bg-zinc-800 hover:text-zinc-200'
                    }`}
                  >
                    <span className="flex-shrink-0 text-base">{item.icon}</span>
                    {!collapsed && <span>{item.label}</span>}
                  </Link>
                </li>
              );
            })}
          </ul>
        </nav>

        <div className="border-t border-zinc-800 px-4 py-3">
          {user && !collapsed && (
            <div className="mb-2 flex items-center justify-between">
              <div className="overflow-hidden">
                <p className="text-xs text-zinc-400 truncate">{user.email}</p>
                <p className="text-xs text-zinc-600 capitalize">{user.role}</p>
              </div>
              <button
                onClick={logout}
                className="text-xs text-zinc-600 hover:text-red-400"
              >
                logout
              </button>
            </div>
          )}
          <p className="text-xs text-zinc-600">Kohnex Sentinel VX</p>
        </div>
      </aside>
    </>
  );
}
