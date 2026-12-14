'use client';

import { usePathname } from 'next/navigation';
import Sidebar from "@/components/Sidebar";
import { AuthProvider, useAuth } from '@/lib/auth-context';
import { useEffect } from 'react';

function AuthGate({ children }: { children: React.ReactNode }) {
  const { user, loading } = useAuth();
  const pathname = usePathname();
  const isPublic = pathname === '/login';

  useEffect(() => {
    if (!loading && !user && !isPublic) {
      window.location.href = '/login';
    }
  }, [loading, user, isPublic]);

  if (loading && !isPublic) {
    return (
      <div className="flex items-center justify-center min-h-screen bg-[#0f1117]">
        <div className="h-6 w-6 animate-spin rounded-full border-2 border-cyan-500 border-t-transparent" />
      </div>
    );
  }

  return <>{children}</>;
}

export function Providers({ children }: { children: React.ReactNode }) {
  const pathname = usePathname();
  const isLogin = pathname === '/login';

  return (
    <AuthProvider>
      <AuthGate>
        {!isLogin && <Sidebar />}
        <main className={isLogin ? '' : 'lg:pl-60 min-h-screen'}>
          <div className="mx-auto max-w-7xl px-4 py-6 sm:px-6 lg:px-8 pt-16 lg:pt-6">
            {children}
          </div>
        </main>
      </AuthGate>
    </AuthProvider>
  );
}
