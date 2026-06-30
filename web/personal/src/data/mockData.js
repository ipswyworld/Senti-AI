// ===== MOCK DATA — Senti AI Personal Finance =====
// Realistic Kenyan context with KES amounts

export const user = {
  name: 'Jabari Mwangi',
  email: 'jabari@sentiai.co.ke',
  phone: '+254 712 345 678',
  avatar: null,
  initials: 'JM',
  currency: 'KES',
  language: 'en',
  joined: '2025-08-14',
};

// ===== DASHBOARD DATA =====

export const stats = [
  {
    id: 'balance',
    label: 'Total Balance',
    value: 342580,
    change: 12.4,
    changeType: 'positive',
    period: 'vs last month',
  },
  {
    id: 'spending',
    label: 'Monthly Spending',
    value: 78420,
    change: -5.2,
    changeType: 'negative',
    period: 'vs last month',
  },
  {
    id: 'savings',
    label: 'Savings Rate',
    value: 24,
    isCurrency: false,
    suffix: '%',
    change: 3.1,
    changeType: 'positive',
    period: 'vs last month',
  },
  {
    id: 'goals',
    label: 'Active Goals',
    value: 4,
    isCurrency: false,
    change: 1,
    changeType: 'positive',
    period: 'new this month',
  },
];

export const recentActivity = [
  {
    id: 1,
    type: 'expense',
    description: 'Naivas Supermarket',
    category: 'Food',
    amount: -3450,
    date: '2026-06-18T14:30:00',
    icon: 'shopping-cart',
  },
  {
    id: 2,
    type: 'income',
    description: 'Salary — KCB Bank',
    category: 'Income',
    amount: 125000,
    date: '2026-06-15T08:00:00',
    icon: 'briefcase',
  },
  {
    id: 3,
    type: 'expense',
    description: 'Safaricom Airtime',
    category: 'Utilities',
    amount: -500,
    date: '2026-06-14T16:45:00',
    icon: 'smartphone',
  },
  {
    id: 4,
    type: 'transfer',
    description: 'M-Pesa to Savings',
    category: 'Savings',
    amount: -15000,
    date: '2026-06-13T10:20:00',
    icon: 'piggy-bank',
  },
  {
    id: 5,
    type: 'expense',
    description: 'Uber Ride — Westlands to CBD',
    category: 'Transport',
    amount: -850,
    date: '2026-06-12T18:10:00',
    icon: 'car',
  },
];

export const monthlySpending = [
  { month: 'Jan', amount: 68200 },
  { month: 'Feb', amount: 72100 },
  { month: 'Mar', amount: 65400 },
  { month: 'Apr', amount: 81300 },
  { month: 'May', amount: 74600 },
  { month: 'Jun', amount: 78420 },
];

export const quickActions = [
  { id: 'chat', label: 'Ask Senti', icon: 'message-circle', path: '/chat', color: 'bg-primary-600' },
  { id: 'currency', label: 'Convert Currency', icon: 'arrow-left-right', path: '/currency', color: 'bg-amber-600' },
  { id: 'budget', label: 'Check Budget', icon: 'pie-chart', path: '/budget', color: 'bg-violet-600' },
  { id: 'goal', label: 'Set Goal', icon: 'target', path: '/goals', color: 'bg-rose-600' },
];

// ===== CHAT DATA =====

