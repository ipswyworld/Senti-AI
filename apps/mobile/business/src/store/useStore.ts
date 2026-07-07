import { create } from 'zustand';
import { ApprovalItem, approvals as initialApprovals } from '../data/mockData';

interface UserState {
  isAuthenticated: boolean;
  hasOnboarded: boolean;
  companyName: string;
  userName: string;
  userRole: string;
}

interface AppState extends UserState {
  approvals: ApprovalItem[];
  activeReportType: 'pnl' | 'balance' | 'cashflow';
  approvalsTab: 'pending' | 'history';

  // Auth actions
  signIn: (email: string, company: string) => void;
  signOut: () => void;
  completeOnboarding: () => void;

  // Approval actions
  approveItem: (id: string) => void;
  rejectItem: (id: string) => void;

  // Navigation state
  setActiveReportType: (type: 'pnl' | 'balance' | 'cashflow') => void;
  setApprovalsTab: (tab: 'pending' | 'history') => void;
}

export const useStore = create<AppState>((set) => ({
  // Initial state
  isAuthenticated: false,
  hasOnboarded: false,
  companyName: 'Acacia Technologies',
  userName: 'John Barasa',
  userRole: 'Finance Director',
  approvals: initialApprovals,
  activeReportType: 'pnl',
  approvalsTab: 'pending',

  // Auth
  signIn: (_email: string, _company: string) => {
    set({
      isAuthenticated: true,
      companyName: 'Acacia Technologies',
      userName: 'John Barasa',
      userRole: 'Finance Director',
    });
  },

  signOut: () => {
    set({
      isAuthenticated: false,
      hasOnboarded: false,
    });
  },

  completeOnboarding: () => {
    set({ hasOnboarded: true });
  },

  // Approvals
  approveItem: (id: string) => {
    set((state) => ({
      approvals: state.approvals.map((item) =>
        item.id === id ? { ...item, status: 'approved' as const } : item
      ),
    }));
  },

  rejectItem: (id: string) => {
    set((state) => ({
      approvals: state.approvals.map((item) =>
        item.id === id ? { ...item, status: 'rejected' as const } : item
      ),
    }));
  },

  // Navigation
  setActiveReportType: (type) => set({ activeReportType: type }),
  setApprovalsTab: (tab) => set({ approvalsTab: tab }),
}));
