import React, { useEffect, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import {
  IconUserCircle,
  IconShieldCheck,
  IconClock,
  IconFingerprint,
  IconLogout,
  type Icon,
} from '@tabler/icons-react';
import { authMe, authLogout } from '../api';
import type { Me } from '../types';
import { useToast } from '../components/Toast';
import useStore from '../store/useStore';
import { formatDateFull } from '../lib/format';
import { errorMessage } from '../lib/errors';

interface RowProps { icon: Icon; label: string; value: React.ReactNode; mono?: boolean }

function Row({ icon: RowIcon, label, value, mono }: RowProps) {
  return (
    <div className="flex items-center justify-between gap-4 py-3 border-b border-primary-50 last:border-0">
      <span className="flex items-center gap-2.5 text-sm text-textMuted">
        <RowIcon size={16} stroke={1.8} className="text-primary-400" />
        {label}
      </span>
      <span className={`text-sm font-semibold text-text text-right ${mono ? 'font-mono' : ''}`}>{value}</span>
    </div>
  );
}

function formatExpiry(secs?: number | null) {
  if (secs === undefined || secs === null) return '—';
  if (secs <= 0) return 'Expired';
  const hours = Math.floor(secs / 3600);
  const mins = Math.floor((secs % 3600) / 60);
  if (hours > 0) return `${hours}h ${mins}m`;
  return `${mins}m`;
}

export default function Profile() {
  const navigate = useNavigate();
  const toast = useToast();
  const clearAuth = useStore((s) => s.clearAuth);
  const [me, setMe] = useState<Me | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;
    authMe()
      .then((data) => { if (!cancelled) setMe(data); })
      .catch((err) => { if (!cancelled) toast.error(errorMessage(err, 'Could not load your account.')); })
      .finally(() => { if (!cancelled) setLoading(false); });
    return () => { cancelled = true; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const handleLogout = async () => {
    await authLogout();
    clearAuth();
    navigate('/login', { replace: true });
  };

  return (
    <div className="max-w-2xl mx-auto px-4 sm:px-6 py-8 sm:py-10">
      <div className="flex items-center gap-4 mb-8">
        <span className="w-14 h-14 rounded-2xl bg-primary flex items-center justify-center text-onPrimary font-bold text-lg flex-none">
          {loading ? '' : (me?.name_display?.slice(0, 1).toUpperCase() || <IconUserCircle size={26} />)}
        </span>
        <div>
          <h1 className="text-xl font-extrabold text-text">
            {loading ? 'Loading…' : (me?.name_display || 'Your account')}
          </h1>
          <p className="text-sm text-textMuted mt-0.5">
            {loading ? '' : `Member since ${formatDateFull(me?.member_since) || 'recently'}`}
          </p>
        </div>
      </div>

      {loading ? (
        <div className="space-y-2">
          {[0, 1, 2].map((i) => (
            <div key={i} className="h-12 rounded-xl bg-primary-50 animate-pulse-soft" style={{ animationDelay: `${i * 100}ms` }} />
          ))}
        </div>
      ) : (
        <div className="card-bezel p-5">
          <Row icon={IconShieldCheck} label="Account tier" value={<span className="badge-teal capitalize">{me?.tier}</span>} />
          <Row icon={IconFingerprint} label="Account ID" value={me?.user_hash_prefix} mono />
          <Row icon={IconClock} label="Session expires in" value={formatExpiry(me?.expires_in_secs)} />
        </div>
      )}

      {!loading && !me?.name_display && (
        <p className="text-xs text-textMuted mt-3 px-1">
          No display name on file yet — this shows once you register with a name, or update it from your
          account settings.
        </p>
      )}

      <button
        type="button"
        onClick={handleLogout}
        className="w-full mt-6 inline-flex items-center justify-center gap-2 px-5 py-2.5 text-sm font-semibold rounded-full text-red-600 bg-red-50 hover:bg-red-100 transition-colors"
      >
        <IconLogout size={16} /> Sign out
      </button>
    </div>
  );
}