export const conversations = [
  {
    id: 1,
    title: 'Spending Analysis',
    preview: 'Your food expenses increased by 18% this month...',
    timestamp: '2026-06-18T14:30:00',
    unread: true,
    messages: [
      {
        id: 1,
        role: 'user',
        content: 'Can you break down my spending this month?',
        timestamp: '2026-06-18T14:25:00',
      },
      {
        id: 2,
        role: 'assistant',
        content: 'Here\'s your June spending breakdown so far:\n\n| Category | Amount (KES) | % of Total |\n|----------|-------------|------------|\n| Food & Groceries | 24,350 | 31% |\n| Transport | 12,800 | 16% |\n| Rent | 25,000 | 32% |\n| Utilities | 5,420 | 7% |\n| Entertainment | 4,850 | 6% |\n| Other | 6,000 | 8% |\n\nYour food expenses increased by 18% compared to last month. Consider setting a weekly food budget of KES 5,000 to stay on track.',
        timestamp: '2026-06-18T14:25:30',
      },
      {
        id: 3,
        role: 'user',
        content: 'That food spending seems high. Any tips to reduce it?',
        timestamp: '2026-06-18T14:28:00',
      },
      {
        id: 4,
        role: 'assistant',
        content: 'Here are practical ways to reduce your food spending:\n\n1. **Batch cook on weekends** — Prepare meals for the week. This alone can save KES 3,000-5,000 monthly.\n\n2. **Shop at open markets** — Wakulima Market or Gikomba have produce at 30-40% less than supermarkets.\n\n3. **Use M-Pesa cashback offers** — Safaricom\'s Bonga points at Naivas give you 2% back.\n\n4. **Set a weekly limit** — I can alert you when you\'re approaching KES 5,000 per week on food.\n\nWould you like me to set up a food budget alert?',
        timestamp: '2026-06-18T14:28:30',
      },
    ],
  },
  {
    id: 2,
    title: 'USD/KES Rate Query',
    preview: 'The current rate is 1 USD = 129.45 KES...',
    timestamp: '2026-06-17T09:15:00',
    unread: false,
    messages: [
      {
        id: 1,
        role: 'user',
        content: 'What\'s the current dollar to shilling rate?',
        timestamp: '2026-06-17T09:12:00',
      },
      {
        id: 2,
        role: 'assistant',
        content: 'The current exchange rate is:\n\n**1 USD = 129.45 KES**\n\nThis is 0.8% lower than last week (130.50 KES). The shilling has been strengthening due to increased diaspora remittances and CBK interventions.\n\n**Quick rates:**\n- Buy rate: 128.90 KES\n- Sell rate: 130.00 KES\n- 30-day trend: ↓ 1.2%\n\nWould you like to set an alert for a target rate, or convert an amount?',
        timestamp: '2026-06-17T09:12:30',
      },
    ],
  },
  {
    id: 3,
    title: 'Savings Goal Help',
    preview: 'At your current rate, you\'ll reach your emergency fund...',
    timestamp: '2026-06-15T16:40:00',
    unread: false,
    messages: [
      {
        id: 1,
        role: 'user',
        content: 'How long until I reach my emergency fund goal?',
        timestamp: '2026-06-15T16:38:00',
      },
      {
        id: 2,
        role: 'assistant',
        content: 'Based on your current savings pattern:\n\n**Emergency Fund Progress:**\n- Target: KES 100,000\n- Current: KES 65,000 (65%)\n- Monthly contribution: KES 12,000\n\n**At your current rate, you\'ll reach your goal in approximately 2.9 months (early September 2026).**\n\nTo reach it faster:\n- Increase monthly contribution to KES 15,000 → Goal reached by mid-August\n- Add the KES 6,000 you save from reducing food spending → Goal reached by early August\n\nYou\'re doing well — you\'re ahead of 78% of users with similar income levels.',
        timestamp: '2026-06-15T16:38:30',
      },
    ],
  },
  {
    id: 4,
    title: 'M-Pesa Transaction',
    preview: 'I\'ve found 3 recurring charges you might want to review...',
    timestamp: '2026-06-10T11:20:00',
    unread: false,
    messages: [
      {
        id: 1,
        role: 'user',
        content: 'Are there any subscriptions I\'m paying for that I don\'t use?',
        timestamp: '2026-06-10T11:18:00',
      },
      {
        id: 2,
        role: 'assistant',
        content: 'I found 3 recurring charges worth reviewing:\n\n1. **Showmax Premium** — KES 1,050/month\n   Last watched: 3 weeks ago. Consider downgrading to Mobile (KES 300).\n\n2. **Spotify Family** — KES 480/month\n   Only 2 of 6 slots used. Switch to Duo (KES 320) to save KES 160/month.\n\n3. **Cloud Storage** — KES 250/month\n   Using only 12GB of 200GB. Free tier covers 15GB.\n\n**Total potential savings: KES 1,180/month (KES 14,160/year)**\n\nShall I help you cancel or downgrade any of these?',
        timestamp: '2026-06-10T11:18:30',
      },
    ],
  },
];

