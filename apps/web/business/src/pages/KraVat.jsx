// A-45 KRA VAT export: for a month, the VAT summary (output VAT on sales, input VAT on purchases, net payable or
// credit carried forward) and a CSV download of each register a VAT3 return is filed from. Both need the
// Accountant role. Nothing is filed from here; the CSVs are for the owner or their accountant to upload on iTax.
import React, { useCallback, useEffect, useState } from 'react';
import { downloadVatExport, getVatSummary } from '../api';
import { formatKES, toCents } from '../lib/money';
import { Card, ErrorNotice, Field, Loading, inputClass, secondaryButton } from '../components/ui';

export const REGISTERS = [
  { key: 'sales', label: 'Sales to VAT-registered buyers', hint: 'Standard-rated invoices where the buyer has a KRA PIN.' },
  { key: 'sales_unregistered', label: 'Sales to unregistered buyers', hint: 'Invoices without a buyer PIN, plus POS sales by day.' },
  { key: 'purchases', label: 'Purchases (input VAT)', hint: 'Approved supplier invoices carrying VAT.' },
];

// VAT for a month is due by the 20th of the next, so the screen opens on last month.
export function previousMonth(today = new Date()) {
  const y = today.getFullYear();
  const m = today.getMonth(); // 0-based: this is already "last month" as a 1-based number
  return m === 0 ? `${y - 1}-12` : `${y}-${String(m).padStart(2, '0')}`;
}

const currentMonth = (today = new Date()) => `${today.getFullYear()}-${String(today.getMonth() + 1).padStart(2, '0')}`;

function saveBlob(blob, filename) {
  if (typeof URL === 'undefined' || typeof URL.createObjectURL !== 'function') return;
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

export default function KraVatPage() {
  const [period, setPeriod] = useState(() => previousMonth());
  const [summary, setSummary] = useState(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);
  const [downloading, setDownloading] = useState('');
  const [downloadError, setDownloadError] = useState(null);

  const valid = /^\d{4}-(0[1-9]|1[0-2])$/.test(period);

  const load = useCallback(() => {
    if (!/^\d{4}-(0[1-9]|1[0-2])$/.test(period)) return;
    setLoading(true);
    setError(null);
    getVatSummary(period)
      .then(setSummary)
      .catch((err) => { setSummary(null); setError(err); })
      .finally(() => setLoading(false));
  }, [period]);
  useEffect(load, [load]);

  const download = async (register) => {
    setDownloading(register);
    setDownloadError(null);
    try {
      const { blob, filename } = await downloadVatExport(period, register);
      saveBlob(blob, filename || `vat_${register}_${period}.csv`);
    } catch (err) {
      setDownloadError(err);
    } finally {
      setDownloading('');
    }
  };

  const payable = summary ? toCents(summary.vat_payable) ?? 0n : 0n;
  const credit = summary ? toCents(summary.credit_carried_forward) ?? 0n : 0n;

  return (
    <div className="space-y-6 animate-fade-in">
      <Card title="KRA VAT return">
        <div className="flex flex-wrap items-end gap-4">
          <Field label="Tax period (month)" htmlFor="vat-period">
            <input id="vat-period" type="month" className={`${inputClass} w-44`} value={period} max={currentMonth()}
              onChange={(e) => setPeriod(e.target.value)} />
          </Field>
          <p className="text-[11px] text-textMuted max-w-md">
            The return for a month is due on iTax by the 20th of the following month.
          </p>
        </div>
        {!valid && <p className="text-[11px] text-red-600">Choose a month.</p>}
        <div className="p-3 bg-amber-50 text-amber-900 rounded-lg text-xs border border-amber-100" role="note">
          <strong>Check before uploading:</strong> the CSV columns follow the iTax VAT3 return sheets as they were when this
          export was built. KRA revises that template, so compare the column headers against the current template on iTax
          before you upload. Nothing is filed from Senti.
        </div>
      </Card>

      {valid && (
        <Card title={`Summary for ${period}`}>
          {loading && <Loading label="Building the VAT summary…" />}
          {!loading && error && <ErrorNotice error={error} onRetry={load} />}
          {!loading && !error && summary && (
            <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
              <div className="border border-indigo-100 rounded-xl p-3">
                <span className="block text-[10px] font-semibold text-textMuted uppercase">Output VAT (sales)</span>
                <span className="block text-sm font-bold font-mono text-primary mt-1" data-testid="vat-output">{formatKES(summary.output_vat)}</span>
              </div>
              <div className="border border-indigo-100 rounded-xl p-3">
                <span className="block text-[10px] font-semibold text-textMuted uppercase">Input VAT (purchases)</span>
                <span className="block text-sm font-bold font-mono text-primary mt-1" data-testid="vat-input">{formatKES(summary.input_vat)}</span>
              </div>
              <div className={`rounded-xl p-3 border ${payable > 0n ? 'bg-red-50 border-red-100' : 'border-indigo-100'}`}>
                <span className="block text-[10px] font-semibold text-textMuted uppercase">VAT payable</span>
                <span className="block text-sm font-bold font-mono text-primary mt-1" data-testid="vat-payable">{formatKES(summary.vat_payable)}</span>
              </div>
              <div className={`rounded-xl p-3 border ${credit > 0n ? 'bg-emerald-50 border-emerald-100' : 'border-indigo-100'}`}>
                <span className="block text-[10px] font-semibold text-textMuted uppercase">Credit carried forward</span>
                <span className="block text-sm font-bold font-mono text-primary mt-1" data-testid="vat-credit">{formatKES(summary.credit_carried_forward)}</span>
              </div>
            </div>
          )}
        </Card>
      )}

      {valid && (
        <Card title="Download registers (CSV)">
          <ul className="space-y-2">
            {REGISTERS.map((r) => {
              const rows = summary?.rows?.[r.key];
              return (
                <li key={r.key} className="flex items-center justify-between gap-3 flex-wrap bg-indigo-50/10 border border-indigo-100/50 rounded-xl p-3">
                  <div>
                    <p className="text-xs font-semibold text-primary">{r.label}</p>
                    <p className="text-[11px] text-textMuted">
                      {r.hint}{typeof rows === 'number' ? ` ${rows} row${rows === 1 ? '' : 's'} for ${period}.` : ''}
                    </p>
                  </div>
                  <button type="button" className={secondaryButton} onClick={() => download(r.key)} disabled={!!downloading}
                    aria-label={`Download ${r.label} CSV`}>
                    {downloading === r.key ? 'Preparing…' : 'Download CSV'}
                  </button>
                </li>
              );
            })}
          </ul>
          <ErrorNotice error={downloadError} />
        </Card>
      )}
    </div>
  );
}
