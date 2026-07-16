// ui/web/developer/DeveloperPage.tsx
import React from 'react';
import { UIBlockFeed, UIBlock } from '../index';

export function DeveloperPage() {
  const developerBlocks: UIBlock[] = [
    {
      kind: 'metric',
      label: 'API Request Latency (Avg)',
      value: 124.0, // ms
      delta_pct: -4.2, // -4.2% decrease is positive!
    },
    {
      kind: 'form',
      title: 'Configure Webhook Endpoint & Event Subscriptions',
      submit_action_ref: 'api.v2.developer.webhook_save',
      fields: [
        {
          key: 'target_url',
          label: 'Webhook Destination URL',
          field_type: 'text',
          required: true,
          options: null,
        },
        {
          key: 'event_type',
          label: 'Event Type Subscription',
          field_type: 'select',
          required: true,
          options: [
            'mpesa.payment_received',
            'mpesa.payment_failed',
            'gl.account_reconciled',
            'ocr.bookkeeping_success',
            'capital_adequacy.breached',
            'whatsapp.template_sent',
          ],
        },
        {
          key: 'enable_signature_verification',
          label: 'Enable Signature Verification',
          field_type: 'boolean',
          required: false,
          options: null,
        },
      ],
    },
    {
      kind: 'table',
      title: 'Recent Webhook Simulator Delivery History (8 Event Types)',
      columns: ['event_id', 'event_type', 'status_code', 'delivered_at', 'delivery_attempts'],
      rows: [
        { event_id: 'evt_9021', event_type: 'mpesa.payment_received', status_code: 200, delivered_at: '2026-07-14 12:44:00', delivery_attempts: 1 },
        { event_id: 'evt_9020', event_type: 'ocr.bookkeeping_success', status_code: 201, delivered_at: '2026-07-14 12:35:12', delivery_attempts: 1 },
        { event_id: 'evt_9019', event_type: 'capital_adequacy.breached', status_code: 500, delivered_at: '2026-07-14 11:20:00', delivery_attempts: 3 },
        { event_id: 'evt_9018', event_type: 'whatsapp.template_sent', status_code: 200, delivered_at: '2026-07-14 10:15:45', delivery_attempts: 1 },
      ],
    },
  ];

  return (
    <div style={styles.page}>
      <header style={styles.header}>
        <h1 style={styles.heading}>Senti Developer Dashboard</h1>
        <p style={styles.subheading}>Manage API keys, webhooks, simulator integrations, and credentials.</p>
      </header>
      <main style={styles.content}>
        <UIBlockFeed blocks={developerBlocks} />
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
export default DeveloperPage;
