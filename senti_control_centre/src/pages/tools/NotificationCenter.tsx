// senti_control_centre/src/pages/tools/NotificationCenter.tsx
//
// Open Items #2: Notification Center with AI-based alert grouping — the
// real, persistent, cross-session history complementing the existing
// ephemeral WebSocket toast stream in WorkstationLayout.tsx's bell
// (stores/notificationStore.ts, which only ever holds the current
// browser session's last 50 pushes and forgets everything on refresh).
// Backed by core/api/src/notification_center.rs's real grouped read
// endpoint over notification_log.

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { api } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { Badge } from '../../components/common/DataTable';

interface NotificationGroup {
  group_key:          string;
  notification_type:  string;
  title:              string;
  latest_body:        string;
  count:              number;
  max_priority:       string;
  latest_at:          string;
  all_read:           boolean;
  member_ids:         string[];
}

const PRIORITY_VARIANT: Record<string, string> = { Critical: 'critical', High: 'high', Normal: 'medium', Low: 'low' };

export default function NotificationCenter() {
  const qc = useQueryClient();

  const { data: groups, isLoading } = useQuery<NotificationGroup[]>({
    queryKey: ['notification-center'],
    queryFn: () => api.get<NotificationGroup[]>('/api/v2/notification-center', { window_minutes: 60 }),
    refetchInterval: 30_000,
  });

  const markAllRead = useMutation({
    mutationFn: () => api.post('/api/v2/notification-center/read-all'),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['notification-center'] }),
  });

  const markOneRead = useMutation({
    mutationFn: (id: string) => api.post(`/api/v2/notification-center/${id}/read`),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['notification-center'] }),
  });

  return (
    <>
      <PageHeader
        title="Notification Center"
        subtitle="Persistent, grouped alert history — similar alerts within a rolling window collapse into one entry"
        actions={
          <button
            onClick={() => markAllRead.mutate()}
            style={{ fontSize: 10, fontWeight: 700, padding: '6px 12px', borderRadius: 6, cursor: 'pointer', border: '1px solid var(--border-color)', background: 'var(--bg-card)', color: 'var(--text-secondary)' }}
          >
            Mark all read
          </button>
        }
      />

      {isLoading && <div style={{ fontSize: 12, color: 'var(--text-muted)' }}>Loading...</div>}
      {!isLoading && (!groups || groups.length === 0) && (
        <div style={{ padding: 40, textAlign: 'center', color: 'var(--text-muted)', fontSize: 12 }}>No notifications.</div>
      )}

      <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
        {groups?.map((g: NotificationGroup) => (
          <div key={g.group_key + g.latest_at}
            style={{
              display: 'flex', alignItems: 'flex-start', gap: 12, padding: '12px 14px', borderRadius: 10,
              background: g.all_read ? 'var(--bg-card)' : 'var(--bg-active)',
              border: '1px solid var(--border-color)',
            }}>
            <Badge variant={PRIORITY_VARIANT[g.max_priority] || 'gray'}>{g.max_priority}</Badge>
            <div style={{ flex: 1, minWidth: 0 }}>
              <div style={{ fontSize: 12, fontWeight: 700, color: 'var(--text-primary)' }}>
                {g.title}
                {g.count > 1 && (
                  <span style={{ marginLeft: 6, fontSize: 9, fontWeight: 700, color: 'var(--accent-blue-text)' }}>
                    ×{g.count} similar
                  </span>
                )}
              </div>
              <div style={{ fontSize: 11, color: 'var(--text-muted)', marginTop: 2 }}>{g.latest_body}</div>
              <div style={{ fontSize: 9, color: 'var(--text-muted)', marginTop: 4, fontFamily: 'monospace' }}>
                {new Date(g.latest_at).toLocaleString()}
              </div>
            </div>
            {!g.all_read && (
              <button
                onClick={() => g.member_ids.forEach((id: string) => markOneRead.mutate(id))}
                style={{ fontSize: 9, fontWeight: 700, padding: '4px 8px', borderRadius: 5, cursor: 'pointer', border: 'none', background: '#3B7FFF', color: 'var(--ink-on-accent)' }}
              >
                Mark read
              </button>
            )}
          </div>
        ))}
      </div>
    </>
  );
}
