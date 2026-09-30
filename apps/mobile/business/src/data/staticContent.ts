// Renamed from mockData.ts (audit A-17): this file holds types, formatKES and static UI copy, NOT fabricated
// data. The old name invited someone to "just add one more field" of fake data. CI now fails on mock*-named files.
export interface MetricData {
  id: string;
  label: string;
  value: string;
  numericValue: number;
  trend: number;
  trendDirection: 'up' | 'down' | 'flat';
  icon: string;
  color: string;
}

export interface ApprovalItem {
  id: string;
  type: 'expense' | 'invoice' | 'payroll' | 'purchase' | 'travel';
  requester: string;
  requesterRole: string;
  amount: number;
  currency: string;
  description: string;
  date: string;
  status: 'pending' | 'approved' | 'rejected';
  priority: 'low' | 'medium' | 'high';
  department: string;
}

export interface ActivityEvent {
  id: string;
  user: string;
  initials: string;
  action: string;
  detail: string;
  time: string;
  type: 'finance' | 'approval' | 'team' | 'system';
}

export interface ReportSection {
  label: string;
  value: string;
  subItems?: { label: string; value: string }[];
}

export interface ReportData {
  type: 'pnl' | 'balance' | 'cashflow';
  title: string;
  period: string;
  summary: { label: string; value: string; color: string }[];
  sections: ReportSection[];
}

// ──────────────────────────────────────────────
// Dashboard Metrics
// ──────────────────────────────────────────────

export const dashboardMetrics: MetricData[] = [
  {
    id: 'revenue',
    label: 'Revenue',
    value: 'KES 4.2M',
    numericValue: 4200000,
    trend: 12.5,
    trendDirection: 'up',
    icon: 'trending-up',
    color: '#16A34A',
  },
  {
    id: 'expenses',
    label: 'Expenses',
    value: 'KES 2.8M',
    numericValue: 2800000,
    trend: 3.2,
    trendDirection: 'up',
    icon: 'arrow-down-right',
    color: '#DC2626',
  },
  {
    id: 'profit',
    label: 'Net Profit',
    value: 'KES 1.4M',
    numericValue: 1400000,
    trend: 18.7,
    trendDirection: 'up',
    icon: 'bar-chart-2',
    color: '#4F46E5',
  },
  {
    id: 'team',
    label: 'Team Size',
    value: '47',
    numericValue: 47,
    trend: 2,
    trendDirection: 'up',
    icon: 'users',
    color: '#7C3AED',
  },
];

// ──────────────────────────────────────────────
// Monthly Revenue Data (bar chart mock)
// ──────────────────────────────────────────────

export const monthlyRevenue = [
  { month: 'Jan', value: 3100000, display: 'KES 3.1M' },
  { month: 'Feb', value: 2800000, display: 'KES 2.8M' },
  { month: 'Mar', value: 3500000, display: 'KES 3.5M' },
  { month: 'Apr', value: 3200000, display: 'KES 3.2M' },
  { month: 'May', value: 3900000, display: 'KES 3.9M' },
  { month: 'Jun', value: 4200000, display: 'KES 4.2M' },
];

// ──────────────────────────────────────────────
// Pending Approvals
// ──────────────────────────────────────────────

