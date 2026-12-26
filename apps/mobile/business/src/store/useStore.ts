// apps/mobile/business/src/store/useStore.ts
//
// Real gap closed (task #248). Previously: signIn(email, company)
// silently ignored both arguments and hardcoded "Acacia Technologies" /
// "John Barasa" (confirmed - `_email: string, _company: string` in the
// original signature, both prefixed with underscore meaning "known
// unused"); approvals came from a static mockData array with fake
// approve/reject that just flipped a local status flag. Rewritten to
// call the real business-tier auth (email-only, no password - see
// core/api/src/api/handlers/auth.rs), real approvals.rs endpoints, and
// real workspace capacity/Madeni totals for the dashboard.

import { create } from 'zustand';
import * as api from '../lib/api';
import { queueSale as queueSaleOffline } from '../lib/offlineQueue';
import { clearSavedReads, DAY_MS, isUnreachable, savedGet } from '../lib/savedReads';

export interface RealApproval {
  request_id: string;
  operation_type: string;
  operation_data: Record<string, any>;
  source_id: string | null;
  requested_by: string;
  requested_at: string;
  status: string;
}

interface AppState {
  isAuthenticated: boolean;
  authLoading: boolean;
  hasOnboarded: boolean;

  // Real identity (from /api/v2/auth/me)
  tenantId: string | null;
  userNameDisplay: string | null;

  approvals: RealApproval[];
  approvalsLoading: boolean;
  approvalsTab: 'pending' | 'history';
  approvalsError: string | null;
  // When the list shown was saved, or null when it is fresh. Decisions need the server, so none can be made while set.
  approvalsSavedAt: number | null;

  // Null until known: a failed request is not a balance of zero.
  totalOutstandingMadeni: number | null;
  capacity: any | null;
  dashboardLoading: boolean;
  dashboardSavedAt: number | null;
  dashboardError: string | null;

  offlineQueueLength: number;

  // Auth actions
  signIn: (email: string) => Promise<void>;
  signUp: (orgName: string, name: string, email: string) => Promise<void>;
  signOut: () => Promise<void>;
  completeOnboarding: () => void;
  bootstrap: () => Promise<void>;

  // Approval actions
  loadApprovals: () => Promise<void>;
  approveItem: (requestId: string) => Promise<void>;
  rejectItem: (requestId: string) => Promise<void>;
  setApprovalsTab: (tab: 'pending' | 'history') => void;

  loadDashboard: () => Promise<void>;
  refreshOfflineQueueLength: () => Promise<void>;
}

async function decide(set: (p: any) => void, requestId: string, call: () => Promise<unknown>) {
  const drop = (state: AppState) => ({ approvals: state.approvals.filter((a) => a.request_id !== requestId) });
  try {
    await call();
    set((state: AppState) => ({ ...drop(state), approvalsError: null }));
  } catch (e: any) {
    if (e instanceof api.ApiError && e.status === 409) {
      set((state: AppState) => ({ ...drop(state), approvalsError: 'That request was already decided.' }));
    } else {
      set({ approvalsError: e?.message === 'Session expired, please sign in again' ? e.message : `Could not submit decision: ${e?.message || 'unknown error'}` });
    }
  }
}

