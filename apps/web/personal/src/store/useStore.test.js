import { beforeEach, describe, expect, it } from 'vitest';
import useStore from './useStore.js';

beforeEach(() => {
  useStore.setState({ isAuthenticated: false, authChecked: false, user: null });
});

describe('auth store', () => {
  it('starts signed out with no fabricated user', () => {
    const s = useStore.getState();
    expect(s.user).toBeNull();
    expect(s.isAuthenticated).toBe(false);
  });

  it('setAuth derives the user from the /me response only', () => {
    useStore.getState().setAuth({ name_display: 'Wanjiru Kamau', tier: 'personal', member_since: '2025-01-01' });
    const { user, isAuthenticated, authChecked } = useStore.getState();
    expect(isAuthenticated).toBe(true);
    expect(authChecked).toBe(true);
    expect(user).toMatchObject({ name: 'Wanjiru Kamau', initials: 'WK', memberSince: '2025-01-01' });
  });

  it('falls back to "ME" initials and the personal tier when /me has no name', () => {
    useStore.getState().setAuth({});
    expect(useStore.getState().user).toMatchObject({ name: null, initials: 'ME', tier: 'personal' });
  });

  it('single-word names still produce initials', () => {
    useStore.getState().setAuth({ name_display: 'amina' });
    expect(useStore.getState().user.initials).toBe('A');
  });

  it('loginSucceeded forces AuthGate to re-verify against /me', () => {
    useStore.getState().loginSucceeded();
    expect(useStore.getState()).toMatchObject({ isAuthenticated: true, authChecked: false });
  });

  it('clearAuth removes the token and the user', () => {
    localStorage.setItem('senti_token', 't');
    useStore.getState().setAuth({ name_display: 'A B' });
    useStore.getState().clearAuth();
    expect(localStorage.getItem('senti_token')).toBeNull();
    expect(useStore.getState()).toMatchObject({ isAuthenticated: false, user: null, authChecked: true });
  });
});
