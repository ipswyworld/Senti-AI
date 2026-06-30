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

export const mockUser = {
  name: 'James Mwangi',
  email: 'james.mwangi@gmail.com',
  phone: '+254 712 345 678',
  avatar: null,
  initials: 'JM',
  currency: 'KES',
  balance: 284750,
  monthlyIncome: 185000,
  monthlyExpenses: 127340,
};

export const mockTransactions: Transaction[] = [
  {
    id: 't1',
    type: 'debit',
    title: 'Naivas Supermarket',
    description: 'Groceries — Westlands',
    amount: 4850,
    date: '2026-06-18T14:23:00',
    category: 'Food',
    icon: 'shopping-cart',
  },
  {
    id: 't2',
    type: 'credit',
    title: 'M-Pesa Received',
    description: 'From: Wanjiku K. — Ref: SHK7F2M1',
    amount: 15000,
    date: '2026-06-18T10:15:00',
    category: 'Income',
    icon: 'arrow-down-left',
  },
  {
    id: 't3',
    type: 'debit',
    title: 'Kenya Power',
    description: 'Electricity — Token: 4521-8873-2241',
    amount: 3200,
    date: '2026-06-17T16:45:00',
    category: 'Utilities',
    icon: 'zap',
  },
  {
    id: 't4',
    type: 'debit',
    title: 'Uber Kenya',
    description: 'Westlands → CBD',
    amount: 780,
    date: '2026-06-17T08:30:00',
    category: 'Transport',
    icon: 'car',
  },
  {
    id: 't5',
    type: 'debit',
    title: 'Netflix Subscription',
    description: 'Monthly — Premium Plan',
    amount: 1700,
    date: '2026-06-16T00:01:00',
    category: 'Entertainment',
    icon: 'tv',
  },
  {
    id: 't6',
    type: 'credit',
    title: 'Salary — Safaricom PLC',
    description: 'June 2026 Net Pay',
    amount: 185000,
    date: '2026-06-15T09:00:00',
    category: 'Income',
    icon: 'briefcase',
  },
  {
    id: 't7',
    type: 'debit',
    title: 'Rent — Kilimani Apt',
    description: 'June Rent Payment',
    amount: 45000,
    date: '2026-06-05T10:00:00',
    category: 'Housing',
    icon: 'home',
  },
];

export const mockBudgetCategories: BudgetCategory[] = [
  {
    id: 'b1',
    name: 'Housing & Rent',
    allocated: 50000,
    spent: 45000,
    color: '#0D9488',
    icon: 'home',
  },
  {
    id: 'b2',
    name: 'Food & Groceries',
    allocated: 25000,
    spent: 18400,
    color: '#0891B2',
    icon: 'shopping-cart',
  },
  {
    id: 'b3',
    name: 'Transport',
    allocated: 12000,
    spent: 8750,
    color: '#14B8A6',
    icon: 'car',
  },
  {
    id: 'b4',
    name: 'Utilities',
    allocated: 8000,
    spent: 6200,
    color: '#06B6D4',
    icon: 'zap',
  },
  {
    id: 'b5',
    name: 'Entertainment',
    allocated: 10000,
    spent: 4300,
    color: '#2DD4BF',
    icon: 'tv',
  },
  {
    id: 'b6',
    name: 'Savings & Invest',
    allocated: 40000,
    spent: 40000,
    color: '#059669',
    icon: 'trending-up',
  },
];

export const mockChatMessages: ChatMessage[] = [
  {
    id: 'c1',
    role: 'assistant',
    content:
      'Habari James 👋 I\'ve been tracking your spending this week. Your food budget is at 74% with 12 days left — you might want to reduce restaurant visits to stay on track.',
    timestamp: '2026-06-18T14:00:00',
  },
  {
    id: 'c2',
    role: 'user',
    content: 'How much did I spend on transport this month?',
    timestamp: '2026-06-18T14:02:00',
  },
  {
    id: 'c3',
    role: 'assistant',
    content:
      'Your transport spending this month is KES 8,750 out of your KES 12,000 budget (73%). Here\'s the breakdown:\n\n• Uber rides: KES 5,200 (12 trips)\n• Fuel: KES 2,800\n• Matatu: KES 750\n\nYou\'ve been averaging KES 486/day. At this pace, you\'ll exceed your budget by about KES 2,900. Want me to suggest ways to optimize?',
    timestamp: '2026-06-18T14:02:30',
  },
];

export const mockWeeklySpending: SpendingData[] = [
  { day: 'Mon', amount: 3200 },
  { day: 'Tue', amount: 5100 },
  { day: 'Wed', amount: 1800 },
  { day: 'Thu', amount: 7400 },
  { day: 'Fri', amount: 9200 },
  { day: 'Sat', amount: 6300 },
  { day: 'Sun', amount: 2100 },
];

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

export const profileSettings = [
  { id: 's1', label: 'Currency', value: 'KES', icon: 'dollar-sign' },
  { id: 's2', label: 'Notifications', value: 'On', icon: 'bell' },
  { id: 's3', label: 'Security', value: 'Biometric', icon: 'lock' },
  { id: 's4', label: 'Help & Support', value: '', icon: 'help-circle' },
  { id: 's5', label: 'About SentiAI', value: 'v2.0.0', icon: 'info' },
];

export const quickActions = [
  { id: 'qa1', label: 'Chat', icon: 'message-circle', screen: 'Chat' },
  { id: 'qa2', label: 'Convert', icon: 'repeat', screen: 'Chat' },
  { id: 'qa3', label: 'Budget', icon: 'pie-chart', screen: 'Budget' },
  { id: 'qa4', label: 'Goals', icon: 'target', screen: 'Budget' },
];

export function formatKES(amount: number): string {
  const formatted = Math.abs(amount)
    .toFixed(0)
    .replace(/\B(?=(\d{3})+(?!\d))/g, ',');
  return `KES ${formatted}`;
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
