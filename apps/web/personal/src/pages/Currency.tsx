import React, { useState } from 'react';
import { IconArrowsExchange, IconLoader2 } from '@tabler/icons-react';
import { convertCurrency } from '../api';
import type { CurrencyConversion } from '../types';
import { useToast } from '../components/Toast';
import { errorMessage } from '../lib/errors';

// Real currency converter - wraps /api/v2/currency/convert (a real
// core/api proxy route, request shape confirmed via sdk/typescript's
// currency.convert: { amount, from_ccy, to_ccy }). Was already in
// api.ts from an earlier pass but never had a page.
const CURRENCIES = ['KES', 'USD', 'EUR', 'GBP', 'UGX', 'TZS'];

export default function Currency() {
  const toast = useToast();
  const [amount, setAmount] = useState('100');
  const [from, setFrom] = useState('USD');
  const [to, setTo] = useState('KES');
  const [result, setResult] = useState<CurrencyConversion | null>(null);
  const [loading, setLoading] = useState(false);

  const handleConvert = async (e: React.FormEvent) => {
    e.preventDefault();
    const value = parseFloat(amount);
    if (!Number.isFinite(value) || value <= 0) {
      toast.error('Enter a valid amount to convert.');
      return;
    }
    setLoading(true);
    setResult(null);
    try {
      const data = await convertCurrency(value, from, to);
      // The worker answers 200 with `error` when it has no rate for a currency.
      if (data.error) toast.error(data.error);
      else setResult(data);
    } catch (err) {
      toast.error(errorMessage(err, 'Could not fetch a conversion right now.'));
    } finally {
      setLoading(false);
    }
  };

  const swap = () => { setFrom(to); setTo(from); setResult(null); };

  return (
    <div className="max-w-lg mx-auto px-4 sm:px-6 py-8 sm:py-10">
      <div className="mb-6">
        <h1 className="text-xl font-semibold text-text flex items-center gap-2.5">
          <IconArrowsExchange size={20} className="text-primary-500" stroke={1.9} />
          Currency converter
        </h1>
        <p className="text-sm text-textMuted mt-1">Live rates for Kenya and East Africa.</p>
      </div>

      <form onSubmit={handleConvert} className="card-bezel p-5 space-y-4">
        <div>
          <label htmlFor="amount" className="label">Amount</label>
          <input
            id="amount"
            type="number"
            min="0"
            step="0.01"
            value={amount}
            onChange={(e) => setAmount(e.target.value)}
            className="input font-mono"
          />
        </div>

        <div className="flex items-end gap-2">
          <div className="flex-1">
            <label htmlFor="from" className="label">From</label>
            <select id="from" value={from} onChange={(e) => setFrom(e.target.value)} className="input">
              {CURRENCIES.map((c) => <option key={c} value={c}>{c}</option>)}
            </select>
          </div>

          <button
            type="button"
            onClick={swap}
            aria-label="Swap currencies"
            className="flex-none w-9 h-9 mb-0.5 rounded-full flex items-center justify-center text-primary-600 hover:bg-primary-50 transition-colors"
          >
            <IconArrowsExchange size={16} />
          </button>

          <div className="flex-1">
            <label htmlFor="to" className="label">To</label>
            <select id="to" value={to} onChange={(e) => setTo(e.target.value)} className="input">
              {CURRENCIES.map((c) => <option key={c} value={c}>{c}</option>)}
            </select>
          </div>
        </div>

        <button type="submit" disabled={loading} className="btn-primary w-full disabled:opacity-60">
          {loading ? <><IconLoader2 size={15} className="animate-spin" /> Converting…</> : 'Convert'}
        </button>
      </form>

      {result && (
        <div className="card-bezel p-5 mt-4">
          <p className="text-[13px] text-textMuted">
            {amount} {from} equals
          </p>
          <p className="text-2xl font-semibold text-text mt-1">
            {(result.to_amount ?? result.converted)?.toLocaleString(undefined, { maximumFractionDigits: 2 })} {to}
          </p>
          {result.rate && (
            <p className="text-[12.5px] text-textFaint mt-2">1 {from} = {result.rate} {to}</p>
          )}
        </div>
      )}
    </div>
  );
}
