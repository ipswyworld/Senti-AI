import { beforeEach, describe, expect, it, vi } from 'vitest';
import { useAuthStore } from './authStore';
import { useNotificationStore } from './notificationStore';

const user = { user_id: 'u1', employee_id: 'E1', work_email: 'a@senti.ai', display_name: 'A', role: 'cto', roles: ['cto'], mfa_enabled: false, last_login_at: null };

describe('authStore', () => {
  beforeEach(() => {
    useAuthStore.setState({ user: null, token: null, loading: true });
  });

  it('setAuth stores user + token and clears loading', () => {
    useAuthStore.getState().setAuth(user, 'jwt');
    expect(useAuthStore.getState()).toMatchObject({ token: 'jwt', loading: false, user: { user_id: 'u1' } });
  });

  it('persists only the token and user (never the loading flag or actions) under senti-admin-auth', () => {
    useAuthStore.getState().setAuth(user, 'jwt');
    const saved = JSON.parse(localStorage.getItem('senti-admin-auth') || '{}');
    expect(Object.keys(saved.state).sort()).toEqual(['token', 'user']);
    expect(saved.state.token).toBe('jwt');
  });

  it('logout clears the session and sends the browser to /login', () => {
    const loc = { href: 'http://localhost/dashboard' };
    vi.stubGlobal('location', loc);
    useAuthStore.getState().setAuth(user, 'jwt');
    useAuthStore.getState().logout();
    expect(useAuthStore.getState()).toMatchObject({ token: null, user: null });
    expect(loc.href).toBe('/login');
  });
});

describe('notificationStore', () => {
  beforeEach(() => useNotificationStore.getState().clearAll());

  it('add prepends, stamps id/ts and counts unread', () => {
    const { add } = useNotificationStore.getState();
    add({ type: 'info', title: 'one', message: 'm' });
    add({ type: 'error', title: 'two', message: 'm' });
    const s = useNotificationStore.getState();
    expect(s.notifications.map((n) => n.title)).toEqual(['two', 'one']);
    expect(s.unread).toBe(2);
    expect(s.notifications[0].id).toBeTruthy();
    expect(s.notifications[0].id).not.toBe(s.notifications[1].id);
  });

  it('keeps at most 50 notifications', () => {
    for (let i = 0; i < 60; i++) useNotificationStore.getState().add({ type: 'info', title: `n${i}`, message: '' });
    const s = useNotificationStore.getState();
    expect(s.notifications).toHaveLength(50);
    expect(s.notifications[0].title).toBe('n59');
  });

  it('remove / markRead / clearAll', () => {
    const { add } = useNotificationStore.getState();
    add({ type: 'info', title: 'a', message: '' });
    add({ type: 'info', title: 'b', message: '' });
    const id = useNotificationStore.getState().notifications[0].id;
    useNotificationStore.getState().remove(id);
    expect(useNotificationStore.getState().notifications.map((n) => n.title)).toEqual(['a']);
    useNotificationStore.getState().markRead();
    expect(useNotificationStore.getState().unread).toBe(0);
    useNotificationStore.getState().clearAll();
    expect(useNotificationStore.getState().notifications).toEqual([]);
  });
});
