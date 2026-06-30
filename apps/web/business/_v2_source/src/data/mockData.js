// ─── Mock Data for SentiBiz ───

export const kpiCards = [
  {
    id: 'revenue',
    label: 'Monthly Revenue',
    value: 2420000,
    formatted: 'KES 2.42M',
    change: +12.5,
    changeLabel: 'vs last month',
    icon: 'TrendingUp',
    color: 'blue',
  },
  {
    id: 'expenses',
    label: 'Expenses',
    value: 1800000,
    formatted: 'KES 1.80M',
    change: +3.2,
    changeLabel: 'vs last month',
    icon: 'ArrowDownRight',
    color: 'amber',
  },
  {
    id: 'profit',
    label: 'Net Profit',
    value: 620000,
    formatted: 'KES 620K',
    change: +28.4,
    changeLabel: 'vs last month',
    icon: 'Wallet',
    color: 'emerald',
  },
  {
    id: 'team',
    label: 'Team Size',
    value: 24,
    formatted: '24',
    change: +2,
    changeLabel: 'new this quarter',
    icon: 'Users',
    color: 'indigo',
  },
];

export const revenueExpensesData = [
  { month: 'Jan', revenue: 1850000, expenses: 1420000 },
  { month: 'Feb', revenue: 2010000, expenses: 1550000 },
  { month: 'Mar', revenue: 1920000, expenses: 1480000 },
  { month: 'Apr', revenue: 2280000, expenses: 1650000 },
  { month: 'May', revenue: 2350000, expenses: 1720000 },
  { month: 'Jun', revenue: 2420000, expenses: 1800000 },
];

export const pendingApprovals = [
  {
    id: 1,
    type: 'expense',
    title: 'Cloud hosting upgrade — AWS',
    requester: 'Grace Muthoni',
    requesterRole: 'Lead Engineer',
    amount: 45000,
    date: '2026-06-15',
    status: 'pending',
    priority: 'high',
    description: 'Upgrade EC2 instances for production environment',
  },
  {
    id: 2,
    type: 'leave',
    title: 'Annual leave — 5 days',
    requester: 'Victor Odhiambo',
    requesterRole: 'Software Engineer',
    amount: null,
    date: '2026-06-14',
    status: 'pending',
    priority: 'medium',
    description: 'Family vacation July 1-5',
  },
  {
    id: 3,
    type: 'purchase',
    title: 'MacBook Pro M3 — New hire',
    requester: 'Amina Hassan',
    requesterRole: 'HR Manager',
    amount: 285000,
    date: '2026-06-13',
    status: 'pending',
    priority: 'high',
    description: 'Equipment for incoming senior developer starting July',
  },
  {
    id: 4,
    type: 'expense',
    title: 'Team building dinner',
    requester: 'Peter Njoroge',
    requesterRole: 'Operations Lead',
    amount: 32000,
    date: '2026-06-12',
    status: 'pending',
    priority: 'low',
    description: 'End of quarter team dinner at The Carnivore',
  },
  {
    id: 5,
    type: 'purchase',
    title: 'Figma Enterprise license',
    requester: 'Grace Muthoni',
    requesterRole: 'Lead Engineer',
    amount: 18500,
    date: '2026-06-11',
    status: 'pending',
    priority: 'medium',
    description: 'Annual design tool subscription for the team',
  },
];

export const historicalApprovals = [
  { id: 101, type: 'expense', title: 'Safaricom business line', requester: 'Peter Njoroge', amount: 12000, date: '2026-06-08', status: 'approved', decidedBy: 'James Kariuki', decidedDate: '2026-06-09' },
  { id: 102, type: 'leave', title: 'Sick leave — 2 days', requester: 'Faith Wanjiku', amount: null, date: '2026-06-05', status: 'approved', decidedBy: 'James Kariuki', decidedDate: '2026-06-05' },
  { id: 103, type: 'purchase', title: 'Standing desks (x4)', requester: 'Amina Hassan', amount: 96000, date: '2026-06-02', status: 'approved', decidedBy: 'James Kariuki', decidedDate: '2026-06-03' },
  { id: 104, type: 'expense', title: 'Google Workspace renewal', requester: 'David Kimani', amount: 54000, date: '2026-05-28', status: 'approved', decidedBy: 'James Kariuki', decidedDate: '2026-05-29' },
  { id: 105, type: 'leave', title: 'Compassionate leave — 3 days', requester: 'Victor Odhiambo', amount: null, date: '2026-05-25', status: 'approved', decidedBy: 'James Kariuki', decidedDate: '2026-05-25' },
  { id: 106, type: 'purchase', title: 'Office printer cartridges', requester: 'Peter Njoroge', amount: 8500, date: '2026-05-20', status: 'rejected', decidedBy: 'James Kariuki', decidedDate: '2026-05-21' },
  { id: 107, type: 'expense', title: 'Client entertainment', requester: 'James Kariuki', amount: 25000, date: '2026-05-18', status: 'approved', decidedBy: 'Amina Hassan', decidedDate: '2026-05-18' },
  { id: 108, type: 'purchase', title: 'USB-C docking stations (x6)', requester: 'Grace Muthoni', amount: 42000, date: '2026-05-15', status: 'rejected', decidedBy: 'James Kariuki', decidedDate: '2026-05-16' },
];

