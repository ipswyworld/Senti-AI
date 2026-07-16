// ui/web/landing/LandingPage.tsx
import React from 'react';
import { UIBlockFeed, UIBlock } from '../index';

export function LandingPage() {
  const landingBlocks: UIBlock[] = [
    {
      kind: 'form',
      title: 'Calculate Your Senti Plan & Request Sandbox Access',
      submit_action_ref: 'api.v2.landing.sandbox_request',
      fields: [
        {
          key: 'full_name',
          label: 'Your Name',
          field_type: 'text',
          required: true,
          options: null,
        },
        {
          key: 'expected_monthly_volume',
          label: 'Estimated M-Pesa Monthly Transaction Volume (KES)',
          field_type: 'select',
          required: true,
          options: ['Under 1M', '1M - 10M', '10M - 50M', 'Over 50M'],
        },
        {
          key: 'subscribe_newsletter',
          label: 'Receive Weekly Market Analysis & Payslip Notifications',
          field_type: 'boolean',
          required: false,
          options: null,
        },
      ],
    },
    {
      kind: 'table',
      title: 'Current Senti Platform Rates & Transaction Fees',
      columns: ['channel', 'incoming_fee', 'outgoing_fee', 'settlement_time'],
      rows: [
        { channel: 'M-Pesa Consumer Link', incoming_fee: '0.5%', outgoing_fee: '1.2%', settlement_time: 'Real-time' },
        { channel: 'Equity Bank JENGA', incoming_fee: 'Free', outgoing_fee: 'KES 50 flat', settlement_time: '15 mins' },
        { channel: 'Airtel Money Link', incoming_fee: '0.8%', outgoing_fee: '1.0%', settlement_time: 'Real-time' },
        { channel: 'Pesalink Transfer', incoming_fee: 'KES 20 flat', outgoing_fee: 'KES 35 flat', settlement_time: 'Real-time' },
      ],
    },
  ];

  return (
    <div style={styles.page}>
      <header style={styles.header}>
        <h1 style={styles.heading}>Welcome to Senti V2</h1>
        <p style={styles.subheading}>The leading financial automation runtime engine for East Africa.</p>
      </header>
      <main style={styles.content}>
        <UIBlockFeed blocks={landingBlocks} />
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
    textAlign: 'center' as const,
  },
  heading: {
    margin: '0 0 6px 0',
    fontSize: '28px',
    color: '#0F172A',
    fontWeight: '800',
  },
  subheading: {
    margin: '0',
    fontSize: '15px',
    color: '#64748B',
  },
  content: {
    maxWidth: '800px',
    margin: '0 auto',
  },
};
export default LandingPage;
