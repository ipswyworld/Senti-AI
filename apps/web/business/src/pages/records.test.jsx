import React from 'react';
import { describe, expect, it } from 'vitest';
import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { axe } from 'vitest-axe';
import { callsTo, jsonResponse, mockFetch } from '../../../test-utils/fetch.js';
import RecordsPage, { formatSize } from './Records.jsx';
import FxImpactPage, { kes } from './FxImpact.jsx';
import HelpPage from './Help.jsx';

const RECORD = {
  record_id: 'r1', space: 'operational', title: 'Rent agreement', folder_path: '/contract/2026', document_type: 'contract',
  status: 'review', confidential: false, current_version: 1, checked_out: false, checked_out_by_me: false, legal_hold: false,
  extracted: { document_type: 'contract', reference: null, date: '2026-01-05', total: null }, updated_at: '2026-12-20 08:00:00+00',
};
const DETAIL = {
  ...RECORD,
  versions: [{ version: 1, filename: 'rent.pdf', mime_type: 'application/pdf', size_bytes: 20480, note: null, created_at: '2026-12-20 08:00:00+00' }],
  history: [{ action: 'filed', detail: {}, at: '2026-12-20 08:00:00+00' }],
};

describe('Records', () => {
  it('uploads as form data and lets the browser set the content type', async () => {
    const fetchMock = mockFetch({
      'GET /api/v2/records': { records: [], folders: [] },
      'POST /api/v2/records': RECORD,
    });
    const user = userEvent.setup();
    render(<RecordsPage />);
    await user.upload(screen.getByLabelText('File'), new File(['hello'], 'rent.pdf', { type: 'application/pdf' }));
    await user.click(screen.getByRole('button', { name: 'File record' }));
    expect(await screen.findByText(/Filed “Rent agreement”/)).toBeInTheDocument();
    const [, init] = callsTo(fetchMock, '/api/v2/records').find(([, i]) => i.method === 'POST');
    expect(init.body).toBeInstanceOf(FormData);
    expect(init.body.get('space')).toBe('operational');
    expect(init.headers['Content-Type']).toBeUndefined();
  });

  it('shows the server\'s reason when an approval is refused', async () => {
    const reason = 'Someone other than the person who uploaded this version must approve it.';
    mockFetch({
      'GET /api/v2/records': { records: [RECORD], folders: ['/contract/2026'] },
      'GET /api/v2/records/r1': DETAIL,
      'PATCH /api/v2/records/r1': jsonResponse({ error: reason }, { status: 403 }),
    });
    const user = userEvent.setup();
    const { container } = render(<RecordsPage />);
    await user.click(await screen.findByRole('button', { name: 'Rent agreement' }));
    await user.click(await screen.findByRole('button', { name: 'Approve' }));
    expect(await screen.findByText(reason)).toBeInTheDocument();
    expect((await axe(container)).violations).toEqual([]);
  });

  it('formats sizes', () => {
    expect([formatSize(10), formatSize(20480), formatSize(5 * 1024 * 1024)]).toEqual(['10 B', '20 KB', '5.0 MB']);
  });
});

describe('Exchange-rate impact', () => {
  it('groups digits without rounding', () => {
    expect(kes('-65000.00')).toBe('−KES 65,000.00');
    expect(kes('12345678901234567890.10')).toBe('KES 12,345,678,901,234,567,890.10');
  });

  it('shows the net effect and what was left out', async () => {
    const fetchMock = mockFetch({
      'GET /api/v2/business/fx-impact': {
        currency: 'USD', old_rate: '129', new_rate: '135.5', pct_move: '5.04', net_impact_kes: '-65000.00',
        exposures: [{ name: 'Machine loan', entity_type: 'loan', side: 'liability', amount: '10000.00', impact_kes: '-65000.00', via: 'directly exposed' }],
        skipped: [{ name: 'Old stock', reason: 'no currency recorded' }],
      },
    });
    const user = userEvent.setup();
    render(<FxImpactPage />);
    await user.type(screen.getByLabelText('New rate (KES)'), '135.5');
    await user.click(screen.getByRole('button', { name: 'Show impact' }));
    expect(await screen.findByText('Net effect: −KES 65,000.00')).toBeInTheDocument();
    expect(screen.getByText('Old stock: no currency recorded')).toBeInTheDocument();
    const [[url]] = callsTo(fetchMock, '/api/v2/business/fx-impact');
    expect(url.search).toBe('?currency=USD&new_rate=135.5');
  });
});

describe('Help', () => {
  it('sends a request and reloads the list', async () => {
    const fetchMock = mockFetch({
      'GET /api/v2/support/tickets': { tickets: [] },
      'GET /api/v2/announcements': { announcements: [] },
      'POST /api/v2/support/tickets': { ticket_id: 't1', status: 'open' },
    });
    const user = userEvent.setup();
    render(<HelpPage />);
    await user.type(screen.getByLabelText('Subject'), 'Invoice');
    await user.type(screen.getByLabelText('What happened?'), 'It will not print');
    await user.click(screen.getByRole('button', { name: 'Send request' }));
    expect(await screen.findByText(/Request sent/)).toBeInTheDocument();
    await waitFor(() => expect(callsTo(fetchMock, '/api/v2/support/tickets').filter(([, i]) => (i.method || 'GET') === 'GET')).toHaveLength(2));
  });
});