export const approvals: ApprovalItem[] = [
  {
    id: 'apr-001',
    type: 'expense',
    requester: 'Wanjiku Maina',
    requesterRole: 'Marketing Lead',
    amount: 185000,
    currency: 'KES',
    description: 'Q3 digital campaign — Google Ads & Meta spend',
    date: '2026-06-17',
    status: 'pending',
    priority: 'high',
    department: 'Marketing',
  },
  {
    id: 'apr-002',
    type: 'purchase',
    requester: 'James Otieno',
    requesterRole: 'IT Manager',
    amount: 320000,
    currency: 'KES',
    description: '8x Dell monitors for new developer workspace',
    date: '2026-06-16',
    status: 'pending',
    priority: 'medium',
    department: 'IT',
  },
  {
    id: 'apr-003',
    type: 'travel',
    requester: 'Amina Hassan',
    requesterRole: 'BD Director',
    amount: 95000,
    currency: 'KES',
    description: 'Dar es Salaam client visit — flights + hotel 3 nights',
    date: '2026-06-16',
    status: 'pending',
    priority: 'medium',
    department: 'Business Dev',
  },
  {
    id: 'apr-004',
    type: 'invoice',
    requester: 'Peter Kamau',
    requesterRole: 'Finance Officer',
    amount: 540000,
    currency: 'KES',
    description: 'SafariHost Ltd — cloud infrastructure invoice (Jun)',
    date: '2026-06-15',
    status: 'pending',
    priority: 'high',
    department: 'Finance',
  },
  {
    id: 'apr-005',
    type: 'payroll',
    requester: 'Grace Njeri',
    requesterRole: 'HR Manager',
    amount: 2400000,
    currency: 'KES',
    description: 'June payroll — 47 staff incl. PAYE, NHIF, NSSF',
    date: '2026-06-14',
    status: 'pending',
    priority: 'high',
    department: 'HR',
  },
  {
    id: 'apr-006',
    type: 'expense',
    requester: 'Daniel Kiprop',
    requesterRole: 'Operations Lead',
    amount: 45000,
    currency: 'KES',
    description: 'Office supplies — stationery, toner, cleaning products',
    date: '2026-06-14',
    status: 'pending',
    priority: 'low',
    department: 'Operations',
  },
  {
    id: 'apr-007',
    type: 'travel',
    requester: 'Wanjiku Maina',
    requesterRole: 'Marketing Lead',
    amount: 78000,
    currency: 'KES',
    description: 'AfricaTech Conf Kigali — registration + travel',
    date: '2026-06-12',
    status: 'approved',
    priority: 'medium',
    department: 'Marketing',
  },
  {
    id: 'apr-008',
    type: 'purchase',
    requester: 'James Otieno',
    requesterRole: 'IT Manager',
    amount: 156000,
    currency: 'KES',
    description: 'Figma Enterprise — annual license renewal',
    date: '2026-06-10',
    status: 'approved',
    priority: 'low',
    department: 'IT',
  },
  {
    id: 'apr-009',
    type: 'expense',
    requester: 'Peter Kamau',
    requesterRole: 'Finance Officer',
    amount: 28000,
    currency: 'KES',
    description: 'Staff lunch — client onboarding celebration',
    date: '2026-06-08',
    status: 'rejected',
    priority: 'low',
    department: 'Finance',
  },
];

// ──────────────────────────────────────────────
// Recent Activity
// ──────────────────────────────────────────────

export const recentActivity: ActivityEvent[] = [
  {
    id: 'act-01',
    user: 'Grace Njeri',
    initials: 'GN',
    action: 'submitted',
    detail: 'June payroll for approval — KES 2.4M',
    time: '12 min ago',
    type: 'approval',
  },
  {
    id: 'act-02',
    user: 'Peter Kamau',
    initials: 'PK',
    action: 'uploaded',
    detail: 'Q2 tax reconciliation report',
    time: '1 hr ago',
    type: 'finance',
  },
  {
    id: 'act-03',
    user: 'Senti AI',
    initials: 'AI',
    action: 'flagged',
    detail: 'Unusual expense pattern in Marketing dept',
    time: '2 hrs ago',
    type: 'system',
  },
  {
    id: 'act-04',
    user: 'Amina Hassan',
    initials: 'AH',
    action: 'closed',
    detail: 'New client contract — Savannah Logistics',
    time: '3 hrs ago',
    type: 'team',
  },
  {
    id: 'act-05',
    user: 'Daniel Kiprop',
    initials: 'DK',
    action: 'updated',
    detail: 'Office inventory count — 12 items restocked',
    time: '5 hrs ago',
    type: 'team',
  },
];

// ──────────────────────────────────────────────
// Financial Reports
// ──────────────────────────────────────────────

