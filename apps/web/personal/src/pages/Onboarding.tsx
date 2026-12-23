import React, { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { IconArrowRight, IconArrowLeft, IconLoader2, IconCheck } from '@tabler/icons-react';
import { updateMemory } from '../api';
import { useToast } from '../components/Toast';
import { errorMessage } from '../lib/errors';

// Real 3-step flow shown once right after signup. Every field here maps
// 1:1 to PersonalizationSection.tsx's form and writes through the same
// real updateMemory() -> /api/v2/me/memory endpoint, which
// core/src/brain/pipeline.rs actually reads before every AI response
// (memory::manager::load() -> read_profile(user_hash)) - so this isn't
// a cosmetic welcome screen, it's the fastest way to make the AI's very
// first real answer already personalized.

const LANGUAGE_OPTIONS = [
  { value: 'en', label: 'English' },
  { value: 'sw', label: 'Kiswahili' },
];

const RISK_OPTIONS = [
  { value: 'conservative', label: 'Conservative', desc: 'Prefer safety over growth' },
  { value: 'moderate', label: 'Moderate', desc: 'Balance of both' },
  { value: 'aggressive', label: 'Aggressive', desc: 'Comfortable with volatility for growth' },
];

const TOTAL_STEPS = 3;

export default function Onboarding() {
  const navigate = useNavigate();
  const toast = useToast();
  const [step, setStep] = useState(1);
  const [saving, setSaving] = useState(false);
  const [form, setForm] = useState({
    language_preference: 'en',
    risk_tolerance: '',
    primary_goal: '',
    employment_type: '',
    monthly_income_kes: '',
  });

  const setField = (name: keyof typeof form, value: string) => setForm((prev) => ({ ...prev, [name]: value }));

  const finish = async () => {
    setSaving(true);
    try {
      await updateMemory({
        language_preference: form.language_preference || undefined,
        risk_tolerance: form.risk_tolerance || undefined,
        primary_goal: form.primary_goal.trim() || undefined,
        employment_type: form.employment_type.trim() || undefined,
        monthly_income_kes: form.monthly_income_kes === '' ? undefined : Number(form.monthly_income_kes),
      });
      toast.success("You're all set.");
    } catch (err) {
      // Non-fatal - onboarding is a nicety, not a gate. Let the user in
      // either way rather than trapping them on a broken step.
      toast.error(errorMessage(err, "Couldn't save your preferences, but you're good to go."));
    } finally {
      setSaving(false);
      navigate('/', { replace: true });
    }
  };

  const skip = () => navigate('/', { replace: true });

  const next = () => (step < TOTAL_STEPS ? setStep(step + 1) : finish());
  const back = () => setStep((s) => Math.max(1, s - 1));

  return (
    <div className="min-h-dvh flex items-center justify-center px-4 bg-background">
      <div className="w-full max-w-[420px]">
        <div className="flex items-center justify-center gap-1.5 mb-8">
          {Array.from({ length: TOTAL_STEPS }, (_, i) => (
            <span
              key={i}
              className={`h-1.5 rounded-full transition-all ${
                i + 1 === step ? 'w-6 bg-primary' : i + 1 < step ? 'w-1.5 bg-primary/50' : 'w-1.5 bg-sidebar-hover'
              }`}
            />
          ))}
        </div>

        <div className="card-bezel p-7">
          {step === 1 && (
            <div className="animate-fade-in">
              <h1 className="text-xl font-semibold text-text mb-1">Welcome to Senti</h1>
              <p className="text-sm text-textMuted mb-6">Let's set a few preferences so your answers feel right from the start.</p>

              <label htmlFor="language" className="label">Preferred language</label>
              <div className="grid grid-cols-2 gap-2">
                {LANGUAGE_OPTIONS.map((o) => (
                  <button
                    key={o.value}
                    type="button"
                    onClick={() => setField('language_preference', o.value)}
                    className={`px-4 py-3 rounded-xl text-sm font-medium border transition-colors ${
                      form.language_preference === o.value
                        ? 'border-primary bg-primary/10 text-primary'
                        : 'border-borderMuted text-textMuted hover:bg-sidebar'
                    }`}
                  >
                    {o.label}
                  </button>
                ))}
              </div>
            </div>
          )}

          {step === 2 && (
            <div className="animate-fade-in">
              <h1 className="text-xl font-semibold text-text mb-1">Your money goals</h1>
              <p className="text-sm text-textMuted mb-6">This helps Senti weigh advice the way you would.</p>

              <label htmlFor="goal" className="label">Primary financial goal</label>
              <input
                id="goal"
                type="text"
                className="input mb-5"
                placeholder="e.g. Build a 3-month emergency fund"
                value={form.primary_goal}
                onChange={(e) => setField('primary_goal', e.target.value)}
              />

              <label className="label">Risk tolerance</label>
              <div className="space-y-2">
                {RISK_OPTIONS.map((o) => (
                  <button
                    key={o.value}
                    type="button"
                    onClick={() => setField('risk_tolerance', o.value)}
                    className={`w-full flex items-center justify-between gap-3 px-4 py-3 rounded-xl text-left border transition-colors ${
                      form.risk_tolerance === o.value
                        ? 'border-primary bg-primary/10'
                        : 'border-borderMuted hover:bg-sidebar'
                    }`}
                  >
                    <div>
                      <p className="text-sm font-medium text-text">{o.label}</p>
                      <p className="text-xs text-textMuted mt-0.5">{o.desc}</p>
                    </div>
                    {form.risk_tolerance === o.value && (
                      <span className="flex-none w-5 h-5 rounded-full bg-primary text-onPrimary flex items-center justify-center">
                        <IconCheck size={13} stroke={2.5} />
                      </span>
                    )}
                  </button>
                ))}
              </div>
            </div>
          )}

          {step === 3 && (
            <div className="animate-fade-in">
              <h1 className="text-xl font-semibold text-text mb-1">A bit about your income</h1>
              <p className="text-sm text-textMuted mb-6">Optional, but it sharpens calculations like PAYE and budgeting advice.</p>

              <label htmlFor="employment" className="label">Employment type</label>
              <input
                id="employment"
                type="text"
                className="input mb-5"
                placeholder="e.g. Salaried, self-employed, business owner"
                value={form.employment_type}
                onChange={(e) => setField('employment_type', e.target.value)}
              />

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
          )}

          <div className="flex items-center justify-between mt-7">
            {step > 1 ? (
              <button type="button" onClick={back} className="btn-ghost">
                <IconArrowLeft size={16} /> Back
              </button>
            ) : (
              <button type="button" onClick={skip} className="btn-ghost">Skip for now</button>
            )}

            <button type="button" onClick={next} disabled={saving} className="btn-primary disabled:opacity-60">
              {saving ? (
                <><IconLoader2 size={16} className="animate-spin" /> Finishing…</>
              ) : step < TOTAL_STEPS ? (
                <>Continue <IconArrowRight size={16} /></>
              ) : (
                <>Finish <IconCheck size={16} /></>
              )}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
