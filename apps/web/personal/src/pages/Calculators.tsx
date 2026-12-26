import React, { useRef, useState } from 'react';
import { IconCalculator, IconLoader2, IconPlayerStopFilled } from '@tabler/icons-react';
import { processPersonalQuery } from '../api';
import { useToast } from '../components/Toast';
import FeeResultCard from '../components/FeeResultCard';
import { errorMessage, isAbort } from '../lib/errors';

// Each calculator maps to a real fee/formulas/* implementation (verified:
// fee/formulas/taxation/{paye,vat,tot}.rs, fee/formulas/lending/emi.rs).
// Structured inputs get turned into a natural-language query and sent
// through the same real /api/v2/personal/process pipeline the chat
// surface uses - no separate backend logic, no duplicated math.
type Values = Record<string, string>;

interface Calculator {
  id: string;
  label: string;
  title: string;
  description: string;
  fields: { name: string; label: string; type: string; placeholder: string; min: number; step?: string }[];
  buildQuery: (values: Values) => string;
}

const CALCULATORS: Calculator[] = [
  {
    id: 'paye',
    label: 'PAYE',
    title: 'Pay As You Earn',
    description: 'Estimate your monthly income tax deductions',
    fields: [
      { name: 'salary', label: 'Gross monthly salary (KES)', type: 'number', placeholder: '80000', min: 0 },
    ],
    buildQuery: (v) => `Calculate my PAYE tax breakdown for a gross monthly salary of KES ${v.salary}, including NSSF, SHA, housing levy and take-home pay.`,
  },
  {
    id: 'emi',
    label: 'Loan / EMI',
    title: 'Loan repayment (EMI)',
    description: 'Monthly repayment for a fixed-rate loan',
    fields: [
      { name: 'principal', label: 'Loan amount (KES)', type: 'number', placeholder: '500000', min: 0 },
      { name: 'rate', label: 'Annual interest rate (%)', type: 'number', placeholder: '13.5', min: 0, step: '0.1' },
      { name: 'months', label: 'Term (months)', type: 'number', placeholder: '36', min: 1 },
    ],
    buildQuery: (v) => `Calculate the monthly EMI for a loan of KES ${v.principal} at ${v.rate}% annual interest over ${v.months} months, and show the total interest paid.`,
  },
  {
    id: 'vat',
    label: 'VAT',
    title: 'Value Added Tax',
    description: 'VAT-inclusive or exclusive breakdown',
    fields: [
      { name: 'amount', label: 'Amount (KES)', type: 'number', placeholder: '10000', min: 0 },
    ],
    buildQuery: (v) => `Break down the VAT on a purchase amount of KES ${v.amount} at the standard Kenyan VAT rate, showing the VAT amount and total.`,
  },
  {
    id: 'tot',
    label: 'Turnover Tax',
    title: 'Turnover Tax (TOT)',
    description: 'For small business/side-income turnover',
    fields: [
      { name: 'turnover', label: 'Monthly turnover (KES)', type: 'number', placeholder: '150000', min: 0 },
    ],
    buildQuery: (v) => `Calculate the Turnover Tax (TOT) due on a monthly business turnover of KES ${v.turnover}.`,
  },
];

export default function Calculators() {
  const toast = useToast();
  const [activeId, setActiveId] = useState(CALCULATORS[0].id);
  const [values, setValues] = useState<Values>({});
  const [result, setResult] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const abortRef = useRef<AbortController | null>(null);

  const active = CALCULATORS.find((c) => c.id === activeId) ?? CALCULATORS[0];

  const setField = (name: string, val: string) => setValues((prev) => ({ ...prev, [name]: val }));

  const switchCalculator = (id: string) => {
    setActiveId(id);
    setValues({});
    setResult(null);
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    const missing = active.fields.some((f) => values[f.name] === undefined || values[f.name] === '');
    if (missing) {
      toast.error('Fill in every field to run this calculation.');
      return;
    }

    setLoading(true);
    setResult(null);
    const controller = new AbortController();
    abortRef.current = controller;

    try {
      const query = active.buildQuery(values);
      const response = await processPersonalQuery(query, null, { signal: controller.signal });
      setResult(response.response);
    } catch (err) {
      if (!isAbort(err)) {
        toast.error(errorMessage(err, 'Could not run that calculation.'));
      }
    } finally {
      setLoading(false);
      abortRef.current = null;
    }
  };

  return (
    <div className="max-w-3xl mx-auto px-4 sm:px-6 py-8 sm:py-10">
      <div className="mb-6">
        <h1 className="text-2xl font-semibold text-text flex items-center gap-2.5">
          <IconCalculator size={22} className="text-primary" stroke={1.9} />
          Calculators
        </h1>
        <p className="text-sm text-textMuted mt-1">Structured, Kenya-specific finance calculations.</p>
      </div>

      <div className="flex gap-2 mb-6 overflow-x-auto scrollbar-hidden pb-1" role="tablist" aria-label="Calculator type">
        {CALCULATORS.map((c) => (
          <button
            key={c.id}
            type="button"
            role="tab"
            aria-selected={activeId === c.id}
            onClick={() => switchCalculator(c.id)}
            className={`flex-none px-4 py-2 rounded-full text-sm font-medium transition-colors ${
              activeId === c.id ? 'bg-primary text-onPrimary shadow-card' : 'bg-white text-textMuted border border-borderMuted hover:text-text'
            }`}
          >
            {c.label}
          </button>
        ))}
      </div>

      <div className="grid md:grid-cols-2 gap-5">
        <form onSubmit={handleSubmit} className="card-bezel p-5 space-y-4">
          <div>
            <h2 className="text-sm font-semibold text-text">{active.title}</h2>
            <p className="text-xs text-textMuted mt-0.5">{active.description}</p>
          </div>

          {active.fields.map((f) => (
            <div key={f.name}>
              <label htmlFor={f.name} className="label">{f.label}</label>
              <input
                id={f.name}
                name={f.name}
                type={f.type}
                min={f.min}
                step={f.step}
                placeholder={f.placeholder}
                value={values[f.name] ?? ''}
                onChange={(e) => setField(f.name, e.target.value)}
                required
                className="input font-mono"
              />
            </div>
          ))}

          {loading ? (
            <button
              type="button"
              onClick={() => abortRef.current?.abort()}
              className="w-full inline-flex items-center justify-center gap-2 px-5 py-2.5 text-sm font-semibold rounded-full bg-red-50 text-red-600 hover:bg-red-100 transition-colors"
            >
              <IconPlayerStopFilled size={15} /> Stop
            </button>
          ) : (
            <button type="submit" className="btn-primary w-full">
              Calculate
            </button>
          )}
        </form>

        <div className="card-bezel p-5 flex flex-col">
          <h2 className="text-sm font-semibold text-text mb-3">Result</h2>
          {loading ? (
            <div className="flex-1 flex flex-col items-center justify-center gap-2 text-textMuted">
              <IconLoader2 size={20} className="animate-spin text-primary-400" />
              <p className="text-xs">Working it out…</p>
            </div>
          ) : result ? (
            <FeeResultCard text={result} bare />
          ) : (
            <div className="flex-1 flex items-center justify-center text-center px-4">
              <p className="text-xs text-textMuted">Fill in the form and run a calculation to see the breakdown here.</p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
