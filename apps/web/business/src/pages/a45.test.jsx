import React from 'react';
import { describe, expect, it, vi } from 'vitest';
import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { axe } from 'vitest-axe';
import { callsTo, jsonResponse, mockFetch } from '../../../test-utils/fetch.js';
import InvoicesPage from './Invoices.jsx';
import NewInvoicePage from './NewInvoice.jsx';
import InvoiceDetailPage from './InvoiceDetail.jsx';
import KraVatPage from './KraVat.jsx';
import MembersPage from './Members.jsx';
import App from '../App.jsx';

const roleRequired = (required, yours) => jsonResponse({
  error: 'workspace_role_required',
  message: `This needs the ${required} role or higher in this workspace; you are ${yours}.`,
  required_role: required,
  your_role: yours,
}, { status: 403 });

const ISSUED = {
  invoice_id: '11111111-1111-1111-1111-111111111111',
  invoice_number: 'INV-2026-000007',
  status: 'issued',
  customer_name: 'Wanjiru Traders',
  customer_phone: '0712345678',
  invoice_date: '2026-11-02',
  due_date: '2026-12-02',
  subtotal: '1000.00',
  vat_amount: '160.00',
  total_amount: '1160.00',
  paid_amount: '0.00',
  balance_due: '1160.00',
  lines: [{ line_id: 'l1', line_no: 1, description: 'Consulting', quantity: '1.000', unit_price: '1000.00', discount: '0.00', vat_code: 'standard', net_amount: '1000.00', vat_amount: '160.00', line_total: '1160.00' }],
  payments: [],
};

const AGING = {
  as_of: '2026-12-10',
  total_outstanding: '1234567.50',
  buckets: { current: '1160.00', '1_30': '0.00', '31_60': '0.00', '61_90': '0.00', over_90: '1233407.50' },
  by_customer: [{ customer_name: 'Wanjiru Traders', current: '1160.00', '1_30': '0', '31_60': '0', '61_90': '0', over_90: '1233407.50' }],
};

describe('Invoices list', () => {
  it('renders invoices and the AR aging summary with KES amounts', async () => {
    mockFetch({ '/api/v2/business/invoices': [ISSUED], '/api/v2/business/invoices/ar-aging': AGING });
    const { container } = render(<InvoicesPage navigate={() => {}} />);
    expect(await screen.findByRole('button', { name: 'INV-2026-000007' })).toBeInTheDocument();
    expect(await screen.findByTestId('ar-total')).toHaveTextContent('KES 1,234,567.50');
    expect(screen.getAllByText('Wanjiru Traders', { selector: 'td' })).toHaveLength(2); // invoice row + aging row
    expect(screen.getAllByText('KES 1,160.00').length).toBeGreaterThan(0);
    expect(await axe(container)).toHaveNoViolations();
  });

  it('the status filter is sent to the API and an empty result says so', async () => {
    const fetchMock = mockFetch({
      '/api/v2/business/invoices': (url) => (url.searchParams.get('status') === 'void' ? [] : [ISSUED]),
      '/api/v2/business/invoices/ar-aging': AGING,
    });
    const user = userEvent.setup();
    render(<InvoicesPage navigate={() => {}} />);
    await screen.findByRole('button', { name: 'INV-2026-000007' });
    await user.selectOptions(screen.getByLabelText('Status'), 'void');
    expect(await screen.findByText(/no invoices with this status/i)).toBeInTheDocument();
    const calls = callsTo(fetchMock, '/api/v2/business/invoices');
    expect(calls.at(-1)[0].searchParams.get('status')).toBe('void');
    expect(calls.at(-1)[0].searchParams.get('tenant_id')).toBeNull();
  });
});