export const useStore = create<AppState>((set, get) => ({
  isAuthenticated: false,
  authLoading: false,
  hasOnboarded: false,

  tenantId: null,
  userNameDisplay: null,

  approvals: [],
  approvalsLoading: false,
  approvalsTab: 'pending',
  approvalsError: null,
  approvalsSavedAt: null,

  totalOutstandingMadeni: null,
  capacity: null,
  dashboardLoading: false,
  dashboardSavedAt: null,
  dashboardError: null,

  offlineQueueLength: 0,

  bootstrap: async () => {
    const token = await api.getToken();
    if (!token) return;
    try {
      const { data: me } = await savedGet('identity', 30 * DAY_MS, async () => {
        const { tenant_id, name_display } = await api.authMe();
        return { tenant_id, name_display };
      });
      set({ isAuthenticated: true, tenantId: me.tenant_id || null, userNameDisplay: me.name_display || null });
    } catch (e) {
      // Only a refusal ends the session. Opening the app without a connection must not sign anyone out.
      if (!isUnreachable(e)) await api.clearToken();
      set({ isAuthenticated: false });
    }
  },

  signIn: async (email: string) => {
    set({ authLoading: true });
    try {
      const resp = await api.authLogin(email);
      await api.setToken(resp.token);
      const me = await api.authMe();
      set({
        isAuthenticated: true,
        tenantId: me.tenant_id || null,
        userNameDisplay: me.name_display || null,
      });
    } finally {
      set({ authLoading: false });
    }
  },

  signUp: async (orgName: string, name: string, email: string) => {
    set({ authLoading: true });
    try {
      const resp = await api.authRegister(orgName, name, email);
      await api.setToken(resp.token);
      const me = await api.authMe();
      set({
        isAuthenticated: true,
        tenantId: me.tenant_id || null,
        userNameDisplay: me.name_display || null,
      });
    } finally {
      set({ authLoading: false });
    }
  },

  signOut: async () => {
    const token = await api.getToken();
    await api.authLogout();
    await clearSavedReads(token).catch(() => undefined);
    await api.clearToken();
    set({
      isAuthenticated: false, tenantId: null, userNameDisplay: null,
      approvals: [], approvalsError: null, approvalsSavedAt: null,
      totalOutstandingMadeni: null, capacity: null, dashboardSavedAt: null, dashboardError: null,
    });
  },

  completeOnboarding: () => set({ hasOnboarded: true }),

  loadApprovals: async () => {
    const { tenantId, approvalsTab } = get();
    if (!tenantId) return;
    set({ approvalsLoading: true });
    try {
      const status = approvalsTab === 'pending' ? 'pending' : 'approved';
      const { data, savedAt } = await savedGet(`approvals:${status}`, DAY_MS, () => api.listApprovals(tenantId, status));
      set({ approvals: data?.approvals || [], approvalsSavedAt: savedAt, approvalsError: null });
    } catch (e: any) {
      set({ approvals: [], approvalsSavedAt: null, approvalsError: `Could not load approvals: ${e?.message || 'unknown error'}` });
    } finally {
      set({ approvalsLoading: false });
    }
  },

  // A-20: these used to let a failed call escape as an unhandled promise
  // rejection from the button's onPress, with no feedback. Now a 409
  // (request already decided elsewhere) just removes the stale card, and
  // any other failure is surfaced in `approvalsError` with the card kept.
  approveItem: async (requestId: string) => {
    const { userNameDisplay } = get();
    await decide(set, requestId, () => api.approveRequest(requestId, userNameDisplay || 'mobile_user'));
  },

  rejectItem: async (requestId: string) => {
    const { userNameDisplay } = get();
    await decide(set, requestId, () => api.rejectRequest(requestId, userNameDisplay || 'mobile_user'));
  },

  setApprovalsTab: (tab) => {
    set({ approvalsTab: tab });
    get().loadApprovals();
  },

  loadDashboard: async () => {
    set({ dashboardLoading: true });
    try {
      const [madeni, capacity] = await Promise.all([
        // Only the total is kept on the phone, not who owes it.
        savedGet('madeni', DAY_MS, async () => {
          const debtors = await api.listBusinessEntities('CUSTOMER_DEBTOR');
          return (debtors || []).reduce((sum: number, e: any) => sum + (parseFloat(e.custom_attributes?.balance_owed) || 0), 0);
        }).catch(() => null),
        savedGet<any>('capacity', DAY_MS, api.getCapacityStatus).catch(() => null),
      ]);
      set({
        totalOutstandingMadeni: madeni?.data ?? null,
        capacity: capacity?.data ?? null,
        dashboardSavedAt: madeni?.savedAt ?? capacity?.savedAt ?? null,
        dashboardError: madeni && capacity ? null : 'Some figures could not be loaded. Pull down to try again.',
      });
    } finally {
      set({ dashboardLoading: false });
    }
  },

  refreshOfflineQueueLength: async () => {
    const { getQueueLength } = await import('../lib/offlineQueue');
    set({ offlineQueueLength: await getQueueLength() });
  },
}));

// Real sale entry with offline fallback (task #248's core deliverable) -
// exported alongside the store rather than folded into it, since it
// doesn't need reactive state of its own beyond the queue-length
// refresh the caller triggers afterward.
export async function recordSaleOffline(input: {
  amount: number;
  payment_method: 'cash' | 'mpesa' | 'bank' | 'credit';
  description?: string;
  customer_entity_id?: string;
}) {
  return queueSaleOffline(input);
}