export const teamMembers = [
  { id: 1, name: 'James Kariuki', role: 'Managing Director', department: 'Management', email: 'james@acaciatech.co.ke', status: 'active', initials: 'JK', joined: '2019-03-01' },
  { id: 2, name: 'Grace Muthoni', role: 'Lead Engineer', department: 'Engineering', email: 'grace@acaciatech.co.ke', status: 'active', initials: 'GM', joined: '2019-06-15' },
  { id: 3, name: 'Victor Odhiambo', role: 'Software Engineer', department: 'Engineering', email: 'victor@acaciatech.co.ke', status: 'active', initials: 'VO', joined: '2020-01-10' },
  { id: 4, name: 'Amina Hassan', role: 'HR & Finance Manager', department: 'Finance', email: 'amina@acaciatech.co.ke', status: 'active', initials: 'AH', joined: '2019-09-01' },
  { id: 5, name: 'Peter Njoroge', role: 'Operations Lead', department: 'Operations', email: 'peter@acaciatech.co.ke', status: 'away', initials: 'PN', joined: '2020-04-20' },
  { id: 6, name: 'Faith Wanjiku', role: 'Frontend Developer', department: 'Engineering', email: 'faith@acaciatech.co.ke', status: 'active', initials: 'FW', joined: '2021-02-01' },
  { id: 7, name: 'David Kimani', role: 'DevOps Engineer', department: 'Engineering', email: 'david@acaciatech.co.ke', status: 'active', initials: 'DK', joined: '2021-08-15' },
  { id: 8, name: 'Sarah Achieng', role: 'Finance Analyst', department: 'Finance', email: 'sarah@acaciatech.co.ke', status: 'active', initials: 'SA', joined: '2022-01-10' },
];

export const activityFeed = [
  { id: 1, user: 'Grace Muthoni', action: 'submitted an expense report', target: 'Cloud hosting upgrade', time: '2 hours ago', icon: 'FileText' },
  { id: 2, user: 'Amina Hassan', action: 'processed payroll for', target: 'May 2026', time: '1 day ago', icon: 'CreditCard' },
  { id: 3, user: 'David Kimani', action: 'updated project budget for', target: 'Mobile App v2', time: '2 days ago', icon: 'PenLine' },
  { id: 4, user: 'Victor Odhiambo', action: 'requested leave for', target: 'July 1-5', time: '3 days ago', icon: 'Calendar' },
  { id: 5, user: 'Peter Njoroge', action: 'approved vendor payment to', target: 'Safaricom Business', time: '4 days ago', icon: 'CheckCircle' },
];

export const plData = {
  revenue: [
    { label: 'Software Licensing Revenue', amount: 1450000 },
    { label: 'Consulting & Professional Services', amount: 620000 },
    { label: 'Maintenance & Support Contracts', amount: 280000 },
    { label: 'Training & Workshops', amount: 70000 },
  ],
  cogs: [
    { label: 'Cloud Infrastructure (AWS/Azure)', amount: 185000 },
    { label: 'Third-party API Subscriptions', amount: 45000 },
    { label: 'Technical Support Staff', amount: 120000 },
  ],
  operatingExpenses: [
    { label: 'Salaries & Wages', amount: 890000 },
    { label: 'Office Rent — Westlands', amount: 180000 },
    { label: 'Marketing & Business Development', amount: 95000 },
    { label: 'Insurance & Legal', amount: 42000 },
    { label: 'Utilities & Internet', amount: 28000 },
    { label: 'Equipment & Maintenance', amount: 35000 },
    { label: 'Travel & Entertainment', amount: 55000 },
    { label: 'Professional Development', amount: 25000 },
  ],
  otherIncome: [
    { label: 'Interest Income', amount: 12000 },
    { label: 'Foreign Exchange Gains', amount: 8000 },
  ],
  taxes: [
    { label: 'Corporate Income Tax (30%)', amount: 186000 },
  ],
};

