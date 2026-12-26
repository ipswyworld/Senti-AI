import React, { useEffect, useState } from 'react';
import { IconBrain, IconTrash } from '@tabler/icons-react';
import { getMemory, clearMemory } from '../../api';
import type { Memory, MemoryFields } from '../../types';
import { useToast } from '../../components/Toast';
import { formatDateFull } from '../../lib/format';
import { errorMessage } from '../../lib/errors';

const FIELD_LABELS: Record<keyof MemoryFields, string> = {
  language_preference: 'Preferred language',
  risk_tolerance: 'Risk tolerance',
  primary_goal: 'Primary goal',
  employment_type: 'Employment type',
  monthly_income_kes: 'Monthly income (KES)',
};

function formatFactValue(value: unknown) {
  if (value === null || value === undefined) return '—';
  if (typeof value === 'object') return JSON.stringify(value);
  return String(value);
}

export default function MemorySection() {
  const toast = useToast();
  const [memory, setMemory] = useState<Memory | null>(null);
  const [loading, setLoading] = useState(true);
  const [clearing, setClearing] = useState(false);
  const [confirmingClear, setConfirmingClear] = useState(false);

  const load = () => {
    setLoading(true);
    return getMemory()
      .then(setMemory)
      .catch((err) => toast.error(errorMessage(err, 'Could not load memory.')))
      .finally(() => setLoading(false));
  };

  useEffect(() => { load(); }, []); // eslint-disable-line react-hooks/exhaustive-deps

  const namedFacts = memory
    ? (Object.keys(FIELD_LABELS) as (keyof MemoryFields)[])
      .map((key) => ({ key, value: memory[key] }))
      .filter(({ value }) => value !== null && value !== undefined && value !== '')
    : [];
  const domainFacts = memory?.domain_facts ? Object.entries(memory.domain_facts) : [];
  const hasAnything = namedFacts.length > 0 || domainFacts.length > 0;

  const handleClear = async () => {
    setClearing(true);
    try {
      await clearMemory();
      toast.success('Memory cleared.');
      setConfirmingClear(false);
      await load();
    } catch (err) {
      toast.error(errorMessage(err, 'Could not clear memory.'));
    } finally {
      setClearing(false);
    }
  };

  return (
    <div className="max-w-lg">
      <h2 className="text-base font-semibold text-text mb-1">Memory</h2>
      <p className="text-sm text-textMuted mb-5">
        What Senti has learned about you from your conversations, used to give more relevant answers over time.
      </p>

      {loading ? (
        <div className="space-y-2">
          {[0, 1, 2].map((i) => (
            <div key={i} className="h-11 rounded-lg bg-sidebar animate-pulse-soft" style={{ animationDelay: `${i * 80}ms` }} />
          ))}
        </div>
      ) : !hasAnything ? (
        <div className="card-bezel p-6 text-center">
          <IconBrain size={22} className="mx-auto text-primary-300 mb-2" stroke={1.7} />
          <p className="text-sm text-textMuted">Senti hasn't learned anything about you yet — it builds this up as you chat.</p>
        </div>
      ) : (
        <>
          <div className="card-bezel p-4 mb-4">
            {namedFacts.map(({ key, value }) => (
              <div key={key} className="flex items-center justify-between gap-4 py-2.5 border-b border-borderMuted last:border-0">
                <span className="text-sm text-textMuted">{FIELD_LABELS[key]}</span>
                <span className="text-sm font-medium text-text text-right">{formatFactValue(value)}</span>
              </div>
            ))}
            {domainFacts.map(([key, value]) => (
              <div key={key} className="flex items-center justify-between gap-4 py-2.5 border-b border-borderMuted last:border-0">
                <span className="text-sm text-textMuted capitalize">{key.replace(/_/g, ' ')}</span>
                <span className="text-sm font-medium text-text text-right truncate max-w-[60%]">{formatFactValue(value)}</span>
              </div>
            ))}
          </div>
          {memory?.updated_at && (
            <p className="text-xs text-textFaint mb-5">Last updated {formatDateFull(memory.updated_at)}</p>
          )}
        </>
      )}

      <div className="pt-4 border-t border-borderMuted mt-2">
        <p className="text-sm font-medium text-text mb-1">Clear memory</p>
        <p className="text-xs text-textMuted mb-3">Removes everything Senti has learned about you. This can't be undone.</p>
        {confirmingClear ? (
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={handleClear}
              disabled={clearing}
              className="inline-flex items-center gap-2 px-4 py-2 text-sm font-semibold rounded-full text-white bg-red-600 hover:bg-red-700 transition-colors disabled:opacity-60"
            >
              <IconTrash size={15} /> {clearing ? 'Clearing…' : 'Confirm clear'}
            </button>
            <button type="button" onClick={() => setConfirmingClear(false)} className="btn-ghost">Cancel</button>
          </div>
        ) : (
          <button
            type="button"
            onClick={() => setConfirmingClear(true)}
            disabled={!hasAnything}
            className="inline-flex items-center gap-2 px-4 py-2 text-sm font-semibold rounded-full text-red-600 bg-red-50 hover:bg-red-100 transition-colors disabled:opacity-40 disabled:pointer-events-none"
          >
            <IconTrash size={15} /> Clear memory
          </button>
        )}
      </div>
    </div>
  );
}
