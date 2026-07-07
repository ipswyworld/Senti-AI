// ──────────────────────────────────────────
// Senti Institutional — Mock Data
// ──────────────────────────────────────────

export const INSTITUTION = {
  name: "National Bank of Commerce",
  shortName: "NBC",
  country: "Kenya",
  license: "CBK/L-0042",
  tier: "Tier 1",
};

// ─── Dashboard KPIs ──────────────────────
export const dashboardKPIs = [
  { id: "aum", label: "Total AUM", value: "KES 12.4B", change: "+3.2%", trend: "up", period: "vs last quarter" },
  { id: "txns", label: "Daily Transactions", value: "1,247", change: "+12%", trend: "up", period: "vs yesterday" },
  { id: "positions", label: "Active Positions", value: "89", change: "-2", trend: "down", period: "vs last week" },
  { id: "risk", label: "Risk Score", value: "72", max: 100, suffix: "/100", change: "-4", trend: "down", period: "lower is better" },
  { id: "compliance", label: "Compliance Rate", value: "98.4%", change: "+0.2%", trend: "up", period: "YTD" },
  { id: "fx", label: "FX Exposure", value: "KES 2.1B", change: "+5.8%", trend: "up", period: "vs last month" },
];

export const portfolioAllocation = [
  { name: "Government Bonds", value: 38, color: "#1E293B" },
  { name: "Corporate Bonds", value: 18, color: "#475569" },
  { name: "Equities", value: 15, color: "#D97706" },
  { name: "FX Positions", value: 12, color: "#0EA5E9" },
  { name: "Money Market", value: 10, color: "#8B5CF6" },
  { name: "Real Estate", value: 7, color: "#16A34A" },
];

export const marketRates = [
  { name: "CBK Base Rate", value: "12.50%", change: "+0.25%", direction: "up" },
  { name: "91-Day T-Bill", value: "16.22%", change: "-0.08%", direction: "down" },
  { name: "Interbank Rate", value: "11.89%", change: "+0.12%", direction: "up" },
  { name: "USD/KES", value: "129.45", change: "+0.35", direction: "up" },
];

export const recentAlerts = [
  { id: 1, severity: "critical", title: "FX limit breach on USD position", time: "12 min ago", category: "Risk" },
  { id: 2, severity: "warning", title: "CBK quarterly report due in 5 days", time: "1 hr ago", category: "Compliance" },
  { id: 3, severity: "info", title: "New counterparty onboarded: Equity Group", time: "2 hrs ago", category: "Operations" },
  { id: 4, severity: "warning", title: "Liquidity ratio approaching threshold (32%)", time: "3 hrs ago", category: "Risk" },
  { id: 5, severity: "info", title: "System maintenance scheduled: 22:00 EAT", time: "4 hrs ago", category: "System" },
];

export const systemStatus = [
  { name: "Core Banking", status: "operational" },
  { name: "FX Engine", status: "operational" },
  { name: "Risk Engine", status: "operational" },
  { name: "Compliance API", status: "operational" },
  { name: "Data Feed", status: "degraded" },
];

// ─── Treasury ────────────────────────────
export const treasuryPositions = [
  { currency: "USD", flag: "🇺🇸", position: 845200000, dailyPnL: 2340000, exposure: 18.2, limit: 1000000000, utilization: 84.5 },
  { currency: "EUR", flag: "🇪🇺", position: 312600000, dailyPnL: -890000, exposure: 6.7, limit: 500000000, utilization: 62.5 },
  { currency: "GBP", flag: "🇬🇧", position: 198400000, dailyPnL: 1120000, exposure: 4.3, limit: 300000000, utilization: 66.1 },
  { currency: "UGX", flag: "🇺🇬", position: 425000000, dailyPnL: 560000, exposure: 9.2, limit: 600000000, utilization: 70.8 },
  { currency: "TZS", flag: "🇹🇿", position: 380000000, dailyPnL: -340000, exposure: 8.2, limit: 500000000, utilization: 76.0 },
  { currency: "ETB", flag: "🇪🇹", position: 156000000, dailyPnL: 780000, exposure: 3.4, limit: 300000000, utilization: 52.0 },
  { currency: "RWF", flag: "🇷🇼", position: 89000000, dailyPnL: 120000, exposure: 1.9, limit: 200000000, utilization: 44.5 },
  { currency: "ZAR", flag: "🇿🇦", position: 267000000, dailyPnL: -450000, exposure: 5.8, limit: 400000000, utilization: 66.8 },
];

