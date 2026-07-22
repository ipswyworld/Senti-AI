// senti_control_centre/src/components/AttentionStrip.tsx
//
// #217: persistent "needs attention" strip, visible from every page via
// WorkstationLayout. Deliberately client-side composition of existing
// real endpoints (no new backend aggregation endpoint per the plan):
//   - GET /api/v2/my-day (core/api/src/api/my_day.rs) already computes
//     approvals_count + unread_announcements per-user, cached once/day
//     in daily_briefings.
//   - GET /api/v2/admin/incidents?status=open,acknowledged,investigating
//     (core/api/src/api/admin.rs::list_incidents) returns a real `total`.
//   - GET /api/v2/admin/review?status=pending (core/api/src/enterprise/
//     review_queue.rs::list_review_queue, same real endpoint ReviewQueue.tsx
//     already uses) returns a plain array — there's no COUNT(*)/total field
//     on that handler, so the array length (capped at the real `limit` we
//     pass) is used as the depth count, same approximation ReviewQueue.tsx
//     itself lives with today.
// Dismissible per session only (sessionStorage, not localStorage) - a
// dismissed strip should come back next login, not disappear forever.

import { useMemo, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { api, adminApi } from '../lib/api';
import { useAuthStore } from '../stores/authStore';

const DISMISS_KEY = 'senti_attention_strip_dismissed';

export function AttentionStrip() {
  const navigate = useNavigate();
  const user = useAuthStore(s => s.user);
  const [dismissed, setDismissed] = useState(() => sessionStorage.getItem(DISMISS_KEY) === '1');

  const { data: myDay } = useQuery<any>({
    queryKey: ['my-day', user?.user_id],
    queryFn: () => api.get('/api/v2/my-day', { user_id: user?.user_id }),
    enabled: !!user?.user_id,
    refetchInterval: 60_000,
  });

  const { data: incidents } = useQuery<any>({
    queryKey: ['incidents', 'attention-strip'],
    queryFn: () => adminApi.incidents({ status: 'open,acknowledged,investigating', limit: 1 }),
    refetchInterval: 60_000,
  });

  const { data: reviewQueue } = useQuery<any>({
    queryKey: ['review-queue', 'attention-strip'],
    queryFn: () => adminApi.reviewQueue({ status: 'pending', limit: 50 }),
    refetchInterval: 60_000,
  });

  const segments = useMemo(() => {
    const list: { key: string; label: string; count: number; to: string }[] = [
      { key: 'approvals',     label: 'pending approval',         count: myDay?.approvals ?? 0,             to: '/platform/approvals' },
      { key: 'incidents',     label: 'unresolved incident',      count: incidents?.total ?? 0,             to: '/operations/incidents' },
      { key: 'announcements', label: 'unread announcement',      count: myDay?.unread_announcements ?? 0,  to: '/operations/announcements' },
      { key: 'review',        label: 'item in review queue',     count: Array.isArray(reviewQueue) ? reviewQueue.length : 0, to: '/security/review-queue' },
    ];
    return list.filter(s => s.count > 0);
  }, [myDay, incidents, reviewQueue]);

  if (dismissed || segments.length === 0) return null;

  const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? '' : 's'}`;

  return (
    <div
      style={{
        display: 'flex',
        alignItems: 'center',
        gap: 14,
        padding: '6px 16px',
        background: 'rgba(245,160,0,.08)',
        borderBottom: '1px solid rgba(245,160,0,.25)',
        flexShrink: 0,
      }}
    >
      <span style={{ fontSize: 11, color: 'var(--accent-amber-text)', flexShrink: 0 }}>⚠ Needs attention</span>
      <div style={{ display: 'flex', alignItems: 'center', gap: 8, flex: 1, flexWrap: 'wrap' }}>
        {segments.map((s, i) => (
          <span key={s.key} style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
            {i > 0 && <span style={{ color: 'var(--text-muted)', fontSize: 10 }}>·</span>}
            <button
              onClick={() => navigate(s.to)}
              style={{
                background: 'none',
                border: 'none',
                cursor: 'pointer',
                fontSize: 11,
                fontWeight: 600,
                color: 'var(--text-secondary)',
                padding: 0,
                textDecoration: 'underline',
                textUnderlineOffset: 2,
              }}
            >
              {plural(s.count, s.label)}
            </button>
          </span>
        ))}
      </div>
      <button
        onClick={() => { sessionStorage.setItem(DISMISS_KEY, '1'); setDismissed(true); }}
        aria-label="Dismiss"
        style={{ background: 'none', border: 'none', color: 'var(--text-muted)', cursor: 'pointer', fontSize: 12, flexShrink: 0 }}
      >
        ✕
      </button>
    </div>
  );
}

export default AttentionStrip;
