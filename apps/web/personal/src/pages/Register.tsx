import React, { useState } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import { IconArrowRight, IconLoader2 } from '@tabler/icons-react';
import { authRegister, authLogin } from '../api';
import SignupProof from '../components/SignupProof';
import { useToast } from '../components/Toast';
import useStore from '../store/useStore';
import { errorMessage } from '../lib/errors';

const PHONE_PATTERN = /^(?:\+254|0)[17]\d{8}$/;

interface FieldErrors { name?: string; phone?: string }

export default function Register() {
  const navigate = useNavigate();
  const toast = useToast();
  const loginSucceeded = useStore((s) => s.loginSucceeded);

  const [name, setName] = useState('');
  const [phone, setPhone] = useState('');
  const [website, setWebsite] = useState('');
  const [humanToken, setHumanToken] = useState('');
  const [submitting, setSubmitting] = useState(false);
  const [errors, setErrors] = useState<FieldErrors>({});

  const validate = () => {
    const next: FieldErrors = {};
    if (!name.trim()) next.name = 'Tell us what to call you';
    if (!PHONE_PATTERN.test(phone.trim())) next.phone = 'Enter a valid Kenyan number, e.g. 0712345678';
    setErrors(next);
    return Object.keys(next).length === 0;
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!validate()) return;
    setSubmitting(true);
    try {
      await authRegister(phone.trim(), name.trim(), { website: website || undefined, turnstile_token: humanToken || undefined });
      // Real, immediate sign-in after registration - no reason to make
      // the user re-type their number on a second screen.
      const data = await authLogin(phone.trim());
      localStorage.setItem('senti_token', data.token);
      loginSucceeded();
      toast.success(`Welcome, ${name.trim().split(' ')[0]}.`);
      // Send new accounts through the real onboarding flow first (sets
      // language/goal/risk preferences the AI pipeline actually reads)
      // rather than dropping them straight onto an empty dashboard.
      navigate('/onboarding', { replace: true });
    } catch (err) {
      toast.error(errorMessage(err, 'Registration failed, please try again.'));
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="min-h-dvh flex items-center justify-center px-4 bg-background">
      <div className="w-full max-w-[400px]">
        <div className="text-center mb-8">
          <span className="inline-flex w-12 h-12 rounded-2xl bg-primary items-center justify-center text-onPrimary font-bold text-lg shadow-elevated mb-4">S</span>
          <h1 className="text-2xl font-semibold text-text">Create your account</h1>
          <p className="text-sm text-textMuted mt-1.5">Join Senti Personal — free to start</p>
        </div>

        <form onSubmit={handleSubmit} className="card-bezel p-7 space-y-5" noValidate>
          <div>
            <label htmlFor="name" className="label">Full name</label>
            <input
              id="name"
              name="name"
              type="text"
              autoComplete="name"
              placeholder="Wanjiru Kamau"
              value={name}
              onChange={(e) => { setName(e.target.value); if (errors.name) setErrors((p) => ({ ...p, name: undefined })); }}
              aria-invalid={Boolean(errors.name)}
              className="input"
            />
            {errors.name && <p role="alert" className="text-xs text-red-600 mt-1.5">{errors.name}</p>}
          </div>

          <div>
            <label htmlFor="phone" className="label">Phone number</label>
            <input
              id="phone"
              name="phone"
              type="tel"
              inputMode="tel"
              autoComplete="tel"
              placeholder="0712 345 678"
              value={phone}
              onChange={(e) => { setPhone(e.target.value); if (errors.phone) setErrors((p) => ({ ...p, phone: undefined })); }}
              aria-invalid={Boolean(errors.phone)}
              className="input font-mono"
            />
            {errors.phone && <p role="alert" className="text-xs text-red-600 mt-1.5">{errors.phone}</p>}
          </div>

          <SignupProof website={website} onWebsite={setWebsite} onToken={setHumanToken} />

          <button type="submit" disabled={submitting} className="btn-primary w-full disabled:opacity-60 disabled:pointer-events-none">
            {submitting ? (
              <><IconLoader2 size={16} className="animate-spin" /> Creating account…</>
            ) : (
              <>Create account <IconArrowRight size={16} /></>
            )}
          </button>
        </form>

        <p className="text-center mt-6 text-sm text-textMuted">
          Already have an account? <Link to="/login" className="text-primary font-semibold hover:underline">Sign in</Link>
        </p>
      </div>
    </div>
  );
}