export const monthlyTrend = [
  { month: 'Jan', revenue: 1850000, netIncome: 320000 },
  { month: 'Feb', revenue: 2010000, netIncome: 380000 },
  { month: 'Mar', revenue: 1920000, netIncome: 340000 },
  { month: 'Apr', revenue: 2280000, netIncome: 480000 },
  { month: 'May', revenue: 2350000, netIncome: 510000 },
  { month: 'Jun', revenue: 2420000, netIncome: 620000 },
];

export const payrollEmployees = [
  { id: 1, name: 'James Kariuki', role: 'Managing Director', gross: 450000, paye: 115350, nhif: 1700, nssf: 2160, shif: 12150 },
  { id: 2, name: 'Grace Muthoni', role: 'Lead Engineer', gross: 320000, paye: 75750, nhif: 1700, nssf: 2160, shif: 8640 },
  { id: 3, name: 'Victor Odhiambo', role: 'Software Engineer', gross: 180000, paye: 33150, nhif: 1700, nssf: 2160, shif: 4860 },
  { id: 4, name: 'Amina Hassan', role: 'HR & Finance Manager', gross: 250000, paye: 54450, nhif: 1700, nssf: 2160, shif: 6750 },
  { id: 5, name: 'Peter Njoroge', role: 'Operations Lead', gross: 200000, paye: 39150, nhif: 1700, nssf: 2160, shif: 5400 },
  { id: 6, name: 'Faith Wanjiku', role: 'Frontend Developer', gross: 160000, paye: 27150, nhif: 1700, nssf: 2160, shif: 4320 },
  { id: 7, name: 'David Kimani', role: 'DevOps Engineer', gross: 170000, paye: 30150, nhif: 1700, nssf: 2160, shif: 4590 },
  { id: 8, name: 'Sarah Achieng', role: 'Finance Analyst', gross: 140000, paye: 21150, nhif: 1700, nssf: 2160, shif: 3780 },
];

export const payrollHistory = [
  { month: 'June 2026', status: 'pending', totalGross: 1870000, totalNet: 1402640, employees: 8, processedDate: null },
  { month: 'May 2026', status: 'completed', totalGross: 1870000, totalNet: 1402640, employees: 8, processedDate: '2026-05-28' },
  { month: 'April 2026', status: 'completed', totalGross: 1820000, totalNet: 1365640, employees: 8, processedDate: '2026-04-28' },
  { month: 'March 2026', status: 'completed', totalGross: 1820000, totalNet: 1365640, employees: 8, processedDate: '2026-03-27' },
  { month: 'February 2026', status: 'completed', totalGross: 1750000, totalNet: 1313140, employees: 7, processedDate: '2026-02-27' },
  { month: 'January 2026', status: 'completed', totalGross: 1750000, totalNet: 1313140, employees: 7, processedDate: '2026-01-28' },
];