describe('New invoice', () => {
  it('computes line and invoice totals live and posts the draft', async () => {
    const fetchMock = mockFetch({ 'POST /api/v2/business/invoices': { invoice_id: 'new-id' } });
    const navigate = vi.fn();
    const user = userEvent.setup();
    render(<NewInvoicePage navigate={navigate} />);

    await user.type(screen.getByLabelText(/customer name/i), 'Acme Ltd');
    await user.type(screen.getByLabelText('Line 1 description'), 'Widgets');
    await user.clear(screen.getByLabelText('Line 1 quantity'));
    await user.type(screen.getByLabelText('Line 1 quantity'), '1.5');
    await user.type(screen.getByLabelText('Line 1 unit price'), '333.33');
    await user.type(screen.getByLabelText('Line 1 discount'), '10');
    // engine: gross 499.995 -> 500.00, net 490.00, VAT 78.40
    expect(screen.getByTestId('line-total-1')).toHaveTextContent('568.40');

    await user.click(screen.getByRole('button', { name: 'Add line' }));
    await user.type(screen.getByLabelText('Line 2 description'), 'Export service');
    await user.type(screen.getByLabelText('Line 2 unit price'), '1000');
    await user.selectOptions(screen.getByLabelText('Line 2 VAT code'), 'zero_rated');

    expect(screen.getByTestId('subtotal')).toHaveTextContent('KES 1,490.00');
    expect(screen.getByTestId('vat-total')).toHaveTextContent('KES 78.40');
    expect(screen.getByTestId('grand-total')).toHaveTextContent('KES 1,568.40');

    await user.click(screen.getByRole('button', { name: 'Save draft' }));
    await waitFor(() => expect(navigate).toHaveBeenCalledWith('/invoices/new-id'));
    const body = JSON.parse(callsTo(fetchMock, '/api/v2/business/invoices')[0][1].body);
    expect(body.customer_name).toBe('Acme Ltd');
    expect(body.customer_pin).toBeNull();
    expect(body.lines).toEqual([
      { description: 'Widgets', quantity: '1.5', unit_price: '333.33', discount: '10', vat_code: 'standard' },
      { description: 'Export service', quantity: '1', unit_price: '1000', discount: '0', vat_code: 'zero_rated' },
    ]);
  });

  it('a 403 from the role gate says which role is needed', async () => {
    mockFetch({ 'POST /api/v2/business/invoices': roleRequired('cashier', 'viewer') });
    const user = userEvent.setup();
    render(<NewInvoicePage navigate={() => {}} />);
    await user.type(screen.getByLabelText(/customer name/i), 'Acme Ltd');
    await user.type(screen.getByLabelText('Line 1 description'), 'Widgets');
    await user.type(screen.getByLabelText('Line 1 unit price'), '10');
    await user.click(screen.getByRole('button', { name: 'Save draft' }));
    const alert = await screen.findByRole('alert');
    expect(alert).toHaveTextContent('Needs the Cashier role');
    expect(alert).toHaveTextContent('You are Viewer');
  });
});

describe('Invoice detail', () => {
  it('records a payment with method and reference, then shows the updated invoice', async () => {
    const paid = { ...ISSUED, status: 'paid', paid_amount: '1160.00', balance_due: '0.00',
      payments: [{ payment_id: 'p1', amount: '1160.00', method: 'mpesa', reference: 'QJK1AB2CD3', paid_on: '2026-12-10' }] };
    const fetchMock = mockFetch({
      [`/api/v2/business/invoices/${ISSUED.invoice_id}`]: ISSUED,
      [`POST /api/v2/business/invoices/${ISSUED.invoice_id}/payments`]: { payment: {}, invoice: paid },
      '/api/v2/business/receipts': [],
    });
    const user = userEvent.setup();
    render(<InvoiceDetailPage invoiceId={ISSUED.invoice_id} navigate={() => {}} />);
    expect(await screen.findByText('INV-2026-000007')).toBeInTheDocument();
    expect(screen.getByLabelText('Amount (KES)')).toHaveValue('1160.00');
    await user.type(screen.getByLabelText('M-Pesa code'), 'QJK1AB2CD3');
    await user.click(screen.getByRole('button', { name: 'Record payment' }));
    expect(await screen.findByText(/payment of KES 1,160.00 recorded/i)).toBeInTheDocument();
    const body = JSON.parse(callsTo(fetchMock, `/api/v2/business/invoices/${ISSUED.invoice_id}/payments`)[0][1].body);
    expect(body).toEqual({ amount: '1160.00', method: 'mpesa', reference: 'QJK1AB2CD3' });
    expect(screen.queryByRole('button', { name: 'Record payment' })).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Void invoice' })).not.toBeInTheDocument();
  });

  it('a draft offers Issue and shows the engine 400 message', async () => {
    const draft = { ...ISSUED, invoice_number: null, status: 'draft', invoice_date: null };
    mockFetch({
      [`/api/v2/business/invoices/${ISSUED.invoice_id}`]: draft,
      [`POST /api/v2/business/invoices/${ISSUED.invoice_id}/issue`]: jsonResponse({ detail: 'only a draft can be issued (this invoice is issued)' }, { status: 400 }),
    });
    const user = userEvent.setup();
    render(<InvoiceDetailPage invoiceId={ISSUED.invoice_id} navigate={() => {}} />);
    await user.click(await screen.findByRole('button', { name: 'Issue invoice' }));
    expect(await screen.findByRole('alert')).toHaveTextContent('only a draft can be issued');
  });
});

