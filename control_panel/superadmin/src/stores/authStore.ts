// frontend/apps/superadmin/src/stores/authStore.ts

import { create } from 'zustand';
import { persist } from 'zustand/middleware';
import type { AuthUser } from '../types';

interface AuthStore {
  user:    AuthUser | null;
  token:   string | null;
  loading: boolean;
  setAuth:  (user: AuthUser, token: string) => void;
  logout:   () => void;
  setLoading:(v: boolean) => void;
}

export const useAuthStore = create<AuthStore>()(
  persist(
    (set) => ({
      user:    null,
      token:   null,
      loading: false,
      setAuth: (user, token) => set({ user, token, loading: false }),
      logout:  () => {
        set({ user: null, token: null });
        window.location.href = '/login';
      },
      setLoading: (loading) => set({ loading }),
    }),
    { name: 'senti-admin-auth', partialize: (s) => ({ token: s.token, user: s.user }) },
  ),
);
