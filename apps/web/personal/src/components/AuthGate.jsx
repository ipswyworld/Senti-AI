import React, { useEffect } from 'react';
import { Navigate, Outlet, useLocation } from 'react-router-dom';
import useStore from '../store/useStore';
import { authMe } from '../api';

// Real auth boundary. On first mount with a stored token, verifies it
// against the real /api/v2/auth/me endpoint (not just "a token exists in
// localStorage") - an expired/invalid token gets cleared and the user is
// bounced to /login instead of rendering a shell around dead auth state.
export default function AuthGate() {
  const location = useLocation();
  const isAuthenticated = useStore((s) => s.isAuthenticated);
  const authChecked = useStore((s) => s.authChecked);
  const setAuth = useStore((s) => s.setAuth);
  const clearAuth = useStore((s) => s.clearAuth);
  const markAuthChecked = useStore((s) => s.markAuthChecked);

  useEffect(() => {
    if (!isAuthenticated) {
      markAuthChecked();
      return;
    }
    let cancelled = false;
    authMe()
      .then((me) => { if (!cancelled) setAuth(me); })
      .catch(() => { if (!cancelled) clearAuth(); });
    return () => { cancelled = true; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  if (!isAuthenticated) {
    return <Navigate to="/login" replace state={{ from: location }} />;
  }

  if (!authChecked) {
    return (
      <div className="min-h-dvh flex items-center justify-center bg-background">
        <div className="flex flex-col items-center gap-3">
          <div className="w-8 h-8 rounded-full border-2 border-primary-200 border-t-primary-600 animate-spin" />
          <p className="text-sm text-textMuted">Loading your account…</p>
        </div>
      </div>
    );
  }

  return <Outlet />;
}
