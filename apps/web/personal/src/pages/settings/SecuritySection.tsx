import React, { useEffect, useState } from 'react';
import { IconDeviceDesktop, IconShieldCheck, IconFingerprint, IconLoader2, IconTrash, IconPlus } from '@tabler/icons-react';
import { startRegistration, browserSupportsWebAuthn } from '@simplewebauthn/browser';
import {
  listMySessions, revokeMySession,
  listMyPasskeys, deleteMyPasskey, passkeyRegisterStart, passkeyRegisterComplete,
} from '../../api';
import type { Passkey, Session } from '../../types';
import { useToast } from '../../components/Toast';
import { formatRelativeTime } from '../../lib/format';
import useStore from '../../store/useStore';
import { errorMessage, errorName } from '../../lib/errors';

function deviceLabel(userAgent?: string | null) {
  if (!userAgent) return 'Unknown device';
  if (/iphone/i.test(userAgent)) return 'iPhone';
  if (/android/i.test(userAgent)) return 'Android device';
  if (/ipad/i.test(userAgent)) return 'iPad';
  if (/windows/i.test(userAgent)) return 'Windows';
  if (/macintosh|mac os/i.test(userAgent)) return 'Mac';
  if (/linux/i.test(userAgent)) return 'Linux';
  return 'Unknown device';
}

// Real WebAuthn enrollment - core/api/src/auth/passkeys.rs (webauthn_rs)
// already handled login-via-passkey; this is the browser-side piece that
// never existed. passkey_register_start/complete are keyed by phone (the
// same identifier used everywhere else in this app, not a session
// concept), so enrollment re-confirms the phone number rather than
// silently trusting the current JWT - consistent with how Register.tsx
// already establishes identity. On success the endpoint returns a fresh
// JWT for the same account, which we store to keep the session valid.
function PasskeySection() {
  const toast = useToast();
  const userName = useStore((s) => s.user?.name);
  const [passkeys, setPasskeys] = useState<Passkey[]>([]);
  const [loading, setLoading] = useState(true);
  const [adding, setAdding] = useState(false);
  const [showForm, setShowForm] = useState(false);
  const [phone, setPhone] = useState('');
  const [removingKey, setRemovingKey] = useState<string | null>(null);
  const supported = browserSupportsWebAuthn();

  const load = () => {
    setLoading(true);
    return listMyPasskeys()
      .then(setPasskeys)
      .catch((err) => toast.error(errorMessage(err, 'Could not load your passkeys.')))
      .finally(() => setLoading(false));
  };

  useEffect(() => { load(); }, []); // eslint-disable-line react-hooks/exhaustive-deps

  const handleAdd = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!phone.trim()) return;
    setAdding(true);
    try {
      const challenge = await passkeyRegisterStart(phone.trim(), userName || 'Senti User');
      const regData = await startRegistration({ optionsJSON: challenge.publicKey });
      const auth = await passkeyRegisterComplete(phone.trim(), regData);
      if (auth?.token) localStorage.setItem('senti_token', auth.token);
      toast.success('Passkey added.');
      setShowForm(false);
      setPhone('');
      load();
    } catch (err) {
      if (errorName(err) === 'NotAllowedError') {
        toast.error('Cancelled — no passkey was added.');
      } else {
        toast.error(errorMessage(err, 'Could not add a passkey.'));
      }
    } finally {
      setAdding(false);
    }
  };

  const handleRemove = async (createdAtIso: string) => {
    setRemovingKey(createdAtIso);
    try {
      await deleteMyPasskey(createdAtIso);
      setPasskeys((prev) => prev.filter((p) => p.created_at !== createdAtIso));
      toast.success('Passkey removed.');
    } catch (err) {
      toast.error(errorMessage(err, 'Could not remove that passkey.'));
    } finally {
      setRemovingKey(null);
    }
  };

  return (
    <div className="mb-6">
      <p className="sidebar-section-label !px-0 !pt-0">Passkeys</p>

      {!supported ? (
        <p className="text-sm text-textMuted">This browser doesn't support passkeys.</p>
      ) : (
        <>
          {loading ? (
            <div className="h-14 rounded-xl bg-sidebar animate-pulse-soft mb-2" />
          ) : (
            passkeys.length > 0 && (
              <div className="space-y-2 mb-3">
                {passkeys.map((p) => (
                  <div key={p.created_at} className="card-bezel p-3.5 flex items-center gap-3">
                    <span className="w-9 h-9 rounded-lg bg-sidebar flex items-center justify-center text-textMuted flex-none">
                      <IconFingerprint size={17} stroke={1.9} />
                    </span>
                    <div className="flex-1 min-w-0">
                      <p className="text-sm font-medium text-text">{p.device_name || 'Passkey'}</p>
                      <p className="text-xs text-textMuted truncate">
                        Added {formatRelativeTime(p.created_at)}
                        {p.last_used_at ? ` · Last used ${formatRelativeTime(p.last_used_at)}` : ''}
                      </p>
                    </div>
                    <button
                      type="button"
                      onClick={() => handleRemove(p.created_at)}
                      disabled={removingKey === p.created_at}
                      aria-label="Remove passkey"
                      className="text-textFaint hover:text-red-600 flex-none disabled:opacity-50 p-1"
                    >
                      {removingKey === p.created_at ? <IconLoader2 size={15} className="animate-spin" /> : <IconTrash size={15} />}
                    </button>
                  </div>
                ))}
              </div>
            )
          )}

          {showForm ? (
            <form onSubmit={handleAdd} className="card-bezel p-3.5 space-y-3">
              <div>
                <label htmlFor="passkey-phone" className="label">Confirm your phone number</label>
                <input
                  id="passkey-phone"
                  type="tel"
                  inputMode="tel"
                  autoComplete="tel"
                  placeholder="0712 345 678"
                  value={phone}
                  onChange={(e) => setPhone(e.target.value)}
                  className="input font-mono"
                  autoFocus
                />
              </div>
              <div className="flex items-center gap-2">
                <button type="submit" disabled={adding} className="btn-primary !py-1.5 !px-3 text-xs disabled:opacity-60">
                  {adding ? <><IconLoader2 size={14} className="animate-spin" /> Waiting for device…</> : 'Continue'}
                </button>
                <button type="button" onClick={() => setShowForm(false)} className="btn-ghost !py-1.5 !px-3 text-xs">Cancel</button>
              </div>
            </form>
          ) : (
            <button type="button" onClick={() => setShowForm(true)} className="btn-secondary !py-1.5 !px-3 text-xs">
              <IconPlus size={14} /> Add a passkey
            </button>
          )}
        </>
      )}
    </div>
  );
}

