// ui/web/business/BusinessPage.tsx
import React from 'react';
import { UIBlockFeed, UIBlock } from '../index';

export function BusinessPage() {
  const businessBlocks: UIBlock[] = [
    {
      kind: 'metric',
      label: 'M-Pesa Sandbox Revenue (Today)',
      value: 125400.0,
      delta_pct: 8.7,
    },
    {
      kind: 'spreadsheet',
      title: 'Monthly GL Reconciliation & Budget Allocation',
      headers: ['A', 'B', 'C', 'D'],
      cells: [
        ['Category', 'Budget Limit', 'Spent (YTD)', 'Remaining'],
        ['Staff Expenses', '500000', '320000', '=B2-C2'],
        ['Office Rent', '120000', '120000', '=B3-C3'],
        ['Marketing', '300000', '145000', '=B4-C4'],
        ['Total', '=SUM(B2:B4)', '=SUM(C2:C4)', '=SUM(D2:D4)'],
      ],
    },
    {
      kind: 'table',
      title: 'Supplier Accounts Payable (AP) Aging Breakdown',
      columns: ['supplier_name', 'current_due', 'aging_30_days', 'aging_60_days', 'aging_90_days'],
      rows: [
        { supplier_name: 'Safaricom Corporate', current_due: 45000, aging_30_days: 0, aging_60_days: 0, aging_90_days: 0 },
        { supplier_name: 'Equity Bank Kenya', current_due: 12000, aging_30_days: 8000, aging_60_days: 0, aging_90_days: 0 },
        { supplier_name: 'Kenya Power PLC', current_due: 18500, aging_30_days: 12000, aging_60_days: 4500, aging_90_days: 0 },
        { supplier_name: 'Modern Office Supplies', current_due: 0, aging_30_days: 1500, aging_60_days: 3400, aging_90_days: 9800 },
      ],
    },
    {
      kind: 'chart',
      title: 'M-Pesa Merchant Settlement Trend (Line Chart)',
      chart_type: 'line',
      series_keys: ['settled_amount', 'fee_deducted'],
      points: [
        { label: 'Jan', settled_amount: 80000, fee_deducted: 800 },
        { label: 'Feb', settled_amount: 95000, fee_deducted: 950 },
        { label: 'Mar', settled_amount: 110000, fee_deducted: 1100 },
        { label: 'Apr', settled_amount: 105000, fee_deducted: 1050 },
        { label: 'May', settled_amount: 125000, fee_deducted: 1250 },
        { label: 'Jun', settled_amount: 140000, fee_deducted: 1400 },
      ],
    },
  ];

  return (
    <div style={styles.page}>
      <header style={styles.header}>
        <h1 style={styles.heading}>Senti Business advisory</h1>
        <p style={styles.subheading}>Interactive financial workspace for corporate tenant accounts.</p>
      </header>
      <main style={styles.content}>
        <UIBlockFeed blocks={businessBlocks} />
      </main>
    </div>
  );
}

const styles = {
  page: {
    padding: '24px',
    backgroundColor: '#F8FAFC',
    minHeight: '100vh',
    fontFamily: 'system-ui, -apple-system, sans-serif',
  },
  header: {
    marginBottom: '24px',
    borderBottom: '1px solid #E2E8F0',
    paddingBottom: '16px',
  },
  heading: {
    margin: '0 0 6px 0',
    fontSize: '24px',
    color: '#0F172A',
    fontWeight: '800',
  },
  subheading: {
    margin: '0',
    fontSize: '14px',
    color: '#64748B',
  },
  content: {
    maxWidth: '800px',
    margin: '0 auto',
  },
};
export default BusinessPage;