export const currencyPairs = [
  { pair: "USD/KES", bid: 129.42, ask: 129.48, spread: 0.06 },
  { pair: "EUR/KES", bid: 141.20, ask: 141.28, spread: 0.08 },
  { pair: "GBP/KES", bid: 164.85, ask: 164.95, spread: 0.10 },
  { pair: "UGX/KES", bid: 0.0342, ask: 0.0344, spread: 0.0002 },
  { pair: "TZS/KES", bid: 0.0524, ask: 0.0526, spread: 0.0002 },
  { pair: "ETB/KES", bid: 2.28, ask: 2.31, spread: 0.03 },
  { pair: "RWF/KES", bid: 0.0954, ask: 0.0958, spread: 0.0004 },
  { pair: "ZAR/KES", bid: 7.12, ask: 7.16, spread: 0.04 },
];

export const maturityLadder = [
  { instrument: "91-Day T-Bill", maturity: "2026-07-18", amount: 450000000, rate: "16.22%", counterparty: "CBK" },
  { instrument: "182-Day T-Bill", maturity: "2026-09-15", amount: 320000000, rate: "16.84%", counterparty: "CBK" },
  { instrument: "Repo Agreement", maturity: "2026-06-25", amount: 180000000, rate: "12.50%", counterparty: "KCB Group" },
  { instrument: "Commercial Paper", maturity: "2026-08-01", amount: 95000000, rate: "14.20%", counterparty: "Safaricom" },
  { instrument: "364-Day T-Bill", maturity: "2026-12-10", amount: 275000000, rate: "17.15%", counterparty: "CBK" },
  { instrument: "Interbank Deposit", maturity: "2026-06-22", amount: 120000000, rate: "11.89%", counterparty: "Co-op Bank" },
];

// ─── Compliance ──────────────────────────
export const complianceStatus = [
  { label: "Policies Compliant", current: 45, total: 47, status: "warning" },
  { label: "Reports Filed", current: 12, total: 12, status: "safe" },
  { label: "Audits Pending", current: 2, total: 2, status: "warning" },
];

export const regulatoryChecklist = [
  { id: 1, requirement: "Capital Adequacy Ratio Report", authority: "CBK", status: "compliant", due: "2026-06-30", action: null },
  { id: 2, requirement: "AML/CFT Monthly Filing", authority: "CBK", status: "compliant", due: "2026-07-05", action: null },
  { id: 3, requirement: "Quarterly Liquidity Report", authority: "CBK", status: "pending", due: "2026-06-25", action: "Submit report" },
  { id: 4, requirement: "Large Exposure Returns", authority: "CBK", status: "compliant", due: "2026-07-15", action: null },
  { id: 5, requirement: "Securities Trading Report", authority: "CMA", status: "overdue", due: "2026-06-10", action: "Urgent: File now" },
  { id: 6, requirement: "Tax Compliance Certificate", authority: "KRA", status: "compliant", due: "2026-12-31", action: null },
  { id: 7, requirement: "Foreign Exchange Exposure Report", authority: "CBK", status: "compliant", due: "2026-07-10", action: null },
  { id: 8, requirement: "Customer Due Diligence Audit", authority: "CBK", status: "pending", due: "2026-07-20", action: "Schedule audit" },
  { id: 9, requirement: "Market Risk Returns", authority: "CBK", status: "compliant", due: "2026-07-15", action: null },
  { id: 10, requirement: "Insider Trading Declarations", authority: "CMA", status: "compliant", due: "2026-06-30", action: null },
  { id: 11, requirement: "IFRS 9 Compliance Report", authority: "CBK", status: "pending", due: "2026-07-01", action: "Review provisions" },
  { id: 12, requirement: "Withholding Tax Returns", authority: "KRA", status: "compliant", due: "2026-07-20", action: null },
  { id: 13, requirement: "Operational Risk Assessment", authority: "CBK", status: "compliant", due: "2026-08-15", action: null },
  { id: 14, requirement: "Investor Protection Fund Report", authority: "CMA", status: "overdue", due: "2026-06-05", action: "Urgent: File now" },
  { id: 15, requirement: "Annual Prudential Returns", authority: "CBK", status: "compliant", due: "2026-09-30", action: null },
];

