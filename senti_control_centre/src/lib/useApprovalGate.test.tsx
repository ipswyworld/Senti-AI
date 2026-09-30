import { beforeEach, describe, expect, it, vi } from 'vitest';
import { renderHook, act } from '@testing-library/react';
import { callsTo, jsonResponse, mockFetch } from '../../../apps/web/test-utils/fetch.js';
import { useApprovalGate } from './useApprovalGate';
import { useAuthStore } from '../stores/authStore';
import { useNotificationStore } from '../stores/notificationStore';

const asRole = (role: string) =>
  useAuthStore.setState({
    token: 'jwt',
    user: { user_id: 'u-1', employee_id: 'E', work_email: 'x@senti.ai', display_name: 'X', role, roles: [role], mfa_enabled: false, last_login_at: null },
  });

const opts = { operationType: 'user_suspend', description: 'suspend jane@acme.com', sourceId: 'hash-1', data: { reason: 'fraud' } };

beforeEach(() => {
  useAuthStore.setState({ token: null, user: null });
  useNotificationStore.getState().clearAll();
});

describe('useApprovalGate', () => {
  it('runs the action immediately for a role that does not need approval', async () => {
    asRole('hr_manager'); // requiresApproval: false
    const fetchMock = mockFetch();
    const execute = vi.fn().mockResolvedValue('done');
    const { result } = renderHook(() => useApprovalGate());
    expect(result.current.requiresApproval).toBe(false);

    let out: any;
    await act(async () => { out = await result.current.gate(opts, execute); });
    expect(out).toEqual({ executed: true, result: 'done' });
    expect(execute).toHaveBeenCalledOnce();
    expect(fetchMock).not.toHaveBeenCalled();
  });

  it('does NOT run the action for an approval-gated role; it files a pending approval instead', async () => {
    asRole('cto'); // requiresApproval: true
    const fetchMock = mockFetch({ 'POST /api/v2/admin/approvals': { request_id: 'r1' }, 'POST /api/v2/approvals': { request_id: 'r1' } });
    const execute = vi.fn();
    const { result } = renderHook(() => useApprovalGate());
    expect(result.current.requiresApproval).toBe(true);

    let out: any;
    await act(async () => { out = await result.current.gate(opts, execute); });
    expect(out).toEqual({ executed: false });
    expect(execute).not.toHaveBeenCalled();
    const submitted = fetchMock.mock.calls.find(([, i]: any) => i?.method === 'POST');
    expect(submitted).toBeDefined();
    const body = JSON.parse((submitted as any)[1].body);
    expect(body).toMatchObject({ operation_type: 'user_suspend', requested_by: 'u-1', source_id: 'hash-1' });
    expect(body.operation_data).toMatchObject({ description: 'suspend jane@acme.com', reason: 'fraud' });
    expect(useNotificationStore.getState().notifications[0]).toMatchObject({ type: 'info', title: 'Approval required' });
  });

  it('when filing the approval FAILS the action still does not run and the failure is reported', async () => {
    asRole('cto');
    mockFetch({
      'POST /api/v2/admin/approvals': jsonResponse({ error: 'approvals down' }, { status: 500 }),
      'POST /api/v2/approvals': jsonResponse({ error: 'approvals down' }, { status: 500 }),
    });
    const execute = vi.fn();
    const { result } = renderHook(() => useApprovalGate());
    let out: any;
    await act(async () => { out = await result.current.gate(opts, execute); });
    expect(out).toEqual({ executed: false });
    expect(execute).not.toHaveBeenCalled();
    expect(useNotificationStore.getState().notifications[0]).toMatchObject({ type: 'error', title: 'Could not queue approval request' });
  });

  it('an unknown or missing role does not require approval', () => {
    asRole('definitely-not-a-role');
    const { result } = renderHook(() => useApprovalGate());
    expect(result.current.requiresApproval).toBe(false);
    void callsTo;
  });
});