export const chatConversations = [
  {
    id: 1,
    title: 'P&L Analysis — Q2 2026',
    messages: [
      { role: 'user', content: 'Can you analyze our P&L for Q2 2026 and highlight areas of concern?' },
      { role: 'assistant', content: 'Looking at Acacia Technologies\' Q2 2026 financials:\n\n**Revenue: KES 7.05M** (+15% QoQ)\n- Software licensing grew 18% — strong product-market fit\n- Consulting held steady at KES 1.86M\n\n**Areas of Concern:**\n1. **Cloud costs** rose 22% while revenue grew 15% — you\'re scaling infrastructure faster than revenue\n2. **Travel & entertainment** at KES 165K is high for a 24-person company — consider tighter per-trip budgets\n3. **COGS margin** dropped from 82% to 79.5% — the API subscription costs are eating into margins\n\n**Recommendation:** Negotiate volume pricing with AWS. Your current spend qualifies for Enterprise Discount Program.' },
    ],
    timestamp: '2 hours ago',
  },
  {
    id: 2,
    title: 'Tax Optimization Strategy',
    messages: [
      { role: 'user', content: 'What tax optimization strategies should we consider for Acacia Technologies?' },
      { role: 'assistant', content: 'Here are tax-efficient strategies for Acacia Technologies under Kenyan tax law:\n\n**1. Capital Allowances (Income Tax Act, Cap 470)**\n- Your equipment purchases qualify for 100% investment deduction in Year 1\n- The MacBook Pro purchases (KES 285K) can be fully deducted\n\n**2. R&D Expense Deductions**\n- Software development labor (4 engineers) qualifies as R&D\n- Potential deduction: ~KES 3.5M annually\n\n**3. Pension Contributions**\n- Employer pension contributions up to KES 20,000/month per employee are tax-deductible\n- Currently you\'re only doing NSSF statutory — consider a private pension scheme\n\n**4. Export Processing Zone Benefits**\n- If 80%+ revenue is from exports, EPZ status gives 10-year tax holiday\n- Worth exploring given your software licensing model\n\n**Estimated Annual Tax Savings: KES 450K - 800K**' },
    ],
    timestamp: '1 day ago',
  },
  {
    id: 3,
    title: 'Payroll Compliance Check',
    messages: [
      { role: 'user', content: 'Are our payroll deductions compliant with 2026 Kenyan regulations?' },
      { role: 'assistant', content: 'I\'ve reviewed your payroll against current 2026 Kenyan regulations:\n\n**✅ Compliant:**\n- PAYE calculations follow current tax bands correctly\n- NSSF Tier I & II contributions at KES 2,160 (correct)\n- NHIF rates applied correctly per salary band\n\n**⚠️ Action Required:**\n- **SHIF (Social Health Insurance Fund):** The new 2.75% rate is correctly applied, but ensure you\'ve registered with SHA (Social Health Authority)\n- **Housing Levy:** At 1.5% of gross, you need to add this deduction. Currently missing from your payroll\n- **NITA Levy:** KES 50 per employee/month — ensure this is being remitted\n\n**Missing Deduction Impact:**\nHousing Levy: ~KES 28,050/month across all 8 employees\n\nI recommend updating the payroll template before the June run.' },
    ],
    timestamp: '3 days ago',
  },
];

export const formulaSuggestions = [
  { label: 'Gross Profit Margin', formula: '(Revenue - COGS) / Revenue × 100', result: '85.5%' },
  { label: 'Operating Margin', formula: 'Operating Income / Revenue × 100', result: '33.3%' },
  { label: 'Net Profit Margin', formula: 'Net Income / Revenue × 100', result: '25.6%' },
  { label: 'Burn Rate', formula: 'Total Expenses / Months', result: 'KES 1.8M/mo' },
  { label: 'Revenue per Employee', formula: 'Revenue / Headcount', result: 'KES 100.8K' },
  { label: 'Quick Ratio', formula: '(Cash + Receivables) / Current Liabilities', result: '2.4' },
];

export const integrations = [
  { id: 'mpesa', name: 'M-Pesa Business', description: 'Receive payments and send disbursements via M-Pesa', status: 'connected', icon: 'Smartphone', lastSync: '2 minutes ago' },
  { id: 'kcb', name: 'KCB Bank Feed', description: 'Auto-import transactions from your KCB business account', status: 'connected', icon: 'Building2', lastSync: '1 hour ago' },
  { id: 'kra', name: 'KRA iTax', description: 'Auto-file VAT returns and access tax compliance tools', status: 'connected', icon: 'FileCheck', lastSync: '3 days ago' },
  { id: 'equity', name: 'Equity Bank', description: 'Connect your Equity business account for reconciliation', status: 'disconnected', icon: 'Building', lastSync: null },
  { id: 'sage', name: 'Sage Accounting', description: 'Sync invoices and expenses with Sage', status: 'disconnected', icon: 'BookOpen', lastSync: null },
];

export const formatKES = (amount) => {
  if (amount === null || amount === undefined) return '—';
  return `KES ${amount.toLocaleString('en-KE')}`;
};

export const formatCompactKES = (amount) => {
  if (amount >= 1000000) return `KES ${(amount / 1000000).toFixed(1)}M`;
  if (amount >= 1000) return `KES ${(amount / 1000).toFixed(0)}K`;
  return `KES ${amount}`;
};