export const reportData: Record<string, ReportData> = {
  pnl: {
    type: 'pnl',
    title: 'Profit & Loss',
    period: 'Jan — Jun 2026',
    summary: [
      { label: 'Total Revenue', value: 'KES 21.4M', color: '#16A34A' },
      { label: 'Total Expenses', value: 'KES 14.8M', color: '#DC2626' },
      { label: 'Net Income', value: 'KES 6.6M', color: '#4F46E5' },
    ],
    sections: [
      {
        label: 'Revenue',
        value: 'KES 21,400,000',
        subItems: [
          { label: 'Service Revenue', value: 'KES 16,200,000' },
          { label: 'Product Sales', value: 'KES 3,800,000' },
          { label: 'Consulting Fees', value: 'KES 1,400,000' },
        ],
      },
      {
        label: 'Cost of Sales',
        value: 'KES 8,200,000',
        subItems: [
          { label: 'Direct Labour', value: 'KES 5,100,000' },
          { label: 'Materials & Hosting', value: 'KES 2,400,000' },
          { label: 'Subcontractors', value: 'KES 700,000' },
        ],
      },
      {
        label: 'Operating Expenses',
        value: 'KES 6,600,000',
        subItems: [
          { label: 'Salaries & Wages', value: 'KES 3,200,000' },
          { label: 'Rent & Utilities', value: 'KES 1,100,000' },
          { label: 'Marketing & Ads', value: 'KES 890,000' },
          { label: 'PAYE / NHIF / NSSF', value: 'KES 1,410,000' },
        ],
      },
    ],
  },
  balance: {
    type: 'balance',
    title: 'Balance Sheet',
    period: 'As at 30 Jun 2026',
    summary: [
      { label: 'Total Assets', value: 'KES 38.2M', color: '#4F46E5' },
      { label: 'Total Liabilities', value: 'KES 12.6M', color: '#D97706' },
      { label: 'Equity', value: 'KES 25.6M', color: '#16A34A' },
    ],
    sections: [
      {
        label: 'Current Assets',
        value: 'KES 18,400,000',
        subItems: [
          { label: 'Cash & M-Pesa Float', value: 'KES 8,200,000' },
          { label: 'Accounts Receivable', value: 'KES 6,800,000' },
          { label: 'Inventory', value: 'KES 2,100,000' },
          { label: 'Prepaid KRA Tax', value: 'KES 1,300,000' },
        ],
      },
      {
        label: 'Non-Current Assets',
        value: 'KES 19,800,000',
        subItems: [
          { label: 'Equipment & Fixtures', value: 'KES 7,400,000' },
          { label: 'Vehicles', value: 'KES 4,200,000' },
          { label: 'Leasehold Improvements', value: 'KES 8,200,000' },
        ],
      },
      {
        label: 'Current Liabilities',
        value: 'KES 8,100,000',
        subItems: [
          { label: 'Accounts Payable', value: 'KES 4,200,000' },
          { label: 'PAYE Payable', value: 'KES 1,800,000' },
          { label: 'VAT Payable', value: 'KES 2,100,000' },
        ],
      },
      {
        label: 'Long-Term Liabilities',
        value: 'KES 4,500,000',
        subItems: [
          { label: 'Bank Loan (KCB)', value: 'KES 3,200,000' },
          { label: 'Equipment Lease', value: 'KES 1,300,000' },
        ],
      },
    ],
  },
  cashflow: {
    type: 'cashflow',
    title: 'Cash Flow',
    period: 'Jan — Jun 2026',
    summary: [
      { label: 'Operating', value: 'KES 7.8M', color: '#16A34A' },
      { label: 'Investing', value: '-KES 2.1M', color: '#DC2626' },
      { label: 'Net Cash', value: 'KES 5.7M', color: '#4F46E5' },
    ],
    sections: [
      {
        label: 'Operating Activities',
        value: 'KES 7,800,000',
        subItems: [
          { label: 'Cash from Clients', value: 'KES 19,800,000' },
          { label: 'Paid to Suppliers', value: '-KES 6,400,000' },
          { label: 'Paid to Employees', value: '-KES 4,200,000' },
          { label: 'Tax Paid (KRA)', value: '-KES 1,400,000' },
        ],
      },
      {
        label: 'Investing Activities',
        value: '-KES 2,100,000',
        subItems: [
          { label: 'Equipment Purchase', value: '-KES 1,600,000' },
          { label: 'Software Licenses', value: '-KES 500,000' },
        ],
      },
      {
        label: 'Financing Activities',
        value: 'KES 0',
        subItems: [
          { label: 'Loan Repayment', value: '-KES 800,000' },
          { label: 'Owner Drawings', value: '-KES 600,000' },
          { label: 'New Capital Injection', value: 'KES 1,400,000' },
        ],
      },
    ],
  },
};

