import React, { useEffect, useRef, useState } from 'react';
import { IconBell, IconCheck } from '@tabler/icons-react';
import { listNotifications, unreadNotificationCount, markNotificationRead, markAllNotificationsRead, API_URL } from '../api';
import type { NotificationGroup } from '../types';
import { formatRelativeTime } from '../lib/format';

// Real notifications bell/inbox - wraps notification_center.rs's
// already-real list_grouped/unread_count/mark_read/mark_all_read
// endpoints (they were dispatched into by real backend events but had
// no personal-tier UI reading them until this).
//
// Real live push added on top of the original 60s poll: core/api/src/
// api/ws/hub.rs's user-scoped hub now pushes a "notification" event the
// moment notification_center::persist_notification writes one, over
// /api/v2/ws/user. The poll stays as a reconnect/resync safety net (also
// what runs if the socket never connects, e.g. behind a proxy that
// blocks WebSocket upgrades) rather than the only delivery path.
export default function NotificationBell() {
  const [open, setOpen] = useState(false);
  const [groups, setGroups] = useState<NotificationGroup[]>([]);
  const [unread, setUnread] = useState(0);
  const [loading, setLoading] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  // Mirrors `open` for the WS effect below, which only mounts once (empty
  // dep array, so it doesn't reconnect every time the dropdown opens/
  // closes) - a plain closure over `open` would otherwise always see the
  // initial `false`.
  const openRef = useRef(open);
  openRef.current = open;

  const refreshUnread = () => unreadNotificationCount().then((d) => setUnread(d.unread || 0)).catch(() => {});

  useEffect(() => {
    refreshUnread();
    const interval = setInterval(refreshUnread, 60_000);
    return () => clearInterval(interval);
  }, []);

  useEffect(() => {
    const token = localStorage.getItem('senti_token');
    if (!token) return undefined;

    const wsUrl = `${API_URL.replace(/^http/, 'ws')}/api/v2/ws/user?token=${encodeURIComponent(token)}`;
    let socket: WebSocket | undefined;
    let reconnectTimer: ReturnType<typeof setTimeout> | undefined;

    const connect = () => {
      const ws = new WebSocket(wsUrl);
      socket = ws;
      ws.onmessage = (e) => {
        try {
          const msg = JSON.parse(e.data);
          if (msg.event === 'notification') {
            refreshUnread();
            if (openRef.current) listNotifications().then((data) => setGroups(data || [])).catch(() => {});
          }
        } catch { /* ignore malformed frame */ }
      };
      ws.onclose = () => {
        // Real reconnect with a fixed backoff - the 60s poll above still
        // covers delivery in the meantime, this isn't the only path.
        reconnectTimer = setTimeout(connect, 10_000);
      };
      ws.onerror = () => ws.close();
    };
    connect();

    return () => {
      clearTimeout(reconnectTimer);
      socket?.close();
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    if (!open) return undefined;
    const onClick = (e: MouseEvent) => { if (ref.current && !ref.current.contains(e.target as Node)) setOpen(false); };
    document.addEventListener('mousedown', onClick);
    return () => document.removeEventListener('mousedown', onClick);
  }, [open]);

  const toggle = async () => {
    const next = !open;
    setOpen(next);
    if (next) {
      setLoading(true);
      try {
        const data = await listNotifications();
        setGroups(data || []);
      } catch { /* honest silent fail - bell just stays empty */ }
      finally { setLoading(false); }
    }
  };

  const handleMarkAll = async () => {
    try {
      await markAllNotificationsRead();
      setGroups((prev) => prev.map((g) => ({ ...g, all_read: true })));
      setUnread(0);
    } catch { /* no-op */ }
  };

  const handleGroupClick = async (group: NotificationGroup) => {
    if (group.all_read) return;
    try {
      await Promise.all(group.member_ids.map((id) => markNotificationRead(id)));
      setGroups((prev) => prev.map((g) => (g.group_key === group.group_key ? { ...g, all_read: true } : g)));
      setUnread((u) => Math.max(0, u - 1));
    } catch { /* no-op */ }
  };

  return (
    <div ref={ref} className="relative">
      <button
        type="button"
        onClick={toggle}
        aria-label={unread > 0 ? `Notifications, ${unread} unread` : 'Notifications'}
        aria-expanded={open}
        className="relative p-1.5 rounded-lg text-textMuted hover:text-text hover:bg-sidebar-hover transition-colors"
      >
        <IconBell size={16} stroke={1.9} />
        {unread > 0 && (
          <span className="absolute top-0.5 right-0.5 w-2 h-2 rounded-full bg-red-500 ring-2 ring-sidebar" />
        )}
      </button>

      {open && (
        <div className="absolute left-0 top-full mt-1.5 w-80 max-h-96 overflow-y-auto bg-white rounded-2xl border border-borderMuted shadow-elevated z-dropdown">
          <div className="flex items-center justify-between px-3.5 py-2.5 border-b border-primary-50 sticky top-0 bg-white">
            <span className="text-[13px] font-semibold text-text">Notifications</span>
            {unread > 0 && (
              <button type="button" onClick={handleMarkAll} className="text-[11.5px] font-medium text-primary hover:underline flex items-center gap-1">
                <IconCheck size={12} /> Mark all read
              </button>
            )}
          </div>

          {loading ? (
            <div className="p-4 space-y-2">
              {[0, 1, 2].map((i) => <div key={i} className="h-10 rounded-lg bg-primary-50 animate-pulse-soft" />)}
            </div>
          ) : groups.length === 0 ? (
            <p className="px-3.5 py-8 text-center text-[12.5px] text-textFaint">You're all caught up.</p>
          ) : (
            <div className="py-1">
              {groups.map((g) => (
                <button
                  key={g.group_key}
                  type="button"
                  onClick={() => handleGroupClick(g)}
                  className={`w-full text-left px-3.5 py-2.5 flex items-start gap-2.5 hover:bg-sidebar transition-colors ${!g.all_read ? 'bg-primary-50/40' : ''}`}
                >
                  <span className={`mt-1.5 w-1.5 h-1.5 rounded-full flex-none ${!g.all_read ? 'bg-primary' : 'bg-transparent'}`} />
                  <span className="flex-1 min-w-0">
                    <span className="flex items-center justify-between gap-2">
                      <span className="text-[13px] font-medium text-text truncate">{g.title}</span>
                      <span className="text-[10.5px] text-textFaint flex-none">{formatRelativeTime(g.latest_at)}</span>
                    </span>
                    <span className="block text-[12px] text-textMuted mt-0.5 line-clamp-2">{g.latest_body}</span>
                    {g.count > 1 && <span className="text-[10.5px] text-textFaint">{g.count} updates</span>}
                  </span>
                </button>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
