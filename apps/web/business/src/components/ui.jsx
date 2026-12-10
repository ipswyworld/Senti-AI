// Small shared pieces for the A-45 screens (invoices, receipts, KRA VAT, members), in the same Tailwind style as the
// rest of App.jsx: white rounded-2xl cards on the indigo background, text-xs body copy, primary headings.
import React from 'react';
import { roleLabel } from '../lib/roles';

export function Card({ title, actions, children, className = '' }) {
  return (
    <section className={`bg-white rounded-2xl border border-indigo-100 shadow-sm p-6 space-y-4 ${className}`}>
      {(title || actions) && (
        <div className="flex items-center justify-between gap-3 flex-wrap">
          {title && <h3 className="font-bold text-sm text-primary">{title}</h3>}
          {actions && <div className="flex items-center gap-2 flex-wrap">{actions}</div>}
        </div>
      )}
      {children}
    </section>
  );
}

// Turns an ApiError into a heading + explanation. The A-45 role gate answers 403 with
// {error: 'workspace_role_required', required_role, your_role}; that becomes "Needs the Accountant role".
export function describeError(error) {
  if (!error) return null;
  if (error.code === 'workspace_role_required') {
    const required = roleLabel(error.requiredRole);
    const yours = error.yourRole ? ` You are ${roleLabel(error.yourRole)}.` : '';
    return {
      title: `Needs the ${required} role`,
      message: `This needs the ${required} role or higher in this workspace.${yours} Ask a workspace owner or admin to change your role.`,
    };
  }
  if (error.code === 'not_a_member') {
    return { title: 'Not a member', message: error.message || 'You are no longer a member of this workspace.' };
  }
  if (error.status === 403) {
    return { title: 'Not allowed', message: error.message || "You don't have permission to do that." };
  }
  return { title: null, message: error.message || 'Something went wrong.' };
}

export function ErrorNotice({ error, onRetry }) {
  const d = describeError(error);
  if (!d) return null;
  return (
    <div role="alert" className="p-3 bg-red-50 text-red-600 rounded-lg text-xs border border-red-100 space-y-1">
      {d.title && <p className="font-bold">{d.title}</p>}
      <p>{d.message}</p>
      {onRetry && (
        <button type="button" onClick={onRetry} className="font-semibold underline hover:no-underline">
          Try again
        </button>
      )}
    </div>
  );
}

export function SuccessNotice({ children }) {
  if (!children) return null;
  return (
    <div role="status" className="p-3 bg-emerald-50 text-emerald-700 rounded-lg text-xs border border-emerald-100">
      {children}
    </div>
  );
}

export function Loading({ label = 'Loading…' }) {
  return <p role="status" className="text-xs text-textMuted">{label}</p>;
}

export function Empty({ children }) {
  return <p className="text-xs text-textMuted bg-indigo-50/20 border border-dashed border-indigo-100 rounded-xl p-4 text-center">{children}</p>;
}

const STATUS_STYLES = {
  draft: 'bg-slate-100 text-slate-700',
  issued: 'bg-blue-50 text-blue-700',
  partially_paid: 'bg-amber-50 text-amber-800',
  paid: 'bg-emerald-50 text-emerald-700',
  void: 'bg-red-50 text-red-700',
  queued: 'bg-blue-50 text-blue-700',
  failed: 'bg-red-50 text-red-700',
  sent: 'bg-emerald-50 text-emerald-700',
  delivered: 'bg-emerald-50 text-emerald-700',
};

export const statusLabel = (status) => (status ? status.replace(/_/g, ' ') : 'unknown');

export function StatusBadge({ status }) {
  return (
    <span className={`inline-block text-[10px] px-2 py-0.5 rounded font-bold uppercase tracking-wide ${STATUS_STYLES[status] || 'bg-slate-100 text-slate-700'}`}>
      {statusLabel(status)}
    </span>
  );
}

export function Field({ label, htmlFor, children, hint }) {
  return (
    <div>
      <label htmlFor={htmlFor} className="block text-[10px] font-semibold uppercase text-primary mb-1">{label}</label>
      {children}
      {hint && <p className="text-[10px] text-textMuted mt-1">{hint}</p>}
    </div>
  );
}

export const inputClass =
  'w-full bg-indigo-50/20 border border-indigo-100 rounded-lg px-2.5 py-2 text-xs focus:outline-none focus:border-accent disabled:opacity-60';

export const primaryButton =
  'bg-primary hover:bg-accent text-white text-xs font-semibold px-4 py-2 rounded-lg transition-all disabled:opacity-50 disabled:cursor-not-allowed';

export const secondaryButton =
  'border border-indigo-200 text-primary hover:bg-indigo-50 text-xs font-semibold px-4 py-2 rounded-lg transition-all disabled:opacity-50 disabled:cursor-not-allowed';

export const dangerButton =
  'border border-red-200 text-red-600 hover:bg-red-50 text-xs font-semibold px-4 py-2 rounded-lg transition-all disabled:opacity-50 disabled:cursor-not-allowed';

export function formatDate(value) {
  if (!value) return '—';
  const s = String(value);
  // Plain dates (YYYY-MM-DD) are shown as-is so a timezone never shifts them by a day.
  if (/^\d{4}-\d{2}-\d{2}$/.test(s)) return s;
  const d = new Date(s);
  return Number.isNaN(d.getTime()) ? s : d.toLocaleString('en-KE', { dateStyle: 'medium', timeStyle: 'short' });
}