// ===== CURRENCY DATA =====

export const currencies = [
  { code: 'USD', name: 'US Dollar', symbol: '$', rate: 129.45, change: -0.82, flag: '🇺🇸' },
  { code: 'EUR', name: 'Euro', symbol: '€', rate: 141.20, change: 0.45, flag: '🇪🇺' },
  { code: 'GBP', name: 'British Pound', symbol: '£', rate: 164.30, change: -0.15, flag: '🇬🇧' },
  { code: 'UGX', name: 'Ugandan Shilling', symbol: 'USh', rate: 0.0345, change: 0.12, flag: '🇺🇬' },
  { code: 'TZS', name: 'Tanzanian Shilling', symbol: 'TSh', rate: 0.0498, change: -0.05, flag: '🇹🇿' },
  { code: 'ETB', name: 'Ethiopian Birr', symbol: 'Br', rate: 1.02, change: 0.28, flag: '🇪🇹' },
  { code: 'RWF', name: 'Rwandan Franc', symbol: 'RF', rate: 0.0932, change: -0.10, flag: '🇷🇼' },
  { code: 'ZAR', name: 'South African Rand', symbol: 'R', rate: 7.12, change: 0.55, flag: '🇿🇦' },
];

export const rateHistory = [
  { date: 'Jan', USD: 131.20, EUR: 143.50, GBP: 167.80 },
  { date: 'Feb', USD: 130.80, EUR: 142.90, GBP: 166.20 },
  { date: 'Mar', USD: 130.10, EUR: 141.80, GBP: 165.50 },
  { date: 'Apr', USD: 129.90, EUR: 141.40, GBP: 165.10 },
  { date: 'May', USD: 130.20, EUR: 141.60, GBP: 164.80 },
  { date: 'Jun', USD: 129.45, EUR: 141.20, GBP: 164.30 },
];

export const sparklineData = {
  USD: [131.2, 130.8, 130.1, 129.9, 130.2, 129.45],
  EUR: [143.5, 142.9, 141.8, 141.4, 141.6, 141.2],
  GBP: [167.8, 166.2, 165.5, 165.1, 164.8, 164.3],
  UGX: [0.0340, 0.0342, 0.0343, 0.0344, 0.0344, 0.0345],
  TZS: [0.0502, 0.0501, 0.0500, 0.0499, 0.0498, 0.0498],
  ETB: [0.98, 0.99, 1.00, 1.01, 1.01, 1.02],
  RWF: [0.0940, 0.0938, 0.0936, 0.0934, 0.0933, 0.0932],
  ZAR: [6.85, 6.90, 6.95, 7.00, 7.08, 7.12],
};

// ===== BUDGET DATA =====

export const budgetOverview = {
  totalBudget: 120000,
  totalSpent: 78420,
  remaining: 41580,
};

export const budgetCategories = [
  { id: 1, name: 'Food & Groceries', icon: 'utensils', budget: 25000, spent: 24350, color: '#0D9488' },
  { id: 2, name: 'Transport', icon: 'car', budget: 15000, spent: 12800, color: '#F59E0B' },
  { id: 3, name: 'Rent', icon: 'home', budget: 35000, spent: 25000, color: '#8B5CF6' },
  { id: 4, name: 'Utilities', icon: 'zap', budget: 10000, spent: 5420, color: '#3B82F6' },
  { id: 5, name: 'Entertainment', icon: 'film', budget: 10000, spent: 4850, color: '#EC4899' },
  { id: 6, name: 'Savings', icon: 'piggy-bank', budget: 25000, spent: 15000, color: '#22C55E' },
];