export default function SecuritySection() {
  const toast = useToast();
  const [sessions, setSessions] = useState<Session[]>([]);
  const [loading, setLoading] = useState(true);
  const [revokingId, setRevokingId] = useState<string | null>(null);

  const load = () => {
    setLoading(true);
    return listMySessions()
      .then(setSessions)
      .catch((err) => toast.error(errorMessage(err, 'Could not load your sessions.')))
      .finally(() => setLoading(false));
  };

  useEffect(() => { load(); }, []); // eslint-disable-line react-hooks/exhaustive-deps

  const handleRevoke = async (sessionId: string) => {
    setRevokingId(sessionId);
    try {
      await revokeMySession(sessionId);
      setSessions((prev) => prev.filter((s) => s.session_id !== sessionId));
      toast.success('Session signed out.');
    } catch (err) {
      toast.error(errorMessage(err, 'Could not sign out that session.'));
    } finally {
      setRevokingId(null);
    }
  };

  return (
    <div className="max-w-lg">
      <h2 className="text-base font-semibold text-text mb-1">Security</h2>
      <p className="text-sm text-textMuted mb-5">Passkeys and devices signed in to your account.</p>

      <PasskeySection />

      <p className="sidebar-section-label !px-0 !pt-0">Active sessions</p>
      {loading ? (
        <div className="space-y-2">
          {[0, 1].map((i) => (
            <div key={i} className="h-16 rounded-xl bg-sidebar animate-pulse-soft" style={{ animationDelay: `${i * 80}ms` }} />
          ))}
        </div>
      ) : sessions.length === 0 ? (
        <p className="text-sm text-textMuted">No active sessions found.</p>
      ) : (
        <div className="space-y-2">
          {sessions.map((s) => (
            <div key={s.session_id} className="card-bezel p-3.5 flex items-center gap-3">
              <span className="w-9 h-9 rounded-lg bg-sidebar flex items-center justify-center text-textMuted flex-none">
                <IconDeviceDesktop size={17} stroke={1.9} />
              </span>
              <div className="flex-1 min-w-0">
                <p className="text-sm font-medium text-text flex items-center gap-1.5">
                  {deviceLabel(s.login_user_agent)}
                  {s.is_current && (
                    <span className="badge-teal !py-0 gap-1"><IconShieldCheck size={10} /> This device</span>
                  )}
                </p>
                <p className="text-xs text-textMuted truncate">
                  {s.login_ip || 'Unknown IP'} · Active {formatRelativeTime(s.last_active_at || s.created_at)}
                </p>
              </div>
              {!s.is_current && (
                <button
                  type="button"
                  onClick={() => handleRevoke(s.session_id)}
                  disabled={revokingId === s.session_id}
                  className="text-xs font-semibold text-red-600 hover:text-red-700 flex-none disabled:opacity-50"
                >
                  {revokingId === s.session_id ? 'Signing out…' : 'Sign out'}
                </button>
              )}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
