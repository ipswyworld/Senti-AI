import React from 'react';
import { describe, expect, it } from 'vitest';
import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { axe } from 'vitest-axe';
import { callsTo, jsonResponse, mockFetch } from '../../../test-utils/fetch.js';
import IssuesPage, { describeRun, failedCheckers } from './Issues.jsx';

const DUPLICATE = {
  finding_id: '22222222-2222-2222-2222-222222222222',
  checker: 'financial',
  rule_name: 'duplicate_supplier_invoice',
  subject_ref: 'supplier_invoice:abc',
  severity: 'high',
  confidence: 0.95,
  reason: 'Invoice SI-104 from Mombasa Hardware (KES 48,000) was entered twice.',
  recommended_fix: 'If it is the same bill, cancel invoice SI-104 so it is not paid twice.',
  one_click_fix_available: true,
  escalation_path: 'accountant',
  evidence: {},
  status: 'open',
  status_note: null,
  status_changed_by: null,
  status_changed_at: null,
  first_seen_at: '2026-12-20 08:00:00+00',
  last_seen_at: '2026-12-22 08:00:00+00',
  seen_count: 3,
};

const SPIKE = {
  ...DUPLICATE,
  finding_id: '33333333-3333-3333-3333-333333333333',
  checker: 'history',
  rule_name: 'expense_spike',
  severity: 'medium',
  confidence: 0.7,
  reason: 'Fuel (5110) is at KES 92,000 this month, 6.1 times its usual KES 15,000 a month.',
  recommended_fix: 'Look at this month\'s postings to the account.',
  one_click_fix_available: false,
  escalation_path: 'manager',
  seen_count: 1,
};

const LIST = { findings: [DUPLICATE, SPIKE], active_by_severity: { critical: 0, high: 1, medium: 1, low: 0 } };

describe('describeRun', () => {
  it('summarises a run', () => {
    expect(describeRun({ checkers: new Array(7).fill({ ok: true }), new_findings: 3, refreshed: 0, auto_resolved: 1 }))
      .toBe('Checked 7 areas: 3 new issues, 1 resolved since the last check.');
    expect(describeRun({ checkers: [{ ok: true }], new_findings: 0, refreshed: 0, auto_resolved: 0 }))
      .toBe('Checked 1 area: nothing new found.');
    expect(describeRun(null)).toBe('');
  });

  it('names the checkers that failed', () => {
    expect(failedCheckers({ checkers: [{ checker: 'fraud', ok: false }, { checker: 'history', ok: true }] })).toEqual(['Fraud watch']);
    expect(failedCheckers(null)).toEqual([]);
  });
});

describe('Issues Found', () => {
  it('lists findings worst first with their counts and is accessible', async () => {
    mockFetch({ '/api/v2/countercheck/findings': LIST });
    const { container } = render(<IssuesPage />);
    const rows = await screen.findAllByTestId('finding');
    expect(rows).toHaveLength(2);
    expect(within(rows[0]).getByText(/entered twice/)).toBeInTheDocument();
    expect(screen.getByTestId('count-high')).toHaveTextContent('1');
    expect(screen.getByTestId('count-critical')).toHaveTextContent('0');
    expect(within(rows[0]).getByRole('button', { name: 'Apply the fix' })).toBeInTheDocument();
    expect(within(rows[1]).queryByRole('button', { name: 'Apply the fix' })).toBeNull();
    expect(await axe(container)).toHaveNoViolations();
  });

  it('asks before applying a fix, then removes the resolved finding', async () => {
    const fetchMock = mockFetch({
      '/api/v2/countercheck/findings': LIST,
      [`POST /api/v2/countercheck/findings/${DUPLICATE.finding_id}/fix`]: { ...DUPLICATE, status: 'resolved', status_note: 'Cancelled the duplicate supplier invoice.' },
    });
    const user = userEvent.setup();
    render(<IssuesPage />);
    const [first] = await screen.findAllByTestId('finding');
    await user.click(within(first).getByRole('button', { name: 'Apply the fix' }));
    expect(callsTo(fetchMock, `/api/v2/countercheck/findings/${DUPLICATE.finding_id}/fix`)).toHaveLength(0);
    await user.click(within(first).getByRole('button', { name: 'Yes, apply it' }));
    await waitFor(() => expect(screen.getAllByTestId('finding')).toHaveLength(1));
    expect(callsTo(fetchMock, `/api/v2/countercheck/findings/${DUPLICATE.finding_id}/fix`)).toHaveLength(1);
  });

  it('needs a reason to dismiss and sends it', async () => {
    const fetchMock = mockFetch({
      '/api/v2/countercheck/findings': LIST,
      [`PATCH /api/v2/countercheck/findings/${SPIKE.finding_id}`]: (url, init) => ({ ...SPIKE, status: 'dismissed', status_note: JSON.parse(init.body).note }),
    });
    const user = userEvent.setup();
    render(<IssuesPage />);
    const rows = await screen.findAllByTestId('finding');
    await user.click(within(rows[1]).getByRole('button', { name: 'Dismiss' }));
    const submit = within(rows[1]).getByRole('button', { name: 'Dismiss issue' });
    expect(submit).toBeDisabled();
    await user.type(within(rows[1]).getByLabelText('Why is this not a problem?'), 'Generator repair, one-off');
    await user.click(submit);
    await waitFor(() => expect(callsTo(fetchMock, `/api/v2/countercheck/findings/${SPIKE.finding_id}`)).toHaveLength(1));
    const [, init] = callsTo(fetchMock, `/api/v2/countercheck/findings/${SPIKE.finding_id}`)[0];
    expect(JSON.parse(init.body)).toEqual({ status: 'dismissed', note: 'Generator repair, one-off' });
  });

  it('runs the checks and reports the result', async () => {
    mockFetch({
      '/api/v2/countercheck/findings': LIST,
      'POST /api/v2/countercheck/run': {
        tenant_id: 't1', new_findings: 2, refreshed: 1, suppressed: 0, auto_resolved: 0,
        checkers: [{ checker: 'financial', ok: true, found: 3 }, { checker: 'fraud', ok: false, found: 0, error: 'x' }],
      },
    });
    const user = userEvent.setup();
    render(<IssuesPage />);
    await screen.findAllByTestId('finding');
    await user.click(screen.getByRole('button', { name: 'Run checks now' }));
    expect(await screen.findByText(/Checked 2 areas: 2 new issues, 1 still open\. Could not check: Fraud watch\./)).toBeInTheDocument();
  });

  it('shows the role the queue needs', async () => {
    mockFetch({
      '/api/v2/countercheck/findings': jsonResponse({
        error: 'workspace_role_required', message: 'needs manager', required_role: 'manager', your_role: 'cashier',
      }, { status: 403 }),
    });
    render(<IssuesPage />);
    expect(await screen.findByText('Needs the Manager role')).toBeInTheDocument();
  });

  it('says when nothing needs attention', async () => {
    mockFetch({ '/api/v2/countercheck/findings': { findings: [], active_by_severity: { critical: 0, high: 0, medium: 0, low: 0 } } });
    render(<IssuesPage />);
    expect(await screen.findByText(/Nothing needs attention/)).toBeInTheDocument();
  });
});
