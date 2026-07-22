// senti_control_centre/src/components/common/QueryState.tsx
//
// Small, shared wrapper for the loading/error/empty states pages render
// around a react-query result. DataTable.tsx already has its own
// internal skeleton-row/error-row/empty-row rendering for `loading` /
// `error` / zero-rows - this component is NOT meant to duplicate that
// (never wrap a <DataTable> in <QueryState loading .../>, just keep
// passing `loading`/`error` straight into DataTable as before). This is
// for everything else: pages/sections that render their own markup
// (card grids, custom tables, dashboards) and, before this, each
// invented a slightly different ad hoc "Loading..." string, silently
// dropped query errors, or wrote a one-off empty-state <div> - see
// Dashboard.tsx's old bespoke `if (workspaceLoading) return <div>...`
// and ServiceHealth.tsx's old ad hoc "Loading service health..." /
// "No health data available" text for two real examples this replaced.

import React from 'react';

export interface QueryStateProps {
  loading?: boolean;
  error?: unknown;
  empty?: boolean;
  emptyMessage?: string;
  loadingMessage?: string;
  children: React.ReactNode;
}

function errorMessage(error: unknown): string {
  if (!error) return 'Something went wrong loading this data.';
  if (error instanceof Error && error.message) return error.message;
  if (typeof error === 'string') return error;
  return 'Something went wrong loading this data.';
}

export function QueryState({
  loading,
  error,
  empty,
  emptyMessage = 'No records found',
  loadingMessage = 'Loading...',
  children,
}: QueryStateProps) {
  if (loading) {
    return (
      <div style={{
        display: 'flex', alignItems: 'center', justifyContent: 'center', gap: 10,
        minHeight: 160, color: 'var(--text-muted)', fontSize: 12, fontFamily: 'Inter,sans-serif',
      }}>
        <style>{'@keyframes qs-spin{to{transform:rotate(360deg)}}'}</style>
        <div style={{
          width: 16, height: 16, borderRadius: '50%',
          border: '2px solid var(--border-color)', borderTopColor: '#3B7FFF',
          animation: 'qs-spin 0.7s linear infinite', flex: 'none',
        }} />
        {loadingMessage}
      </div>
    );
  }

  if (error) {
    return (
      <div style={{
        padding: '28px 20px', textAlign: 'center', fontSize: 12,
        color: 'var(--accent-red-text)', background: 'rgba(255,56,88,.06)',
        border: '1px solid rgba(255,56,88,.2)', borderRadius: 10,
      }}>
        {errorMessage(error)}
      </div>
    );
  }

  if (empty) {
    return (
      <div style={{
        padding: '32px 20px', textAlign: 'center', fontSize: 12, color: 'var(--text-muted)',
      }}>
        {emptyMessage}
      </div>
    );
  }

  return <>{children}</>;
}
