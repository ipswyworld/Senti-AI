// Made-up accounts for the browser tests. Shapes: apps/web/personal/src/types.ts, core/api/src/{me,countercheck}.
import type { BrowserContext, Page } from '@playwright/test';
import type { FakeApi } from './api';

export const thread = {
  thread_id: 't-1', title: 'School fees plan', thread_type: 'chat', status: 'active', message_count: 2,
  last_active_at: '2026-11-18T05:10:00Z', created_at: '2026-11-17T08:00:00Z',
};

const transactions = [
  { transaction_id: 'x-1', amount_kes: 85000, direction: 'income', category: 'salary', description: 'November salary', source: 'manual', occurred_at: '2026-11-01T06:00:00Z' },
  { transaction_id: 'x-2', amount_kes: 22000, direction: 'expense', category: 'rent', description: 'Rent', source: 'manual', occurred_at: '2026-11-02T06:00:00Z' },
  { transaction_id: 'x-3', amount_kes: 3400, direction: 'expense', category: 'food', description: 'Market', source: 'manual', occurred_at: '2026-11-15T06:00:00Z' },
];

export function personalAccount(api: FakeApi): void {
  api
    .on('GET /api/v2/auth/me', { user_hash_prefix: 'abcd1234...', tier: 'personal', mode: 'live', tenant_id: null, expires_in_secs: 3600, name_display: 'Wanjiru Kamau', member_since: '2026-01-10T00:00:00Z' })
    .on('GET /api/v2/chat/thread', [thread])
    .on('GET /api/v2/me/transactions', transactions)
    .on('GET /api/v2/me/transactions/summary', {
      month_total_expense_kes: 25400, month_total_income_kes: 85000,
      by_category: [{ category: 'rent', total_kes: 22000 }, { category: 'food', total_kes: 3400 }],
    })
    .on('GET /api/v2/notification-center/unread-count', { unread: 0 })
    .on('GET /api/v2/notification-center', []);
}

/** Opens the app already signed in. */
export async function signInPersonal(page: Page): Promise<void> {
  await page.addInitScript(() => localStorage.setItem('senti_token', 'test-session'));
}

export async function signInBusiness(context: BrowserContext, baseURL: string): Promise<void> {
  await context.addCookies([{ name: 'senti_business_token', value: 'test-session', url: baseURL }]);
}

export const invoice = {
  invoice_id: 'inv-1', invoice_number: 'INV-0001', customer_name: 'Baraka Hardware', status: 'issued',
  invoice_date: '2026-11-03', due_date: '2026-12-03', total_amount: 116000, balance_due: 116000,
};

export const finding = {
  finding_id: 'f-1', checker: 'financial', rule_name: 'duplicate_supplier_invoice', subject_ref: 'supplier_invoice:77',
  severity: 'high', confidence: 0.95, reason: 'Two invoices from Mwangi Traders have the same number and total.',
  recommended_fix: 'Cancel the second copy.', one_click_fix_available: true, fix_action: { type: 'cancel_supplier_invoice' },
  escalation_path: 'accountant', evidence: {}, status: 'open', status_note: null, status_changed_by: null,
  status_changed_at: null, first_seen_at: '2026-11-17T08:00:00Z', last_seen_at: '2026-11-18T05:00:00Z', seen_count: 2,
};

export function businessAccount(api: FakeApi): void {
  api
    .on('GET /api/v2/auth/me', { user_hash_prefix: 'biz01234...', tier: 'business', mode: 'live', tenant_id: 'tenant-1', role: 'owner', expires_in_secs: 3600, name_display: 'Otieno Ouma', member_since: '2026-01-10T00:00:00Z' })
    .on('GET /api/v2/auth/workspaces', { workspaces: [{ tenant_id: 'tenant-1', tier: 'business', name: 'Ouma Traders', role: 'owner', is_active: true }] })
    .on('GET /api/v2/approvals', { approvals: [] })
    .on('GET /api/v2/workspace/entities', [])
    .on('GET /api/v2/announcements', { announcements: [] })
    .on('GET /api/v2/business/invoices', [invoice])
    .on('GET /api/v2/business/invoices/ar-aging', {
      as_of: '2026-11-18', total_outstanding: 116000, buckets: { current: 116000, '1_30': 0, '31_60': 0, '61_90': 0, over_90: 0 },
      by_customer: [{ customer_name: 'Baraka Hardware', current: 116000, '1_30': 0, '31_60': 0, '61_90': 0, over_90: 0 }],
    });
}
