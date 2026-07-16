// ui/web/superadmin/SuperAdminPage.tsx
import React from 'react';
import { UIBlockFeed, UIBlock } from '../index';

export function SuperAdminPage() {
  const superAdminBlocks: UIBlock[] = [
    {
      kind: 'metric',
      label: 'Global Daily Settled Volume (KES)',
      value: 4589000.5,
      delta_pct: 15.6,
    },
    {
      kind: 'form',
      title: 'Global System Configurations & Risk Limits',
      submit_action_ref: 'api.v2.superadmin.config.save',
      fields: [
        {
          key: 'max_daily_mpesa_limit',
          label: 'Max Daily M-Pesa Merchant Settlement (KES)',
          field_type: 'number',
          required: true,
          options: null,
        },
        {
          key: 'enable_sandbox_auto_reset',
          label: 'Enable Automated Sandbox Reset (Every 24h)',
          field_type: 'boolean',
          required: true,
          options: null,
        },
        {
          key: 'default_regulatory_regime',
          label: 'Default Bank Compliance Engine',
          field_type: 'select',
          required: true,
          options: ['CBK Basel III Standard', 'EU Capital Adequacy standard', 'Custom Sandbox Engine'],
        },
      ],
    },
    {
      kind: 'table',
      title: 'Tenant Accounts Registry & Compliance Status Audit Trail',
      columns: ['tenant_name', 'tier', 'status', 'registered_at', 'last_audit_passed'],
      rows: [
        { tenant_name: 'Equity Bank Group', tier: 'Tier 1', status: 'Active', registered_at: '2025-10-12', last_audit_passed: 'Yes' },
        { tenant_name: 'KCB Corporate Bank', tier: 'Tier 1', status: 'Active', registered_at: '2025-11-05', last_audit_passed: 'Yes' },
        { tenant_name: 'Cooperative Bank Kenya', tier: 'Tier 1', status: 'Active', registered_at: '2025-12-01', last_audit_passed: 'Yes' },
        { tenant_name: 'Senti Dev Sandbox Team', tier: 'Tier 3 (Sandbox)', status: 'Active', registered_at: '2026-01-10', last_audit_passed: 'N/A' },
      ],
    },
  ];

  return (
    <div style={styles.page}>
      <header style={styles.header}>
        <h1 style={styles.heading}>Senti Platform Admin Center</h1>
        <p style={styles.subheading}>Superuser control panel for global network state, tenants, and security compliance.</p>
      </header>
      <main style={styles.content}>
        <UIBlockFeed blocks={superAdminBlocks} />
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
export default SuperAdminPage;
