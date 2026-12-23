import React, { useEffect, useState } from 'react';
import { authMe } from '../../api';
import type { Me } from '../../types';
import { useToast } from '../../components/Toast';
import { formatDateFull } from '../../lib/format';
import { errorMessage } from '../../lib/errors';

function Row({ label, value, mono }: { label: string; value: React.ReactNode; mono?: boolean }) {
  return (
    <div className="flex items-center justify-between gap-4 py-3.5 border-b border-borderMuted last:border-0">
      <span className="text-sm text-textMuted">{label}</span>
      <span className={`text-sm font-medium text-text text-right ${mono ? 'font-mono' : ''}`}>{value}</span>
    </div>
  );
}

export default function ProfileSection() {
  const toast = useToast();
  const [me, setMe] = useState<Me | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;
    authMe()
      .then((data) => { if (!cancelled) setMe(data); })
      .catch((err) => { if (!cancelled) toast.error(errorMessage(err, 'Could not load your profile.')); })
      .finally(() => { if (!cancelled) setLoading(false); });
    return () => { cancelled = true; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return (
    <div className="max-w-lg">
      <h2 className="text-base font-semibold text-text mb-1">Profile</h2>
      <p className="text-sm text-textMuted mb-5">Your account details, as Senti has them.</p>

      {loading ? (
        <div className="space-y-2">
          {[0, 1, 2].map((i) => (
            <div key={i} className="h-11 rounded-lg bg-sidebar animate-pulse-soft" style={{ animationDelay: `${i * 80}ms` }} />
          ))}
        </div>
      ) : (
        <div className="flex items-center gap-3.5 mb-5">
          <span className="w-14 h-14 rounded-full bg-primary flex items-center justify-center text-onPrimary font-semibold text-lg flex-none">
            {me?.name_display?.slice(0, 1).toUpperCase() || '?'}
          </span>
          <div className="min-w-0">
            <p className="text-sm font-semibold text-text truncate">{me?.name_display || 'No name on file'}</p>
            <p className="text-xs text-textMuted">Member since {formatDateFull(me?.member_since) || 'recently'}</p>
          </div>
        </div>
      )}

      {!loading && (
        <div>
          <Row label="Account tier" value={<span className="badge-teal capitalize">{me?.tier}</span>} />
          <Row label="Account ID" value={me?.user_hash_prefix} mono />
          <Row label="Session expires in" value={
            me?.expires_in_secs ? `${Math.floor(me.expires_in_secs / 3600)}h ${Math.floor((me.expires_in_secs % 3600) / 60)}m` : '—'
          } />
        </div>
      )}
    </div>
  );
}
