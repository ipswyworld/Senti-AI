// senti_control_centre/src/pages/Security.tsx
//
// #222: staff self-service session/device management + passkey
// enrollment. Real endpoints only (core/api/src/auth/staff.rs, routed
// under /api/v2/admin/staff/* so require_staff_middleware gates them),
// mirroring apps/web/personal/src/pages/settings/SecuritySection.jsx's
// exact @simplewebauthn/browser flow — the same real WebAuthn RP config
// (state.webauthn) is reused server-side, not a second one.

import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { startRegistration, browserSupportsWebAuthn } from '@simplewebauthn/browser';
import { adminApi } from '../lib/api';
import { PageHeader, Btn } from '../components/common/PageHeader';
import { ConfirmDialog } from '../components/common/ConfirmDialog';
import { useNotificationStore } from '../stores/notificationStore';

function formatRelative(iso?: string | null) {
  if (!iso) return 'never';
  const diffMs = Date.now() - new Date(iso).getTime();
  const mins = Math.floor(diffMs / 60000);
  if (mins < 1) return 'just now';
  if (mins < 60) return `${mins}m ago`;
  const hours = Math.floor(mins / 60);
  if (hours < 24) return `${hours}h ago`;
  const days = Math.floor(hours / 24);
  return `${days}d ago`;
}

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

function PasskeysCard() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);
  const supported = browserSupportsWebAuthn();
  const [enrolling, setEnrolling] = useState(false);

  const { data: passkeys, isLoading } = useQuery<any[]>({
    queryKey: ['staff-passkeys'],
    queryFn: () => adminApi.staffPasskeys(),
  });

  const deleteMut = useMutation({
    mutationFn: (createdAtIso: string) => adminApi.deleteStaffPasskey(createdAtIso),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Passkey removed', message: '' });
      qc.invalidateQueries({ queryKey: ['staff-passkeys'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Could not remove passkey', message: e.message }),
  });

  const handleEnroll = async () => {
    setEnrolling(true);
    try {
      const challenge = await adminApi.staffPasskeyRegisterStart();
      const regData = await startRegistration({ optionsJSON: challenge.publicKey });
      await adminApi.staffPasskeyRegisterComplete(regData, deviceLabel(navigator.userAgent));
      addNotif({ type: 'success', title: 'Passkey added', message: '' });
      qc.invalidateQueries({ queryKey: ['staff-passkeys'] });
    } catch (err: any) {
      if (err?.name === 'NotAllowedError') {
        addNotif({ type: 'warning', title: 'Cancelled', message: 'No passkey was added.' });
      } else {
        addNotif({ type: 'error', title: 'Could not add passkey', message: err.message || String(err) });
      }
    } finally {
      setEnrolling(false);
    }
  };

  return (
    <div className="card">
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: 14 }}>
        <div>
          <div style={{ fontSize: 13, fontWeight: 700, color: 'var(--text-primary)' }}>Passkeys</div>
          <div style={{ fontSize: 11, color: 'var(--text-muted)', marginTop: 2 }}>
            Sign in to Control Centre without a password, using this device's built-in authenticator.
          </div>
        </div>
        {supported && (
          <Btn size="sm" onClick={handleEnroll} disabled={enrolling}>
            {enrolling ? 'Waiting for device…' : '+ Add passkey'}
          </Btn>
        )}
      </div>

      {!supported ? (
        <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>This browser doesn't support passkeys.</div>
      ) : isLoading ? (
        <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>Loading…</div>
      ) : !passkeys || passkeys.length === 0 ? (
        <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>No passkeys registered yet.</div>
      ) : (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
          {passkeys.map((p: any) => (
            <div key={p.created_at} style={{
              display: 'flex', alignItems: 'center', justifyContent: 'space-between',
              padding: '8px 10px', border: '1px solid var(--border-color)', borderRadius: 8,
            }}>
              <div>
                <div style={{ fontSize: 12, fontWeight: 600, color: 'var(--text-primary)' }}>
                  {p.device_name || 'Passkey'}
                </div>
                <div style={{ fontSize: 10, color: 'var(--text-muted)' }}>
                  Added {formatRelative(p.created_at)}
                  {p.last_used_at ? ` · Last used ${formatRelative(p.last_used_at)}` : ''}
                </div>
              </div>
              <button
                onClick={() => deleteMut.mutate(p.created_at)}
                disabled={deleteMut.isPending}
                style={{ background: 'none', border: 'none', color: 'var(--accent-red-text)', cursor: 'pointer', fontSize: 11, fontWeight: 600 }}
              >
                Remove
              </button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

function SessionsCard() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);
  const [confirmId, setConfirmId] = useState<string | null>(null);

  const { data: sessions, isLoading } = useQuery<any[]>({
    queryKey: ['staff-sessions'],
    queryFn: () => adminApi.staffSessions(),
    refetchInterval: 30_000,
  });

  const revokeMut = useMutation({
    mutationFn: (sessionId: string) => adminApi.revokeStaffSession(sessionId),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Session signed out', message: '' });
      qc.invalidateQueries({ queryKey: ['staff-sessions'] });
      setConfirmId(null);
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Could not sign out session', message: e.message }),
  });

  return (
    <div className="card">
      <div style={{ fontSize: 13, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 2 }}>Active sessions</div>
      <div style={{ fontSize: 11, color: 'var(--text-muted)', marginBottom: 14 }}>
        Devices currently signed in to your Control Centre account.
      </div>

      {isLoading ? (
        <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>Loading…</div>
      ) : !sessions || sessions.length === 0 ? (
        <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>No active sessions found.</div>
      ) : (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
          {sessions.map((s: any) => (
            <div key={s.session_id} style={{
              display: 'flex', alignItems: 'center', justifyContent: 'space-between',
              padding: '8px 10px', border: '1px solid var(--border-color)', borderRadius: 8,
            }}>
              <div>
                <div style={{ fontSize: 12, fontWeight: 600, color: 'var(--text-primary)', display: 'flex', alignItems: 'center', gap: 6 }}>
                  {deviceLabel(s.login_user_agent)}
                  {s.is_current && (
                    <span style={{
                      fontSize: 9, fontWeight: 700, padding: '1px 6px', borderRadius: 8,
                      background: 'rgba(0,200,150,.15)', color: '#00C896',
                    }}>This device</span>
                  )}
                </div>
                <div style={{ fontSize: 10, color: 'var(--text-muted)', fontFamily: 'monospace' }}>
                  {s.login_ip || 'Unknown IP'} · Active {formatRelative(s.last_active_at || s.created_at)}
                </div>
              </div>
              {!s.is_current && (
                <button
                  onClick={() => setConfirmId(s.session_id)}
                  style={{ background: 'none', border: 'none', color: 'var(--accent-red-text)', cursor: 'pointer', fontSize: 11, fontWeight: 600 }}
                >
                  Sign out
                </button>
              )}
            </div>
          ))}
        </div>
      )}

      <ConfirmDialog
        open={!!confirmId}
        title="Sign out session"
        message="This device will be signed out immediately and will need to log in again."
        variant="warning"
        confirmLabel="Sign out"
        onConfirm={() => confirmId && revokeMut.mutate(confirmId)}
        onCancel={() => setConfirmId(null)}
      />
    </div>
  );
}

export default function Security() {
  return (
    <>
      <PageHeader title="Security" subtitle="Passkeys and devices signed in to your Control Centre account." />
      <PasskeysCard />
      <SessionsCard />
    </>
  );
}