export const auditTrail = [
  { id: 1, action: "Report submitted", user: "Grace Wanjiku", module: "Compliance", timestamp: "2026-06-18 14:32:10", details: "Quarterly liquidity report Q2" },
  { id: 2, action: "User role updated", user: "Admin System", module: "Administration", timestamp: "2026-06-18 13:15:42", details: "D. Kimani → Compliance Officer" },
  { id: 3, action: "FX trade executed", user: "James Ochieng", module: "Treasury", timestamp: "2026-06-18 12:48:33", details: "Buy USD 2.5M at 129.45" },
  { id: 4, action: "Risk limit updated", user: "Sarah Mwangi", module: "Risk", timestamp: "2026-06-18 11:20:15", details: "USD exposure limit → KES 1B" },
  { id: 5, action: "Login", user: "Peter Njoroge", module: "System", timestamp: "2026-06-18 10:55:08", details: "Successful login from 192.168.1.42" },
  { id: 6, action: "API key generated", user: "Admin System", module: "Administration", timestamp: "2026-06-18 10:30:22", details: "Bloomberg feed integration key" },
  { id: 7, action: "Compliance alert dismissed", user: "Grace Wanjiku", module: "Compliance", timestamp: "2026-06-18 09:45:18", details: "AML alert #4521 — false positive" },
  { id: 8, action: "Position closed", user: "James Ochieng", module: "Treasury", timestamp: "2026-06-18 09:12:55", details: "EUR/KES sell 1.2M" },
  { id: 9, action: "Stress test executed", user: "Sarah Mwangi", module: "Risk", timestamp: "2026-06-17 16:40:30", details: "Scenario: 15% KES devaluation" },
  { id: 10, action: "Report generated", user: "Grace Wanjiku", module: "Compliance", timestamp: "2026-06-17 15:22:10", details: "CBK monthly AML/CFT filing" },
  { id: 11, action: "User created", user: "Admin System", module: "Administration", timestamp: "2026-06-17 14:10:05", details: "New user: M. Wafula (Analyst)" },
  { id: 12, action: "Rate alert triggered", user: "System", module: "Treasury", timestamp: "2026-06-17 11:05:42", details: "USD/KES crossed 129.50 threshold" },
  { id: 13, action: "Counterparty added", user: "Peter Njoroge", module: "Risk", timestamp: "2026-06-17 10:30:18", details: "Equity Group Holdings PLC" },
  { id: 14, action: "Backup completed", user: "System", module: "System", timestamp: "2026-06-17 03:00:00", details: "Daily automated backup — success" },
  { id: 15, action: "Password changed", user: "James Ochieng", module: "System", timestamp: "2026-06-16 16:22:30", details: "Password updated successfully" },
  { id: 16, action: "Limit breach notification", user: "System", module: "Risk", timestamp: "2026-06-16 14:15:10", details: "USD position 84.5% of limit" },
  { id: 17, action: "Report approved", user: "Peter Njoroge", module: "Compliance", timestamp: "2026-06-16 13:50:22", details: "Capital adequacy Q2 approved" },
  { id: 18, action: "Configuration updated", user: "Admin System", module: "Administration", timestamp: "2026-06-16 11:30:00", details: "Rate refresh interval: 30s → 15s" },
  { id: 19, action: "Trade reversed", user: "James Ochieng", module: "Treasury", timestamp: "2026-06-16 10:45:15", details: "Reversed GBP buy — counterparty mismatch" },
  { id: 20, action: "Session timeout", user: "System", module: "System", timestamp: "2026-06-16 09:00:00", details: "Auto-logout: M. Wafula (30min idle)" },
];

export const reportTypes = [
  "Capital Adequacy Report",
  "Liquidity Coverage Ratio",
  "AML/CFT Filing",
  "Large Exposure Returns",
  "FX Exposure Summary",
  "Market Risk Assessment",
  "Operational Risk Report",
  "IFRS 9 Compliance",
];

