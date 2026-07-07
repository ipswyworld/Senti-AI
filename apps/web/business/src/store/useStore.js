import { create } from 'zustand';

const useStore = create((set) => ({
  sidebarCollapsed: false,
  toggleSidebar: () => set((state) => ({ sidebarCollapsed: !state.sidebarCollapsed })),
  setSidebarCollapsed: (collapsed) => set({ sidebarCollapsed: collapsed }),

  searchQuery: '',
  setSearchQuery: (query) => set({ searchQuery: query }),

  notifications: [
    { id: 1, title: 'Payroll due in 3 days', description: 'June 2026 payroll needs to be processed', time: '2 hours ago', read: false, type: 'warning' },
    { id: 2, title: 'New expense request', description: 'Grace Muthoni submitted KES 45,000 for equipment', time: '4 hours ago', read: false, type: 'info' },
    { id: 3, title: 'KRA filing reminder', description: 'Monthly VAT return due June 20th', time: '1 day ago', read: true, type: 'danger' },
    { id: 4, title: 'Team member joined', description: 'Victor Odhiambo accepted the invitation', time: '2 days ago', read: true, type: 'success' },
  ],
  markNotificationRead: (id) => set((state) => ({
    notifications: state.notifications.map(n =>
      n.id === id ? { ...n, read: true } : n
    ),
  })),
  markAllNotificationsRead: () => set((state) => ({
    notifications: state.notifications.map(n => ({ ...n, read: true })),
  })),

  showNotifications: false,
  toggleNotifications: () => set((state) => ({ showNotifications: !state.showNotifications })),
  closeNotifications: () => set({ showNotifications: false }),

  showUserMenu: false,
  toggleUserMenu: () => set((state) => ({ showUserMenu: !state.showUserMenu })),
  closeUserMenu: () => set({ showUserMenu: false }),

  currentUser: {
    name: 'James Kariuki',
    email: 'james@acaciatech.co.ke',
    role: 'Managing Director',
    initials: 'JK',
  },

  company: {
    name: 'Acacia Technologies Ltd',
    registration: 'PVT-2019-045782',
    kraPin: 'P051234567Z',
    industry: 'Technology & Software',
    location: 'Nairobi, Kenya',
    employees: 24,
    plan: 'Business Pro',
  },
}));

export default useStore;
