// A-45 Invoices list: every sales invoice in the workspace with a status filter, plus the accounts-receivable aging
// summary (GET /business/invoices/ar-aging). Reading needs no special role; drafting needs cashier.
import React, { useCallback, useEffect, useState } from 'react';
import { getArAging, listInvoices } from '../api';
import { formatKES } from '../lib/money';
import { Card, Empty, ErrorNotice, Loading, StatusBadge, formatDate, inputClass, primaryButton } from '../components/ui';

export const INVOICE_STATUSES = [
  { value: '', label: 'All' },
  { value: 'draft', label: 'Draft' },
  { value: 'issued', label: 'Issued' },
  { value: 'partially_paid', label: 'Partially paid' },
  { value: 'paid', label: 'Paid' },
  { value: 'void', label: 'Void' },
];

const AGING_BUCKETS = [
  { key: 'current', label: 'Current' },
  { key: '1_30', label: '1–30 days' },
  { key: '31_60', label: '31–60 days' },
  { key: '61_90', label: '61–90 days' },
  { key: 'over_90', label: 'Over 90 days' },
];

function ArAgingSummary() {
  const [aging, setAging] = useState(null);
  const [error, setError] = useState(null);
  const [loading, setLoading] = useState(true);

  const load = useCallback(() => {
    setLoading(true);
    setError(null);
    getArAging()
      .then(setAging)
      .catch(setError)
      .finally(() => setLoading(false));
  }, []);
  useEffect(load, [load]);

  return (
    <Card title="Accounts receivable aging">
      {loading && <Loading />}
      {!loading && error && <ErrorNotice error={error} onRetry={load} />}
      {!loading && !error && aging && (
        <>
          <div className="grid grid-cols-2 md:grid-cols-6 gap-3">
            <div className="bg-indigo-50/30 border border-indigo-100 rounded-xl p-3">
              <span className="block text-[10px] font-semibold text-textMuted uppercase">Total outstanding</span>
              <span className="block text-sm font-bold font-mono text-primary mt-1" data-testid="ar-total">{formatKES(aging.total_outstanding)}</span>
            </div>
            {AGING_BUCKETS.map((b) => (
              <div key={b.key} className="border border-indigo-100 rounded-xl p-3">
                <span className="block text-[10px] font-semibold text-textMuted uppercase">{b.label}</span>
                <span className={`block text-sm font-bold font-mono mt-1 ${b.key === 'over_90' ? 'text-red-600' : 'text-primary'}`}>
                  {formatKES(aging.buckets?.[b.key] ?? 0)}
                </span>
              </div>
            ))}
          </div>
          {(aging.by_customer || []).length > 0 ? (
            <div className="overflow-x-auto">
              <table className="w-full text-xs">
                <caption className="sr-only">Outstanding balance by customer and age</caption>
                <thead>
                  <tr className="text-left text-textMuted border-b border-indigo-100">
                    <th scope="col" className="py-2 pr-3 font-semibold">Customer</th>
                    {AGING_BUCKETS.map((b) => <th key={b.key} scope="col" className="py-2 pr-3 font-semibold text-right">{b.label}</th>)}
                  </tr>
                </thead>
                <tbody>
                  {aging.by_customer.map((c) => (
                    <tr key={c.customer_name} className="border-b border-indigo-50">
                      <td className="py-2 pr-3">{c.customer_name}</td>
                      {AGING_BUCKETS.map((b) => (
                        <td key={b.key} className="py-2 pr-3 text-right font-mono">{formatKES(c[b.key] ?? 0)}</td>
                      ))}
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          ) : (
            <p className="text-xs text-textMuted">Nothing outstanding as of {formatDate(aging.as_of)}.</p>
          )}
        </>
      )}
    </Card>
  );
}

export default function InvoicesPage({ navigate }) {
  const [status, setStatus] = useState('');
  const [invoices, setInvoices] = useState([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);

  const load = useCallback(() => {
    setLoading(true);
    setError(null);
    listInvoices({ status: status || undefined, limit: 200 })
      .then((rows) => setInvoices(Array.isArray(rows) ? rows : []))
      .catch(setError)
      .finally(() => setLoading(false));
  }, [status]);
  useEffect(load, [load]);

  return (
    <div className="space-y-6 animate-fade-in">
      <ArAgingSummary />

      <Card
        title="Sales invoices"
        actions={(
          <>
            <label htmlFor="invoice-status-filter" className="text-[10px] font-semibold uppercase text-primary">Status</label>
            <select
              id="invoice-status-filter"
              value={status}
              onChange={(e) => setStatus(e.target.value)}
              className={`${inputClass} w-auto`}
            >
              {INVOICE_STATUSES.map((s) => <option key={s.value} value={s.value}>{s.label}</option>)}
            </select>
            <button type="button" className={primaryButton} onClick={() => navigate('/invoices/new')}>New invoice</button>
          </>
        )}
      >
        {loading && <Loading label="Loading invoices…" />}
        {!loading && error && <ErrorNotice error={error} onRetry={load} />}
        {!loading && !error && invoices.length === 0 && (
          <Empty>{status ? 'No invoices with this status.' : 'No invoices yet. Create your first one with "New invoice".'}</Empty>
        )}
        {!loading && !error && invoices.length > 0 && (
          <div className="overflow-x-auto">
            <table className="w-full text-xs">
              <caption className="sr-only">Sales invoices</caption>
              <thead>
                <tr className="text-left text-textMuted border-b border-indigo-100">
                  <th scope="col" className="py-2 pr-3 font-semibold">Number</th>
                  <th scope="col" className="py-2 pr-3 font-semibold">Customer</th>
                  <th scope="col" className="py-2 pr-3 font-semibold">Status</th>
                  <th scope="col" className="py-2 pr-3 font-semibold">Invoice date</th>
                  <th scope="col" className="py-2 pr-3 font-semibold">Due</th>
                  <th scope="col" className="py-2 pr-3 font-semibold text-right">Total</th>
                  <th scope="col" className="py-2 pr-3 font-semibold text-right">Balance due</th>
                </tr>
              </thead>
              <tbody>
                {invoices.map((inv) => (
                  <tr key={inv.invoice_id} className="border-b border-indigo-50 hover:bg-indigo-50/30">
                    <td className="py-2 pr-3">
                      <button
                        type="button"
                        onClick={() => navigate(`/invoices/${inv.invoice_id}`)}
                        className="text-accent font-semibold hover:underline font-mono"
                      >
                        {inv.invoice_number || 'Draft'}
                      </button>
                    </td>
                    <td className="py-2 pr-3">{inv.customer_name}</td>
                    <td className="py-2 pr-3"><StatusBadge status={inv.status} /></td>
                    <td className="py-2 pr-3">{formatDate(inv.invoice_date)}</td>
                    <td className="py-2 pr-3">{formatDate(inv.due_date)}</td>
                    <td className="py-2 pr-3 text-right font-mono">{formatKES(inv.total_amount)}</td>
                    <td className="py-2 pr-3 text-right font-mono">{inv.status === 'void' ? '—' : formatKES(inv.balance_due)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>
    </div>
  );
}
