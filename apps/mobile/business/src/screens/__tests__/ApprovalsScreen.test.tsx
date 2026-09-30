import React from 'react';
import { fireEvent, render, screen, waitFor } from '@testing-library/react-native';
import AsyncStorage from '@react-native-async-storage/async-storage';
import ApprovalsScreen from '../ApprovalsScreen';
import { useStore } from '../../store/useStore';
import { installFakeApi } from '../../../jest/fakeApi';

const initial = useStore.getState();
const item = (id: string, over: any = {}) => ({
  request_id: id,
  operation_type: 'expense',
  operation_data: { description: `Item ${id}`, amount: 2500 },
  source_id: null,
  requested_by: 'clerk',
  requested_at: '2026-01-01T00:00:00Z',
  status: 'pending',
  ...over,
});

beforeEach(async () => {
  await AsyncStorage.clear();
  await AsyncStorage.setItem('senti_business_token', 'tok');
  useStore.setState({ ...initial, tenantId: 'ten', userNameDisplay: 'Jane' }, true);
});

describe('ApprovalsScreen', () => {
  it('lists pending approvals from the API with the bearer token and totals the amounts', async () => {
    const api = installFakeApi({
      'GET /api/v2/approvals': { body: { approvals: [item('a'), item('b', { operation_data: { description: 'No amount' } })] } },
    });
    render(<ApprovalsScreen />);
    expect(await screen.findByText('Item a')).toBeTruthy();
    expect(screen.getByText('No amount')).toBeTruthy();
    expect(screen.getByText('Queue (2)')).toBeTruthy();
    expect(screen.getAllByText('KES 2,500').length).toBeGreaterThan(0);
    expect(api.calls[0].headers.Authorization).toBe('Bearer tok');
    expect(api.calls[0].url).toContain('tenant_id=ten');
  });

  it('shows the empty state', async () => {
    installFakeApi({ 'GET /api/v2/approvals': { body: { approvals: [] } } });
    render(<ApprovalsScreen />);
    expect(await screen.findByText('Nothing pending')).toBeTruthy();
  });

  it('Approve posts the decision and removes the card', async () => {
    const api = installFakeApi({
      'GET /api/v2/approvals': { body: { approvals: [item('a')] } },
      'POST /api/v2/approvals/a/approve': { body: {} },
    });
    render(<ApprovalsScreen />);
    fireEvent.press(await screen.findByText('Approve'));
    await waitFor(() => expect(screen.queryByText('Item a')).toBeNull());
    expect(api.calls.find((c) => c.method === 'POST')!.body).toEqual({ decided_by: 'Jane' });
  });

  it('shows why a decision failed and keeps the card', async () => {
    installFakeApi({
      'GET /api/v2/approvals': { body: { approvals: [item('a')] } },
      'POST /api/v2/approvals/a/reject': { status: 403, body: { error: { message: 'Not an approver' } } },
    });
    render(<ApprovalsScreen />);
    fireEvent.press(await screen.findByText('Reject'));
    expect(await screen.findByText('Could not submit decision: Not an approver')).toBeTruthy();
    expect(screen.getByText('Item a')).toBeTruthy();
  });
});
