// Renamed from mockData.ts (audit A-17): this file holds types, formatKES and static UI copy, NOT fabricated
// data. The old name invited someone to "just add one more field" of fake data. CI now fails on mock*-named files.
// apps/mobile/personal/src/data/staticContent.ts
//
// Real, reusable pieces only. The fabricated financial data this file
// used to export (mockUser, mockTransactions, mockBudgetCategories,
// mockChatMessages, mockWeeklySpending - specific KES amounts, fake
// bank rates, fake transaction history) has been removed as part of
// wiring the app to the real backend (src/store/useStore.ts, src/lib/
// api.ts) - screens now render real data or an honest empty/loading
// state, never invented numbers. What's left here is genuinely
// reusable: type shapes real API responses get mapped into, static
// onboarding copy (not financial data), and pure formatting helpers.

export interface Transaction {
  id: string;
  type: 'credit' | 'debit';
  title: string;
  description: string;
  amount: number;
  date: string;
  category: string;
  icon: string;
}

export interface BudgetCategory {
  id: string;
  name: string;
  allocated: number;
  spent: number;
  color: string;
  icon: string;
}

export interface ChatMessage {
  id: string;
  role: 'user' | 'assistant';
  content: string;
  timestamp: string;
}

export interface SpendingData {
  day: string;
  amount: number;
}

export const onboardingSlides = [
  {
    id: '1',
    title: 'Your AI Financial Advisor',
    subtitle: 'Personalized insights for your money',
    description:
      'Senti analyzes your spending patterns and gives you clear, actionable advice — built specifically for the Kenyan financial landscape.',
    iconName: 'brain' as const,
  },
  {
    id: '2',
    title: '500+ Financial Formulas',
    subtitle: 'Compound interest to loan analysis',
    description:
      'From M-Pesa transaction costs to SACCO dividend calculations. Every formula you need, computed instantly.',
    iconName: 'calculator' as const,
  },
  {
    id: '3',
    title: 'Secure & Private',
    subtitle: 'Your data stays yours',
    description:
      'End-to-end encrypted. Biometric login. No data sold to third parties. Built to Kenyan data protection standards.',
    iconName: 'shield' as const,
  },
];

export const quickActions = [
  { id: 'qa1', label: 'Chat', icon: 'message-circle', screen: 'Chat' },
  { id: 'qa2', label: 'Convert', icon: 'repeat', screen: 'Chat' },
  { id: 'qa3', label: 'Budget', icon: 'pie-chart', screen: 'Budget' },
  { id: 'qa4', label: 'Goals', icon: 'target', screen: 'Budget' },
];

export function formatKES(amount: number): string {
  // A-20 fix: this used Math.abs() and dropped the sign, so a negative
  // monthly net on HomeScreen (spent more than earned) rendered as
  // "KES 500", indistinguishable from +500. The sign is now kept.
  // Non-finite input renders as zero rather than "KES NaN".
  const n = Number.isFinite(amount) ? amount : 0;
  const rounded = Math.round(Math.abs(n));
  const formatted = String(rounded).replace(/\B(?=(\d{3})+(?!\d))/g, ',');
  return `${n < 0 && rounded !== 0 ? '-' : ''}KES ${formatted}`;
}

export function getTimeGreeting(): string {
  const hour = new Date().getHours();
  if (hour < 12) return 'Good morning';
  if (hour < 17) return 'Good afternoon';
  return 'Good evening';
}

export function formatRelativeDate(dateStr: string): string {
  const date = new Date(dateStr);
  const now = new Date();
  const diffMs = now.getTime() - date.getTime();
  const diffMins = Math.floor(diffMs / 60000);
  const diffHours = Math.floor(diffMs / 3600000);
  const diffDays = Math.floor(diffMs / 86400000);

  if (diffMins < 1) return 'Just now';
  if (diffMins < 60) return `${diffMins}m ago`;
  if (diffHours < 24) return `${diffHours}h ago`;
  if (diffDays < 7) return `${diffDays}d ago`;
  return date.toLocaleDateString('en-KE', { day: 'numeric', month: 'short' });
}
