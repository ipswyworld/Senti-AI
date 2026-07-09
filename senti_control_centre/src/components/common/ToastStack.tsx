import { useEffect } from 'react';
import { useNotificationStore, type Notification } from '../../stores/notificationStore';

// Mutation feedback previously only surfaced in the closed-by-default
// notification bell — a P2 finding from the design critique (a decision
// like an approval or rejection produced no visible confirmation unless
// the user happened to open the bell). This renders the same store's
// most recent entries as transient, self-dismissing toasts.
const AUTO_DISMISS_MS = 6000;

// Raw hex for the `${accent}NN` translucent-background trick below —
// alpha-suffix hex requires a literal hex string, not a CSS var(). Only
// the icon's glyph is text (see ACCENT_TEXT); a 13%-alpha tint doesn't
// need the same 4.5:1 contrast treatment as foreground text does.
const ACCENT_BG: Record<Notification['type'], string> = {
  success: '#00C896',
  error:   '#FF3858',
  warning: '#F5A000',
  info:    '#3B7FFF',
};

const ACCENT_TEXT: Record<Notification['type'], string> = {
  success: 'var(--accent-green-text)',
  error:   'var(--accent-red-text)',
  warning: 'var(--accent-amber-text)',
  info:    'var(--accent-blue-text)',
};

const GLYPH: Record<Notification['type'], string> = {
  success: '✓',
  error:   '✕',
  warning: '⚡',
  info:    'ⓘ',
};

function Toast({ n, onDismiss }: { n: Notification; onDismiss: (id: string) => void }) {
  useEffect(() => {
    const t = setTimeout(() => onDismiss(n.id), AUTO_DISMISS_MS);
    return () => clearTimeout(t);
  }, [n.id, onDismiss]);

  const accentBg = ACCENT_BG[n.type];
  const accentText = ACCENT_TEXT[n.type];

  return (
    <div
      role="status"
      aria-live="polite"
      style={{
        display: 'flex', alignItems: 'flex-start', gap: 10,
        width: 320, padding: '12px 14px',
        background: 'var(--bg-card)', border: '1px solid var(--border-color)',
        borderRadius: 8, boxSizing: 'border-box',
        animation: 'toast-in .2s ease-out',
      }}
    >
      <div style={{
        flexShrink: 0, width: 18, height: 18, borderRadius: '50%',
        display: 'flex', alignItems: 'center', justifyContent: 'center',
        background: `${accentBg}22`, color: accentText, fontSize: 10, fontWeight: 700,
      }}>
        {GLYPH[n.type]}
      </div>
      <div style={{ flex: 1, minWidth: 0 }}>
        <div style={{ fontSize: 11, fontWeight: 700, color: 'var(--text-primary)' }}>{n.title}</div>
        {n.message && (
          <div style={{ fontSize: 10, color: 'var(--text-secondary)', marginTop: 2, lineHeight: 1.5 }}>
            {n.message}
          </div>
        )}
      </div>
      <button
        className="ds-focus-ring"
        onClick={() => onDismiss(n.id)}
        aria-label="Dismiss notification"
        style={{
          flexShrink: 0, background: 'none', border: 'none', cursor: 'pointer',
          color: 'var(--text-muted)', fontSize: 12, padding: 2, lineHeight: 1,
        }}
      >
        ✕
      </button>
    </div>
  );
}

export function ToastStack() {
  const notifications = useNotificationStore(s => s.notifications);
  const remove = useNotificationStore(s => s.remove);

  const visible = notifications.slice(0, 4);
  if (visible.length === 0) return null;

  return (
    <div
      style={{
        position: 'fixed', bottom: 20, right: 20, zIndex: 600,
        display: 'flex', flexDirection: 'column-reverse', gap: 8,
        pointerEvents: 'none',
      }}
    >
      {visible.map(n => (
        <div key={n.id} style={{ pointerEvents: 'auto' }}>
          <Toast n={n} onDismiss={remove} />
        </div>
      ))}
    </div>
  );
}