describe('KRA VAT export', () => {
  it('shows the summary in KES and the iTax template warning', async () => {
    mockFetch({ '/api/v2/business/kra/vat-summary': { period: '2026-11', output_vat: '16000.00', input_vat: '4000.5', vat_payable: '11999.50', credit_carried_forward: '0.00', rows: { sales: 3, sales_unregistered: 1, purchases: 2 } } });
    const { container } = render(<KraVatPage />);
    expect(await screen.findByTestId('vat-output')).toHaveTextContent('KES 16,000.00');
    expect(screen.getByTestId('vat-input')).toHaveTextContent('KES 4,000.50');
    expect(screen.getByTestId('vat-payable')).toHaveTextContent('KES 11,999.50');
    expect(screen.getByText(/compare the column headers against the current template on iTax/i)).toBeInTheDocument();
    expect(screen.getByText(/3 rows for/)).toBeInTheDocument();
    expect(await axe(container)).toHaveNoViolations();
  });

  it('a cashier is told the export needs the Accountant role', async () => {
    mockFetch({ '/api/v2/business/kra/vat-summary': roleRequired('accountant', 'cashier') });
    render(<KraVatPage />);
    expect(await screen.findByText('Needs the Accountant role')).toBeInTheDocument();
  });

  it('downloads a register CSV with the period and register', async () => {
    const fetchMock = mockFetch({
      '/api/v2/business/kra/vat-summary': { output_vat: '0', input_vat: '0', vat_payable: '0', credit_carried_forward: '0', rows: {} },
      '/api/v2/business/kra/vat-export': new Response('PIN of Purchaser\n', { status: 200, headers: { 'Content-Type': 'text/csv', 'Content-Disposition': 'attachment; filename="vat_sales_2026-11.csv"' } }),
    });
    const user = userEvent.setup();
    render(<KraVatPage />);
    await screen.findByTestId('vat-output');
    await user.click(screen.getByRole('button', { name: /download sales to vat-registered buyers csv/i }));
    await waitFor(() => expect(callsTo(fetchMock, '/api/v2/business/kra/vat-export')).toHaveLength(1));
    const [url] = callsTo(fetchMock, '/api/v2/business/kra/vat-export')[0];
    expect(url.searchParams.get('register')).toBe('sales');
    expect(url.searchParams.get('period')).toMatch(/^\d{4}-\d{2}$/);
  });
});

describe('Members & roles', () => {
  const MEMBERS = [
    { user_hash: 'a1b2c3d4ownr', role: 'org_admin', name_display: 'Achieng Owner', config_id: null },
    { user_hash: 'b2c3d4e5brin', role: 'admin', name_display: 'Brian Admin', config_id: null },
    { user_hash: 'c3d4e5f6carl', role: 'admin', name_display: 'Carol Admin', config_id: null },
    { user_hash: 'd4e5f6a7danc', role: 'cashier', name_display: 'Dan Cashier', config_id: null },
  ];

  it('applies the owner/admin rules to the controls and shows backend refusals', async () => {
    mockFetch({
      '/api/v2/tenant/users': MEMBERS,
      '/api/v2/auth/me': { user_hash_prefix: 'b2c3d4e5...', tenant_id: 't1' },
      'PATCH /api/v2/tenant/users/d4e5f6a7danc/role': jsonResponse({ error: { code: 'FORBIDDEN', message: 'Your role (admin) cannot grant the accountant role' } }, { status: 403 }),
    });
    // Brian is "me": /auth/me gives the first 8 characters of his hash
    const user = userEvent.setup();
    const { container } = render(<MembersPage />);
    await screen.findByText('Achieng Owner');
    await waitFor(() => expect(screen.getByText(/your role:/i)).toHaveTextContent('Admin'));

    expect(screen.getByLabelText('Role for Achieng Owner')).toBeDisabled();
    expect(screen.getByLabelText('Role for Carol Admin')).toBeDisabled();
    expect(screen.getByRole('button', { name: 'Remove Carol Admin' })).toBeDisabled();
    expect(screen.getByLabelText('Role for Dan Cashier')).toBeEnabled();

    const inviteRoles = within(screen.getByLabelText('Role', { selector: '#invite-role' })).getAllByRole('option').map((o) => o.value);
    expect(inviteRoles).not.toContain('owner');
    expect(inviteRoles).toContain('admin');

    await user.selectOptions(screen.getByLabelText('Role for Dan Cashier'), 'accountant');
    await user.click(screen.getByRole('button', { name: 'Save role' }));
    expect(await screen.findByText(/cannot grant the accountant role/)).toBeInTheDocument();
    expect(await axe(container)).toHaveNoViolations();
  });

  it('a cashier listing members sees "needs the Manager role"', async () => {
    mockFetch({ '/api/v2/tenant/users': roleRequired('manager', 'cashier'), '/api/v2/auth/me': { user_hash_prefix: 'x...' } });
    render(<MembersPage />);
    expect(await screen.findByText('Needs the Manager role')).toBeInTheDocument();
  });
});

describe('App navigation', () => {
  it('has the A-45 entries and opens the invoices screen', async () => {
    document.cookie = 'senti_business_token=real-jwt; path=/';
    mockFetch({
      '/api/v2/auth/me': { tenant_id: 'tenant-1' },
      '/api/v2/approvals': { approvals: [] },
      '/api/v2/workspace/entities': [],
      '/api/v2/business/invoices': [],
      '/api/v2/business/invoices/ar-aging': { ...AGING, total_outstanding: '0', by_customer: [] },
    });
    const user = userEvent.setup();
    render(<App />);
    for (const name of ['Invoices', 'Receipts', 'KRA VAT Export', 'Members & Roles']) {
      expect(screen.getByRole('button', { name })).toBeInTheDocument();
    }
    await user.click(screen.getByRole('button', { name: 'Invoices' }));
    expect(await screen.findByText(/no invoices yet/i)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Invoices' })).toHaveAttribute('aria-current', 'page');
  });
});
