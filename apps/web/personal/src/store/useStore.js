import { create } from 'zustand';

const useStore = create((set) => ({
  // Sidebar state
  sidebarCollapsed: false,
  toggleSidebar: () => set((state) => ({ sidebarCollapsed: !state.sidebarCollapsed })),
  setSidebarCollapsed: (collapsed) => set({ sidebarCollapsed: collapsed }),

  // Mobile sidebar (overlay on mobile)
  mobileSidebarOpen: false,
  setMobileSidebarOpen: (open) => set({ mobileSidebarOpen: open }),
  toggleMobileSidebar: () => set((state) => ({ mobileSidebarOpen: !state.mobileSidebarOpen })),

  // Auth state
  isAuthenticated: true,
  user: {
    name: 'Jabari Mwangi',
    email: 'jabari@sentiai.co.ke',
    phone: '+254 712 345 678',
    initials: 'JM',
    currency: 'KES',
  },

  // Theme
  theme: 'light',
  toggleTheme: () => set((state) => ({
    theme: state.theme === 'light' ? 'dark' : 'light',
  })),

  // Active chat
  activeChatId: 1,
  setActiveChatId: (id) => set({ activeChatId: id }),

  // Budget modal
  expenseModalOpen: false,
  setExpenseModalOpen: (open) => set({ expenseModalOpen: open }),

  // Goal detail
  expandedGoalId: null,
  setExpandedGoalId: (id) => set((state) => ({
    expandedGoalId: state.expandedGoalId === id ? null : id,
  })),

  // Notifications
  notifications: [
    { id: 1, title: 'Budget Alert', message: 'Food spending is at 97% of budget', read: false, time: '2h ago' },
    { id: 2, title: 'Goal Milestone', message: 'Emergency Fund reached 65%', read: false, time: '1d ago' },
    { id: 3, title: 'Rate Alert', message: 'USD/KES dropped below 130', read: true, time: '2d ago' },
  ],
  notificationsOpen: false,
  setNotificationsOpen: (open) => set({ notificationsOpen: open }),
  markNotificationRead: (id) => set((state) => ({
    notifications: state.notifications.map((n) =>
      n.id === id ? { ...n, read: true } : n
    ),
  })),
}));

export default useStore;
