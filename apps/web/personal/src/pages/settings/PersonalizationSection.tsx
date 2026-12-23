import React, { useEffect, useState } from 'react';
import { getMemory, updateMemory } from '../../api';
import { useToast } from '../../components/Toast';
import { errorMessage } from '../../lib/errors';

const RISK_OPTIONS = [
  { value: 'conservative', label: 'Conservative' },
  { value: 'moderate',     label: 'Moderate' },
  { value: 'aggressive',   label: 'Aggressive' },
];

const LANGUAGE_OPTIONS = [
  { value: 'en', label: 'English' },
  { value: 'sw', label: 'Kiswahili' },
];

export default function PersonalizationSection() {
  const toast = useToast();
  const [form, setForm] = useState({
    language_preference: '',
    risk_tolerance: '',
    primary_goal: '',
    employment_type: '',
    monthly_income_kes: '',
  });
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    let cancelled = false;
    getMemory()
      .then((data) => {
        if (cancelled) return;
        setForm({
          language_preference: data.language_preference || '',
          risk_tolerance: data.risk_tolerance || '',
          primary_goal: data.primary_goal || '',
          employment_type: data.employment_type || '',
          monthly_income_kes: String(data.monthly_income_kes ?? ''),
        });
      })
      .catch((err) => { if (!cancelled) toast.error(errorMessage(err, 'Could not load your preferences.')); })
      .finally(() => { if (!cancelled) setLoading(false); });
    return () => { cancelled = true; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const setField = (name: keyof typeof form, value: string) => setForm((prev) => ({ ...prev, [name]: value }));

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    setSaving(true);
    try {
      await updateMemory({
        language_preference: form.language_preference || undefined,
        risk_tolerance: form.risk_tolerance || undefined,
        primary_goal: form.primary_goal || undefined,
        employment_type: form.employment_type || undefined,
        monthly_income_kes: form.monthly_income_kes === '' ? undefined : Number(form.monthly_income_kes),
      });
      toast.success('Preferences saved.');
    } catch (err) {
      toast.error(errorMessage(err, 'Could not save your preferences.'));
    } finally {
      setSaving(false);
    }
  };

  if (loading) {
    return (
      <div className="max-w-lg space-y-3">
        {[0, 1, 2, 3].map((i) => (
          <div key={i} className="h-11 rounded-lg bg-sidebar animate-pulse-soft" style={{ animationDelay: `${i * 80}ms` }} />
        ))}
      </div>
    );
  }

  return (
    <div className="max-w-lg">
      <h2 className="text-base font-semibold text-text mb-1">Personalization</h2>
      <p className="text-sm text-textMuted mb-5">
        How Senti tailors its answers to you — these feed the same profile the AI reads before responding.
      </p>

      <form onSubmit={handleSave} className="space-y-4">
        <div>
          <label htmlFor="language" className="label">Preferred language</label>
          <select id="language" className="input" value={form.language_preference} onChange={(e) => setField('language_preference', e.target.value)}>
            <option value="">Not set</option>
            {LANGUAGE_OPTIONS.map((o) => <option key={o.value} value={o.value}>{o.label}</option>)}
          </select>
        </div>

        <div>
          <label htmlFor="risk" className="label">Risk tolerance</label>
          <select id="risk" className="input" value={form.risk_tolerance} onChange={(e) => setField('risk_tolerance', e.target.value)}>
            <option value="">Not set</option>
            {RISK_OPTIONS.map((o) => <option key={o.value} value={o.value}>{o.label}</option>)}
          </select>
        </div>

        <div>
          <label htmlFor="goal" className="label">Primary financial goal</label>
          <input
            id="goal"
            type="text"
            className="input"
            placeholder="e.g. Build a 3-month emergency fund"
            value={form.primary_goal}
            onChange={(e) => setField('primary_goal', e.target.value)}
          />
        </div>

        <div>
          <label htmlFor="employment" className="label">Employment type</label>
          <input
            id="employment"
            type="text"
            className="input"
            placeholder="e.g. Salaried, self-employed, business owner"
            value={form.employment_type}
            onChange={(e) => setField('employment_type', e.target.value)}
          />
        </div>

        <div>
          <label htmlFor="income" className="label">Monthly income (KES)</label>
          <input
            id="income"
            type="number"
            min="0"
            className="input font-mono"
            placeholder="80000"
            value={form.monthly_income_kes}
            onChange={(e) => setField('monthly_income_kes', e.target.value)}
          />
        </div>

        <button type="submit" disabled={saving} className="btn-primary disabled:opacity-60">
          {saving ? 'Saving…' : 'Save changes'}
        </button>
      </form>
    </div>
  );
}