export const transactions = [
  { id: 1, description: 'Naivas Westlands', category: 'Food & Groceries', amount: -3450, date: '2026-06-18', method: 'M-Pesa' },
  { id: 2, description: 'Shell Fuel Station', category: 'Transport', amount: -4200, date: '2026-06-17', method: 'Card' },
  { id: 3, description: 'Kenya Power Token', category: 'Utilities', amount: -2500, date: '2026-06-16', method: 'M-Pesa' },
  { id: 4, description: 'Netflix Subscription', category: 'Entertainment', amount: -1200, date: '2026-06-15', method: 'Card' },
  { id: 5, description: 'Uber Ride', category: 'Transport', amount: -850, date: '2026-06-15', method: 'M-Pesa' },
  { id: 6, description: 'Carrefour Junction', category: 'Food & Groceries', amount: -5680, date: '2026-06-14', method: 'M-Pesa' },
  { id: 7, description: 'Safaricom Airtime', category: 'Utilities', amount: -500, date: '2026-06-14', method: 'M-Pesa' },
  { id: 8, description: 'Java House Lunch', category: 'Food & Groceries', amount: -1250, date: '2026-06-13', method: 'Card' },
  { id: 9, description: 'M-Pesa to Savings', category: 'Savings', amount: -15000, date: '2026-06-13', method: 'M-Pesa' },
  { id: 10, description: 'Showmax Premium', category: 'Entertainment', amount: -1050, date: '2026-06-12', method: 'Card' },
];

// ===== GOALS DATA =====

export const savingsGoals = [
  {
    id: 1,
    title: 'Emergency Fund',
    target: 100000,
    current: 65000,
    monthlyContribution: 12000,
    color: '#0D9488',
    icon: 'shield',
    startDate: '2025-12-01',
    eta: '2026-09-01',
    description: '3 months of living expenses as a safety net',
  },
  {
    id: 2,
    title: 'New Laptop',
    target: 80000,
    current: 32000,
    monthlyContribution: 8000,
    color: '#3B82F6',
    icon: 'laptop',
    startDate: '2026-02-01',
    eta: '2026-12-01',
    description: 'MacBook Air M3 for freelance work',
  },
  {
    id: 3,
    title: 'Vacation — Zanzibar',
    target: 50000,
    current: 10000,
    monthlyContribution: 5000,
    color: '#F59E0B',
    icon: 'plane',
    startDate: '2026-04-01',
    eta: '2027-01-01',
    description: 'Week-long trip to Stone Town and beaches',
  },
  {
    id: 4,
    title: 'Online Course',
    target: 200000,
    current: 170000,
    monthlyContribution: 15000,
    color: '#8B5CF6',
    icon: 'graduation-cap',
    startDate: '2025-06-01',
    eta: '2026-08-01',
    description: 'AWS Cloud certification + data science bootcamp',
  },
];

// ===== SETTINGS DATA =====

export const notificationSettings = {
  push: true,
  email: true,
  sms: false,
  budgetAlerts: true,
  goalMilestones: true,
  weeklyReport: true,
  rateAlerts: false,
};

export const securitySettings = {
  twoFactor: false,
  sessions: [
    { id: 1, device: 'Chrome — Windows 11', location: 'Nairobi, KE', lastActive: '2026-06-18T14:30:00', current: true },
    { id: 2, device: 'Safari — iPhone 15', location: 'Nairobi, KE', lastActive: '2026-06-17T22:15:00', current: false },
  ],
};

// ===== UTILITY FUNCTIONS =====

export const formatCurrency = (amount, currency = 'KES') => {
  return new Intl.NumberFormat('en-KE', {
    style: 'currency',
    currency: currency,
    minimumFractionDigits: 0,
    maximumFractionDigits: 0,
  }).format(amount);
};

export const formatDate = (dateStr) => {
  const date = new Date(dateStr);
  const now = new Date();
  const diff = now - date;
  const hours = Math.floor(diff / (1000 * 60 * 60));
  const days = Math.floor(diff / (1000 * 60 * 60 * 24));

  if (hours < 1) return 'Just now';
  if (hours < 24) return `${hours}h ago`;
  if (days === 1) return 'Yesterday';
  if (days < 7) return `${days}d ago`;
  return date.toLocaleDateString('en-KE', { month: 'short', day: 'numeric' });
};

export const formatDateFull = (dateStr) => {
  return new Date(dateStr).toLocaleDateString('en-KE', {
    year: 'numeric',
    month: 'long',
    day: 'numeric',
  });
};

export const getGreeting = () => {
  const hour = new Date().getHours();
  if (hour < 12) return 'Good morning';
  if (hour < 17) return 'Good afternoon';
  return 'Good evening';
};