// ─── Risk Management ─────────────────────
export const varMetrics = {
  oneDay: { value: "KES 48.2M", confidence: "99%", method: "Historical Simulation" },
  tenDay: { value: "KES 152.4M", confidence: "99%", method: "Monte Carlo" },
  historical: { value: "KES 41.7M", confidence: "95%", method: "Parametric" },
};

export const stressScenarios = [
  { scenario: "KES 15% Devaluation", impact: -1860000000, probability: "Low", lastRun: "2026-06-18" },
  { scenario: "Interest Rate +300bps", impact: -945000000, probability: "Medium", lastRun: "2026-06-18" },
  { scenario: "Equity Market -25%", impact: -465000000, probability: "Medium", lastRun: "2026-06-17" },
  { scenario: "Counterparty Default (Top 3)", impact: -2100000000, probability: "Very Low", lastRun: "2026-06-17" },
  { scenario: "Liquidity Crisis", impact: -780000000, probability: "Low", lastRun: "2026-06-16" },
];

export const sectorExposure = [
  { name: "Government", value: 4200, color: "#1E293B" },
  { name: "Banking", value: 2800, color: "#475569" },
  { name: "Telecom", value: 1500, color: "#D97706" },
  { name: "Manufacturing", value: 1200, color: "#0EA5E9" },
  { name: "Agriculture", value: 900, color: "#16A34A" },
  { name: "Real Estate", value: 800, color: "#8B5CF6" },
  { name: "Energy", value: 600, color: "#F43F5E" },
  { name: "Retail", value: 400, color: "#6366F1" },
];

export const limitUtilization = [
  { name: "Credit Risk", used: 78, limit: 100, color: "#D97706" },
  { name: "Market Risk", used: 62, limit: 100, color: "#0EA5E9" },
  { name: "Liquidity Risk", used: 45, limit: 100, color: "#16A34A" },
  { name: "Operational Risk", used: 31, limit: 100, color: "#8B5CF6" },
];

export const counterpartyExposure = [
  { name: "Kenya Government", rating: "B+", exposure: 4200000000, limit: 5000000000, type: "Sovereign", status: "normal" },
  { name: "KCB Group", rating: "BBB", exposure: 1250000000, limit: 1500000000, type: "Bank", status: "elevated" },
  { name: "Equity Group Holdings", rating: "BBB-", exposure: 980000000, limit: 1200000000, type: "Bank", status: "normal" },
  { name: "Safaricom PLC", rating: "BB+", exposure: 750000000, limit: 1000000000, type: "Corporate", status: "normal" },
  { name: "Co-operative Bank", rating: "BBB-", exposure: 620000000, limit: 800000000, type: "Bank", status: "normal" },
  { name: "EABL", rating: "BB", exposure: 340000000, limit: 500000000, type: "Corporate", status: "normal" },
  { name: "Standard Chartered KE", rating: "A-", exposure: 890000000, limit: 1000000000, type: "Bank", status: "elevated" },
  { name: "Uganda Government", rating: "B", exposure: 425000000, limit: 600000000, type: "Sovereign", status: "normal" },
  { name: "Tanzania Government", rating: "B", exposure: 380000000, limit: 600000000, type: "Sovereign", status: "normal" },
  { name: "Bamburi Cement", rating: "BB-", exposure: 180000000, limit: 300000000, type: "Corporate", status: "normal" },
];

export const varTrend = Array.from({ length: 30 }, (_, i) => {
  const date = new Date(2026, 4, 20 + i);
  return {
    date: date.toLocaleDateString("en-GB", { day: "2-digit", month: "short" }),
    var99: 42 + Math.sin(i / 3) * 12 + Math.random() * 5,
    var95: 32 + Math.sin(i / 3) * 8 + Math.random() * 4,
  };
});

// ─── Analytics ───────────────────────────
export const transactionVolume = Array.from({ length: 30 }, (_, i) => {
  const date = new Date(2026, 4, 20 + i);
  return {
    date: date.toLocaleDateString("en-GB", { day: "2-digit", month: "short" }),
    volume: 800 + Math.floor(Math.random() * 600) + Math.sin(i / 4) * 200,
    value: 2.1 + Math.random() * 1.8 + Math.sin(i / 5) * 0.5,
  };
});

