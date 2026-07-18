import { create } from 'zustand';

// Real auth-derived state only. The previous version of this store
// defaulted isAuthenticated to `true` and shipped a hardcoded fake user
// (name/email/phone) that was never replaced by real data - meaning the
// app would render as "logged in" as a fake person before any real
// request ever ran. Fixed: default to signed-out, populate from the
// real /api/v2/auth/me response once fetched (see AuthGate.jsx).

const hasToken = () => Boolean(localStorage.getItem('senti_token'));

const initialsFrom = (name) => {
  if (!name) return null;
  const parts = name.trim().split(/\s+/).filter(Boolean);
  if (parts.length === 0) return null;
  return (parts[0][0] + (parts[1]?.[0] || '')).toUpperCase();
};

const useStore = create((set) => ({
  // Auth state - real, derived from localStorage token presence at boot,
  // then reconciled against a real /api/v2/auth/me call by AuthGate.
  isAuthenticated: hasToken(),
  authChecked: false,
  user: null, // { name, tier, memberSince, initials } once /me resolves

  setAuth: (meResponse) => set({
    isAuthenticated: true,
    authChecked: true,
    user: {
      name: meResponse?.name_display || null,
      tier: meResponse?.tier || 'personal',
      memberSince: meResponse?.member_since || null,
      initials: initialsFrom(meResponse?.name_display) || 'ME',
    },
  }),

  markAuthChecked: () => set({ authChecked: true }),

  // Called right after a successful login/register once a token is
  // stored - flips isAuthenticated on and forces AuthGate to re-verify
  // it against the real /me endpoint (authChecked: false) rather than
  // trusting the token blindly.
  loginSucceeded: () => set({ isAuthenticated: true, authChecked: false }),

  clearAuth: () => {
    localStorage.removeItem('senti_token');
    set({ isAuthenticated: false, authChecked: true, user: null });
  },
}));

export default useStore;