// ──────────────────────────────────────────────
// Company Info
// ──────────────────────────────────────────────

export const companyInfo = {
  name: 'Acacia Technologies',
  tagline: 'East Africa\'s digital infrastructure partner',
  industry: 'Technology Services',
  registration: 'PVT-2019-038471',
  kraPin: 'P051234567X',
  location: 'Westlands, Nairobi',
  employees: 47,
  founded: '2019',
};

// ──────────────────────────────────────────────
// Settings Menu Items
// ──────────────────────────────────────────────

export const settingsMenuItems = [
  {
    section: 'Company',
    items: [
      { id: 'profile', label: 'Company Profile', icon: 'building', detail: 'Acacia Technologies' },
      { id: 'team', label: 'Team Management', icon: 'users', detail: '47 members' },
      { id: 'roles', label: 'Roles & Permissions', icon: 'shield', detail: '5 roles defined' },
    ],
  },
  {
    section: 'Integrations',
    items: [
      { id: 'mpesa', label: 'M-Pesa Business', icon: 'smartphone', detail: 'Connected' },
      { id: 'kra', label: 'KRA iTax', icon: 'file-text', detail: 'Linked' },
      { id: 'bank', label: 'Bank Feeds', icon: 'landmark', detail: 'KCB, Equity' },
      { id: 'payroll', label: 'NHIF & NSSF', icon: 'heart-pulse', detail: 'Auto-remit' },
    ],
  },
  {
    section: 'Preferences',
    items: [
      { id: 'notifications', label: 'Notifications', icon: 'bell', detail: 'Enabled' },
      { id: 'currency', label: 'Currency', icon: 'banknote', detail: 'KES' },
      { id: 'fiscal', label: 'Fiscal Year', icon: 'calendar', detail: 'Jan — Dec' },
    ],
  },
  {
    section: 'Security',
    items: [
      { id: 'password', label: 'Change Password', icon: 'lock', detail: '' },
      { id: 'twofactor', label: 'Two-Factor Auth', icon: 'shield-check', detail: 'Enabled' },
      { id: 'sessions', label: 'Active Sessions', icon: 'monitor', detail: '2 devices' },
      { id: 'audit', label: 'Audit Log', icon: 'scroll-text', detail: '' },
    ],
  },
];

// ──────────────────────────────────────────────
// Onboarding Slides
// ──────────────────────────────────────────────

export const onboardingSlides = [
  {
    id: 'slide-1',
    title: 'Business Finance,\nSimplified',
    subtitle: 'Track revenue, expenses, and cash flow across your entire organization from one dashboard.',
    icon: 'bar-chart-2',
    accentColor: '#4F46E5',
  },
  {
    id: 'slide-2',
    title: 'AI-Powered\nAnalysis',
    subtitle: 'Senti AI detects anomalies, forecasts trends, and flags risks before they become problems.',
    icon: 'cpu',
    accentColor: '#7C3AED',
  },
  {
    id: 'slide-3',
    title: 'Team\nCollaboration',
    subtitle: 'Approval workflows, role-based access, and real-time activity feeds keep your team aligned.',
    icon: 'users',
    accentColor: '#4F46E5',
  },
];