export const revenueByProduct = [
  { product: "FX Trading", current: 245, previous: 218 },
  { product: "Treasury Bonds", current: 189, previous: 201 },
  { product: "Money Market", current: 156, previous: 142 },
  { product: "Trade Finance", current: 134, previous: 119 },
  { product: "Advisory", current: 78, previous: 82 },
  { product: "Custody", current: 52, previous: 48 },
];

export const customerSegments = [
  { name: "Corporate", value: 42, color: "#1E293B" },
  { name: "SME", value: 28, color: "#475569" },
  { name: "Government", value: 18, color: "#D97706" },
  { name: "Retail HNW", value: 12, color: "#0EA5E9" },
];

export const feeIncome = Array.from({ length: 12 }, (_, i) => {
  const month = new Date(2025, 6 + i, 1);
  return {
    month: month.toLocaleDateString("en-GB", { month: "short", year: "2-digit" }),
    fees: 38 + Math.floor(Math.random() * 20) + i * 1.5,
    target: 45 + i * 1.2,
  };
});

export const analyticsKPIs = [
  { label: "Net Interest Income", current: "KES 1.24B", previous: "KES 1.18B", change: "+5.1%" },
  { label: "Fee Income", current: "KES 487M", previous: "KES 452M", change: "+7.7%" },
  { label: "Cost-to-Income Ratio", current: "42.3%", previous: "44.1%", change: "-1.8%" },
  { label: "Return on Equity", current: "18.7%", previous: "17.2%", change: "+1.5%" },
];

// ─── Administration ──────────────────────
export const users = [
  { id: 1, name: "Peter Njoroge", email: "p.njoroge@nbc.co.ke", role: "Admin", department: "IT", status: "active", lastLogin: "2026-06-18 10:55" },
  { id: 2, name: "Grace Wanjiku", email: "g.wanjiku@nbc.co.ke", role: "Compliance Officer", department: "Compliance", status: "active", lastLogin: "2026-06-18 14:32" },
  { id: 3, name: "James Ochieng", email: "j.ochieng@nbc.co.ke", role: "Treasurer", department: "Treasury", status: "active", lastLogin: "2026-06-18 12:48" },
  { id: 4, name: "Sarah Mwangi", email: "s.mwangi@nbc.co.ke", role: "Analyst", department: "Risk", status: "active", lastLogin: "2026-06-18 11:20" },
  { id: 5, name: "David Kimani", email: "d.kimani@nbc.co.ke", role: "Compliance Officer", department: "Compliance", status: "active", lastLogin: "2026-06-18 09:15" },
  { id: 6, name: "Mary Wafula", email: "m.wafula@nbc.co.ke", role: "Analyst", department: "Risk", status: "active", lastLogin: "2026-06-17 16:40" },
  { id: 7, name: "John Mutua", email: "j.mutua@nbc.co.ke", role: "Treasurer", department: "Treasury", status: "active", lastLogin: "2026-06-17 15:22" },
  { id: 8, name: "Alice Kamau", email: "a.kamau@nbc.co.ke", role: "Viewer", department: "Finance", status: "active", lastLogin: "2026-06-17 14:10" },
  { id: 9, name: "Robert Otieno", email: "r.otieno@nbc.co.ke", role: "Admin", department: "IT", status: "active", lastLogin: "2026-06-17 11:05" },
  { id: 10, name: "Nancy Chebet", email: "n.chebet@nbc.co.ke", role: "Analyst", department: "Analytics", status: "inactive", lastLogin: "2026-06-10 09:30" },
  { id: 11, name: "Michael Kiprop", email: "m.kiprop@nbc.co.ke", role: "Viewer", department: "Finance", status: "active", lastLogin: "2026-06-16 13:50" },
  { id: 12, name: "Lucy Akinyi", email: "l.akinyi@nbc.co.ke", role: "Treasurer", department: "Treasury", status: "active", lastLogin: "2026-06-16 10:45" },
  { id: 13, name: "Charles Wekesa", email: "c.wekesa@nbc.co.ke", role: "Compliance Officer", department: "Compliance", status: "active", lastLogin: "2026-06-15 16:20" },
  { id: 14, name: "Diana Nyambura", email: "d.nyambura@nbc.co.ke", role: "Analyst", department: "Risk", status: "suspended", lastLogin: "2026-06-01 11:00" },
  { id: 15, name: "Brian Kiptoo", email: "b.kiptoo@nbc.co.ke", role: "Viewer", department: "Operations", status: "active", lastLogin: "2026-06-16 09:00" },
];

