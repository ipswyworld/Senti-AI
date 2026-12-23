import React, { useState } from 'react';
import { Link, useLocation, useNavigate } from 'react-router-dom';
import { IconArrowRight, IconLoader2 } from '@tabler/icons-react';
import { authLogin } from '../api';
import { useToast } from '../components/Toast';
import useStore from '../store/useStore';
import { errorMessage, errorStatus } from '../lib/errors';

const PHONE_PATTERN = /^(?:\+254|0)[17]\d{8}$/;

export default function Login() {
  const navigate = useNavigate();
  const location = useLocation();
  const toast = useToast();
  const loginSucceeded = useStore((s) => s.loginSucceeded);

  const [phone, setPhone] = useState('');
  const [submitting, setSubmitting] = useState(false);
  const [fieldError, setFieldError] = useState('');

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = phone.trim();
    if (!PHONE_PATTERN.test(trimmed)) {
      setFieldError('Enter a valid Kenyan number, e.g. 0712345678');
      return;
    }
    setFieldError('');
    setSubmitting(true);
    try {
      const data = await authLogin(trimmed);
      localStorage.setItem('senti_token', data.token);
      loginSucceeded(); // AuthGate will re-verify via /me on next mount
      const dest = location.state?.from?.pathname || '/';
      navigate(dest, { replace: true });
    } catch (err) {
      toast.error([401, 404].includes(Number(errorStatus(err)))
        ? "We couldn't find that account. Register if you're new."
        : errorMessage(err, 'Sign in failed, please try again.'));
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="min-h-dvh flex items-center justify-center px-4 bg-background">
      <div className="w-full max-w-[400px]">
        <div className="text-center mb-8">
          <span className="inline-flex w-12 h-12 rounded-2xl bg-primary items-center justify-center text-onPrimary font-bold text-lg shadow-elevated mb-4">S</span>
          <h1 className="text-2xl font-semibold text-text">Senti Personal</h1>
          <p className="text-sm text-textMuted mt-1.5">Kenya's personal finance AI companion</p>
        </div>

        <form onSubmit={handleSubmit} className="card-bezel p-7 space-y-5" noValidate>
          <div>
            <label htmlFor="phone" className="label">Phone number</label>
            <input
              id="phone"
              name="phone"
              type="tel"
              inputMode="tel"
              autoComplete="tel"
              required
              placeholder="0712 345 678"
              value={phone}
              onChange={(e) => { setPhone(e.target.value); if (fieldError) setFieldError(''); }}
              aria-invalid={Boolean(fieldError)}
              aria-describedby={fieldError ? 'phone-error' : undefined}
              className="input font-mono"
            />
            {fieldError && (
              <p id="phone-error" role="alert" className="text-xs text-red-600 mt-1.5">{fieldError}</p>
            )}
          </div>

          <button type="submit" disabled={submitting} className="btn-primary w-full disabled:opacity-60 disabled:pointer-events-none">
            {submitting ? (
              <><IconLoader2 size={16} className="animate-spin" /> Signing in…</>
            ) : (
              <>Continue <IconArrowRight size={16} /></>
            )}
          </button>
        </form>

        <p className="text-center mt-6 text-sm text-textMuted">
          New to Senti? <Link to="/register" className="text-primary font-semibold hover:underline">Create an account</Link>
        </p>
      </div>
    </div>
  );
}
