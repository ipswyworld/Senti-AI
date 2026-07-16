// ui/web/marketplace/MarketplacePage.tsx
import React from 'react';
import { UIBlockFeed, UIBlock } from '../index';

export function MarketplacePage() {
  const marketplaceBlocks: UIBlock[] = [
    {
      kind: 'table',
      title: 'Active Payment Links & Developer Extensions Marketplace',
      columns: ['extension_name', 'category', 'price_kes', 'developer', 'rating'],
      rows: [
        { extension_name: 'M-Pesa Auto-Stk Push Link', category: 'Payment Links', price_kes: '15,000 /yr', developer: 'Senti Core', rating: '4.9 ⭐' },
        { extension_name: 'JENGA Bank Account Synchronizer', category: 'Open Banking', price_kes: '24,000 /yr', developer: 'Equity Devs', rating: '4.7 ⭐' },
        { extension_name: 'Tesseract OCR Bookkeeping Pipeline', category: 'OCR Automation', price_kes: '8,000 /mo', developer: 'Cognitive AI', rating: '4.8 ⭐' },
        { extension_name: 'WhatsApp Business Templates Dispatcher', category: 'Messaging', price_kes: 'Free tier', developer: 'Senti Core', rating: '4.9 ⭐' },
      ],
    },
    {
      kind: 'form',
      title: 'Generate Instant Order Payment Link (M-Pesa Fulfillment)',
      submit_action_ref: 'api.v2.marketplace.payment_link.generate',
      fields: [
        {
          key: 'customer_phone',
          label: 'Customer Phone Number (M-Pesa)',
          field_type: 'text',
          required: true,
          options: null,
        },
        {
          key: 'extension_id',
          label: 'Select Extension to Purchase',
          field_type: 'select',
          required: true,
          options: [
            'M-Pesa Auto-Stk Push Link',
            'JENGA Bank Account Synchronizer',
            'Tesseract OCR Bookkeeping Pipeline',
            'WhatsApp Business Templates Dispatcher',
          ],
        },
        {
          key: 'amount_override',
          label: 'Override Price (KES - Optional)',
          field_type: 'number',
          required: false,
          options: null,
        },
      ],
    },
    {
      kind: 'chart',
      title: 'Marketplace Integration Sales Share (Pie Chart)',
      chart_type: 'pie',
      series_keys: ['sales_share'],
      points: [
        { label: 'Payment Links', sales_share: 45 },
        { label: 'Open Banking', sales_share: 25 },
        { label: 'OCR Automation', sales_share: 20 },
        { label: 'Messaging', sales_share: 10 },
      ],
    },
  ];

  return (
    <div style={styles.page}>
      <header style={styles.header}>
        <h1 style={styles.heading}>Senti Integration Marketplace</h1>
        <p style={styles.subheading}>Enhance your workspace with native plug-and-play finance connectors.</p>
      </header>
      <main style={styles.content}>
        <UIBlockFeed blocks={marketplaceBlocks} />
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
export default MarketplacePage;