export const roles = [
  { name: "Admin", count: 2, permissions: ["Full system access", "User management", "Configuration", "API keys", "Audit logs"] },
  { name: "Treasurer", count: 3, permissions: ["Treasury operations", "FX trading", "Position management", "Report viewing"] },
  { name: "Compliance Officer", count: 3, permissions: ["Compliance management", "Report filing", "Audit review", "Alert management"] },
  { name: "Analyst", count: 4, permissions: ["Analytics viewing", "Risk assessment", "Report generation", "Data export"] },
  { name: "Viewer", count: 3, permissions: ["Read-only dashboard", "Report viewing", "Basic analytics"] },
];

export const apiKeys = [
  { id: 1, name: "Bloomberg Feed", scope: "Market Data", key: "sk_live_nbc_blm_****7x2f", created: "2026-03-15", lastUsed: "2026-06-18 14:30", status: "active" },
  { id: 2, name: "Reuters Terminal", scope: "Market Data", key: "sk_live_nbc_rtr_****9k4m", created: "2026-01-20", lastUsed: "2026-06-18 14:28", status: "active" },
  { id: 3, name: "CBK API", scope: "Regulatory", key: "sk_live_nbc_cbk_****3p8n", created: "2026-02-10", lastUsed: "2026-06-18 12:00", status: "active" },
  { id: 4, name: "SWIFT Gateway", scope: "Payments", key: "sk_live_nbc_swt_****5j1q", created: "2025-11-05", lastUsed: "2026-06-18 13:45", status: "active" },
  { id: 5, name: "Mpesa B2B", scope: "Payments", key: "sk_live_nbc_mps_****2r6w", created: "2026-04-22", lastUsed: "2026-06-17 16:30", status: "active" },
  { id: 6, name: "Test Environment", scope: "Development", key: "sk_test_nbc_dev_****8t3v", created: "2026-05-01", lastUsed: "2026-06-15 10:00", status: "revoked" },
];

export const systemConfig = {
  rateRefreshInterval: "15 seconds",
  sessionTimeout: "30 minutes",
  maxLoginAttempts: 5,
  passwordExpiry: "90 days",
  mfaRequired: true,
  apiRateLimit: "1000 req/min",
  dataRetention: "7 years",
  backupFrequency: "Daily at 03:00 EAT",
  integrations: [
    { name: "Core Banking (T24)", status: "connected", endpoint: "https://core.nbc.co.ke/api/v2" },
    { name: "SWIFT Network", status: "connected", endpoint: "https://swift.nbc.co.ke/gateway" },
    { name: "CBK Reporting", status: "connected", endpoint: "https://api.centralbank.go.ke/v1" },
    { name: "Bloomberg Terminal", status: "connected", endpoint: "wss://feeds.bloomberg.com/nbc" },
    { name: "Mpesa Gateway", status: "connected", endpoint: "https://api.safaricom.co.ke/mpesa/b2b" },
  ],
};

// ─── Utility formatters ──────────────────
export function formatKES(value, options = {}) {
  const abs = Math.abs(value);
  const sign = value < 0 ? "-" : "";
  const prefix = options.prefix ?? "KES ";

  if (abs >= 1e9) return `${sign}${prefix}${(abs / 1e9).toFixed(1)}B`;
  if (abs >= 1e6) return `${sign}${prefix}${(abs / 1e6).toFixed(1)}M`;
  if (abs >= 1e3) return `${sign}${prefix}${(abs / 1e3).toFixed(0)}K`;
  return `${sign}${prefix}${abs.toLocaleString()}`;
}

export function formatNumber(value) {
  return value.toLocaleString("en-KE");
}
