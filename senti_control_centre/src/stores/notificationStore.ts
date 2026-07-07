// frontend/apps/superadmin/src/stores/notificationStore.ts

import { create } from 'zustand';

export interface Notification {
  id:      string;
  type:    'info' | 'success' | 'warning' | 'error';
  title:   string;
  message: string;
  ts:      number;
}

interface NotificationStore {
  notifications: Notification[];
  unread:        number;
  add:    (n: Omit<Notification, 'id' | 'ts'>) => void;
  remove: (id: string) => void;
  clearAll: () => void;
  markRead: () => void;
}

export const useNotificationStore = create<NotificationStore>((set) => ({
  notifications: [],
  unread:        0,
  add: (n) => set((s) => ({
    notifications: [{ ...n, id: crypto.randomUUID(), ts: Date.now() }, ...s.notifications.slice(0, 49)],
    unread: s.unread + 1,
  })),
  remove: (id) => set((s) => ({ notifications: s.notifications.filter(n => n.id !== id) })),
  clearAll: () => set({ notifications: [], unread: 0 }),
  markRead: () => set({ unread: 0 }),
}));
