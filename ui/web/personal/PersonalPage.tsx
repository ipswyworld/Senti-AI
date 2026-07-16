// ui/web/personal/PersonalPage.tsx
import React from 'react';
import { UIBlockFeed, UIBlock } from '../index';

export function PersonalPage() {
  const personalBlocks: UIBlock[] = [
    {
      kind: 'metric',
      label: 'Personal Savings Balance (KES)',
      value: 84300.0,
      delta_pct: 12.3,
    },
    {
      kind: 'spreadsheet',
      title: 'Interactive Personal Budget Planner',
      headers: ['A', 'B', 'C', 'D'],
      cells: [
        ['Item', 'Expected Cost', 'Actual Cost', 'Difference'],
        ['Groceries', '15000', '16200', '=C2-B2'],
        ['Rent & Utilities', '35000', '35000', '=C3-B3'],
        ['Transport (Matatu/Fuel)', '8000', '6500', '=C4-B4'],
        ['Airtime & Internet', '4000', '3900', '=C5-B5'],
        ['Total', '=SUM(B2:B5)', '=SUM(C2:C5)', '=SUM(D2:D5)'],
      ],
    },
    {
      kind: 'chart',
      title: 'Monthly Expenditure Breakdown (Pie Chart)',
      chart_type: 'pie',
      series_keys: ['actual_spent'],
      points: [
        { label: 'Groceries', actual_spent: 16200 },
        { label: 'Rent & Utilities', actual_spent: 35000 },
        { label: 'Transport', actual_spent: 6500 },
        { label: 'Airtime', actual_spent: 3900 },
      ],
    },
  ];

  return (
    <div style={styles.page}>
      <header style={styles.header}>
        <h1 style={styles.heading}>Senti Personal Finance</h1>
        <p style={styles.subheading}>Track cashflow, budget with interactive sheets, and plan savings goals.</p>
      </header>
      <main style={styles.content}>
        <UIBlockFeed blocks={personalBlocks} />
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
export default PersonalPage;
