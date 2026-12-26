import React, { useEffect, useState } from 'react';
import { getNotificationPrefs, setNotificationPref } from '../../api';
import type { NotificationPref } from '../../types';
import { useToast } from '../../components/Toast';
import { errorMessage } from '../../lib/errors';

const LABELS: Record<string, { title: string; desc: string }> = {
  'push:budget_alert':     { title: 'Budget alerts',     desc: 'When spending nears a category limit' },
  'push:goal_milestone':   { title: 'Goal milestones',   desc: 'When a savings goal hits a milestone' },
  'push:security_alert':   { title: 'Security alerts',   desc: 'New sign-ins and account changes' },
  'email:weekly_summary':  { title: 'Weekly summary',    desc: 'A recap of your spending, by email' },
  'email:security_alert':  { title: 'Security alerts (email)', desc: 'New sign-ins and account changes, by email' },
};

// By key, not identity: a toggle replaces the row's object, so a failed save could never find it to undo.
const samePref = (a: NotificationPref, b: NotificationPref) =>
  a.channel_type === b.channel_type && a.event_type === b.event_type;

function Toggle({ checked, onChange, disabled }: { checked: boolean; onChange: (next: boolean) => void; disabled?: boolean }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      onClick={() => onChange(!checked)}
      disabled={disabled}
      className={`relative w-10 h-6 rounded-full transition-colors flex-none disabled:opacity-50 ${checked ? 'bg-primary' : 'bg-sidebar-hover'}`}
    >
      <span
        className="absolute top-0.5 left-0.5 w-5 h-5 rounded-full bg-white shadow-sm transition-transform"
        style={{ transform: checked ? 'translateX(16px)' : 'translateX(0)' }}
      />
    </button>
  );
}

export default function NotificationsSection() {
  const toast = useToast();
  const [prefs, setPrefs] = useState<NotificationPref[]>([]);
  const [loading, setLoading] = useState(true);
  const [savingKey, setSavingKey] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    getNotificationPrefs()
      .then((data) => { if (!cancelled) setPrefs(data); })
      .catch((err) => { if (!cancelled) toast.error(errorMessage(err, 'Could not load notification settings.')); })
      .finally(() => { if (!cancelled) setLoading(false); });
    return () => { cancelled = true; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const handleToggle = async (pref: NotificationPref, enabled: boolean) => {
    const key = `${pref.channel_type}:${pref.event_type}`;
    setSavingKey(key);
    setPrefs((prev) => prev.map((p) => (samePref(p, pref) ? { ...p, enabled } : p)));
    try {
      await setNotificationPref(pref.channel_type, pref.event_type, enabled);
    } catch (err) {
      toast.error(errorMessage(err, 'Could not save that preference.'));
      setPrefs((prev) => prev.map((p) => (samePref(p, pref) ? { ...p, enabled: !enabled } : p)));
    } finally {
      setSavingKey(null);
    }
  };

  const pushPrefs = prefs.filter((p) => p.channel_type === 'push');
  const emailPrefs = prefs.filter((p) => p.channel_type === 'email');

  const renderGroup = (title: string, items: NotificationPref[]) => (
    <div className="mb-6 last:mb-0">
      <p className="sidebar-section-label !px-0 !pt-0">{title}</p>
      <div className="card-bezel divide-y divide-borderMuted">
        {items.map((pref) => {
          const key = `${pref.channel_type}:${pref.event_type}`;
          const meta = LABELS[key] || { title: pref.event_type, desc: '' };
          return (
            <div key={key} className="flex items-center justify-between gap-4 p-3.5">
              <div className="min-w-0">
                <p className="text-sm font-medium text-text">{meta.title}</p>
                {meta.desc && <p className="text-xs text-textMuted mt-0.5">{meta.desc}</p>}
              </div>
              <Toggle checked={pref.enabled} onChange={(v) => handleToggle(pref, v)} disabled={savingKey === key} />
            </div>
          );
        })}
      </div>
    </div>
  );

  return (
    <div className="max-w-lg">
      <h2 className="text-base font-semibold text-text mb-1">Notifications</h2>
      <p className="text-sm text-textMuted mb-5">Choose what Senti lets you know about, and how.</p>

      {loading ? (
        <div className="space-y-2">
          {[0, 1, 2].map((i) => (
            <div key={i} className="h-14 rounded-xl bg-sidebar animate-pulse-soft" style={{ animationDelay: `${i * 80}ms` }} />
          ))}
        </div>
      ) : (
        <>
          {pushPrefs.length > 0 && renderGroup('Push', pushPrefs)}
          {emailPrefs.length > 0 && renderGroup('Email', emailPrefs)}
        </>
      )}
    </div>
  );
}
