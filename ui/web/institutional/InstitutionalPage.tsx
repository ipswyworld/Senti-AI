// ui/web/institutional/InstitutionalPage.tsx
import React from 'react';
import { UIBlockFeed, UIBlock } from '../index';

export function InstitutionalPage() {
  const institutionalBlocks: UIBlock[] = [
    {
      kind: 'metric',
      label: 'CBK Basel III Total Capital Adequacy Ratio (CAR)',
      value: 18.4, // %
      delta_pct: 1.2,
    },
    {
      kind: 'metric',
      label: 'Core Tier 1 Capital Ratio',
      value: 14.8, // %
      delta_pct: 0.5,
    },
    {
      kind: 'form',
      title: 'CBK Basel III Capital Adequacy Calculator',
      submit_action_ref: 'api.v2.institutional.capital_adequacy.calculate',
      fields: [
        {
          key: 'tier1_capital',
          label: 'Tier 1 Core Capital (KES)',
          field_type: 'number',
          required: true,
          options: null,
        },
        {
          key: 'tier2_capital',
          label: 'Tier 2 Supplementary Capital (KES)',
          field_type: 'number',
          required: true,
          options: null,
        },
        {
          key: 'rwa',
          label: 'Risk-Weighted Assets (RWA) (KES)',
          field_type: 'number',
          required: true,
          options: null,
        },
        {
          key: 'regulatory_min',
          label: 'Regulatory Minimum CAR Threshold (%)',
          field_type: 'select',
          required: true,
          options: ['10.5%', '12.0%', '14.5%'],
        },
      ],
    },
    {
      kind: 'table',
      title: 'Regulatory Risk Weights & Tier-Based Asset Classifications',
      columns: ['asset_class', 'book_value_kes', 'risk_weight', 'weighted_value_kes'],
      rows: [
        { asset_class: 'Government Securities (Treasury Bills)', book_value_kes: 50000000, risk_weight: '0%', weighted_value_kes: 0 },
        { asset_class: 'Cash & Balances with CBK', book_value_kes: 12000000, risk_weight: '0%', weighted_value_kes: 0 },
        { asset_class: 'Loans to Public Sector Entities', book_value_kes: 35000000, risk_weight: '20%', weighted_value_kes: 7000000 },
        { asset_class: 'Commercial Mortgages (Property)', book_value_kes: 85000000, risk_weight: '50%', weighted_value_kes: 42500000 },
        { asset_class: 'Unsecured Loans & Credit Cards', book_value_kes: 40000000, risk_weight: '100%', weighted_value_kes: 40000000 },
      ],
    },
  ];

  return (
    <div style={styles.page}>
      <header style={styles.header}>
        <h1 style={styles.heading}>Senti Institutional Portal</h1>
        <p style={styles.subheading}>Capital adequacy monitoring, risk weighting, and CBK Basel III regulatory compliance audit trails.</p>
      </header>
      <main style={styles.content}>
        <UIBlockFeed blocks={institutionalBlocks} />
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
export default InstitutionalPage;
