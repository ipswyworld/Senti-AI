// senti_control_centre/src/components/common/RouteErrorBoundary.tsx
//
// Real gap closed: the app had zero React error boundaries anywhere.
// A render crash in a single page's content (e.g. Approvals.tsx passing
// a non-array into DataTable's virtualizer) unmounted the ENTIRE React
// tree, including the sidebar/topbar - not just that page's content
// area. Wraps <Outlet /> in WorkstationLayout, keyed by pathname so
// navigating to a different page remounts a fresh boundary instead of
// staying stuck on the crash.

import React from 'react';

interface Props {
  children: React.ReactNode;
}

interface State {
  error: Error | null;
}

export class RouteErrorBoundary extends React.Component<Props, State> {
  state: State = { error: null };

  static getDerivedStateFromError(error: Error): State {
    return { error };
  }

  componentDidCatch(error: Error, info: React.ErrorInfo) {
    console.error('[RouteErrorBoundary] page crashed:', error, info.componentStack);
  }

  render() {
    if (this.state.error) {
      return (
        <div style={{
          display: 'flex', flexDirection: 'column', alignItems: 'center',
          justifyContent: 'center', minHeight: '50vh', textAlign: 'center',
          padding: 32, gap: 12,
        }}>
          <div style={{ fontSize: 15, fontWeight: 700, color: 'var(--text-primary)' }}>
            This page hit an error
          </div>
          <div style={{ fontSize: 12, color: 'var(--text-muted)', maxWidth: 480 }}>
            {this.state.error.message || 'Something went wrong rendering this page.'}
          </div>
          <button
            onClick={() => window.location.reload()}
            style={{
              marginTop: 8, padding: '8px 16px', fontSize: 12, fontWeight: 600,
              borderRadius: 6, border: '1px solid var(--border-color)',
              background: 'var(--surface-secondary)', color: 'var(--text-primary)',
              cursor: 'pointer',
            }}
          >
            Reload page
          </button>
        </div>
      );
    }
    return this.props.children;
  }
}
