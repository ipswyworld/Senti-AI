// What an exchange-rate move does to this workspace, in shillings (core/api/src/fx_impact.rs).
import React, { useState } from 'react';
import { getFxImpact } from '../api';
import { Card, Empty, ErrorNotice, Field, inputClass, primaryButton } from '../components/ui';

// Amounts arrive as exact decimal strings; group the digits without passing through floating point.
export function kes(value) {
  const [, sign, whole, rest] = /^(-?)(\d+)(.*)$/.exec(String(value)) || [];
  if (whole === undefined) return String(value);
  return `${sign === '-' ? '−' : ''}KES ${whole.replace(/\B(?=(\d{3})+$)/g, ',')}${rest}`;
}

export default function FxImpactPage() {
  const [currency, setCurrency] = useState('USD');
  const [newRate, setNewRate] = useState('');
  const [oldRate, setOldRate] = useState('');
  const [result, setResult] = useState(null);
  const [error, setError] = useState(null);
  const [busy, setBusy] = useState(false);

  const submit = async (e) => {
    e.preventDefault();
    setBusy(true);
    setError(null);
    setResult(null);
    try {
      setResult(await getFxImpact({ currency: currency.trim(), newRate: newRate.trim(), oldRate: oldRate.trim() }));
    } catch (err) {
      setError(err);
    } finally {
      setBusy(false);
    }
  };

  const loss = result?.net_impact_kes.startsWith('-');
  return (
    <div className="space-y-6 animate-fade-in">
      <Card title="Exchange-rate impact">
        <p className="text-xs text-slate-700 max-w-[70ch]">
          See what you would gain or lose if a currency moved. Uses the foreign-currency assets and debts recorded for this workspace.
        </p>
        <form onSubmit={submit} className="flex flex-wrap items-end gap-4">
          <Field label="Currency" htmlFor="fx-currency">
            <input id="fx-currency" className={`${inputClass} w-24 uppercase`} maxLength={3} value={currency} onChange={(e) => setCurrency(e.target.value)} />
          </Field>
          <Field label="New rate (KES)" htmlFor="fx-new">
            <input id="fx-new" className={`${inputClass} w-32`} inputMode="decimal" value={newRate} onChange={(e) => setNewRate(e.target.value)} placeholder="135.50" />
          </Field>
          <Field label="Old rate (optional)" htmlFor="fx-old">
            <input id="fx-old" className={`${inputClass} w-32`} inputMode="decimal" value={oldRate} onChange={(e) => setOldRate(e.target.value)} placeholder="Recorded rate" />
          </Field>
          <button type="submit" className={primaryButton} disabled={busy || currency.trim().length !== 3 || !newRate.trim()}>
            {busy ? 'Working it out…' : 'Show impact'}
          </button>
        </form>
        {error && <ErrorNotice error={error} />}
      </Card>
      {result && (
        <Card title={`${result.currency} from ${result.old_rate} to ${result.new_rate} (${result.pct_move}%)`}>
          <p role="status" className={`text-sm font-semibold ${loss ? 'text-red-700' : 'text-emerald-700'}`}>Net effect: {kes(result.net_impact_kes)}</p>
          {result.exposures.length === 0 && <Empty>Nothing recorded for this workspace could be priced in {result.currency}.</Empty>}
          {result.exposures.length > 0 && (
            <div className="overflow-x-auto">
              <table className="w-full text-xs">
                <thead><tr className="text-left text-textMuted">
                  <th scope="col" className="py-2 pr-4">Item</th><th scope="col" className="py-2 pr-4">Why it counts</th>
                  <th scope="col" className="py-2 pr-4 text-right">{result.currency}</th><th scope="col" className="py-2 text-right">Effect</th>
                </tr></thead>
                <tbody>
                  {result.exposures.map((x, i) => (
                    <tr key={`${x.name}-${i}`} className="border-t border-indigo-50">
                      <td className="py-2 pr-4">{x.name}</td>
                      <td className="py-2 pr-4 text-textMuted">{x.side}, {x.via}</td>
                      <td className="py-2 pr-4 text-right font-mono">{x.amount}</td>
                      <td className="py-2 text-right font-mono">{kes(x.impact_kes)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
          {result.skipped.length > 0 && (
            <div className="text-xs text-slate-700">
              <p className="font-semibold">Left out of the figure</p>
              <ul className="list-disc pl-5">{result.skipped.map((s, i) => <li key={`${s.name}-${i}`}>{s.name}: {s.reason}</li>)}</ul>
            </div>
          )}
        </Card>
      )}
    </div>
  );
}
