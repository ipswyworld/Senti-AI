import AsyncStorage from '@react-native-async-storage/async-storage';
import { useStore } from '../useStore';
import { installFakeApi } from '../../../jest/fakeApi';
import { getToken } from '../../lib/api';

const initial = useStore.getState();
const TOKEN = 'senti_business_token';

const approval = (id: string, amount?: number) => ({
  request_id: id,
  operation_type: 'expense',
  operation_data: amount == null ? {} : { amount },
  source_id: null,
  requested_by: 'u',
  requested_at: '2026-01-01T00:00:00Z',
  status: 'pending',
});

beforeEach(async () => {
  await AsyncStorage.clear();
  useStore.setState(initial, true);
});

describe('auth', () => {
  it('bootstrap with no token does nothing', async () => {
    const api = installFakeApi({});
    await useStore.getState().bootstrap();
    expect(useStore.getState().isAuthenticated).toBe(false);
    expect(api.calls).toHaveLength(0);
  });

  it('bootstrap restores the session from a valid token', async () => {
    await AsyncStorage.setItem(TOKEN, 't');
    installFakeApi({ 'GET /api/v2/auth/me': { body: { tenant_id: 'ten', name_display: 'Acme Ltd' } } });
    await useStore.getState().bootstrap();
    expect(useStore.getState()).toMatchObject({ isAuthenticated: true, tenantId: 'ten', userNameDisplay: 'Acme Ltd' });
  });

  it('opening the app without a connection keeps the session and the saved name', async () => {
    await AsyncStorage.setItem(TOKEN, 't');
    installFakeApi({ 'GET /api/v2/auth/me': { body: { tenant_id: 'ten', name_display: 'Acme Ltd' } } });
    await useStore.getState().bootstrap();
    useStore.setState({ isAuthenticated: false, tenantId: null });
    installFakeApi({ 'GET /api/v2/auth/me': 503 });
    await useStore.getState().bootstrap();
    expect(useStore.getState()).toMatchObject({ isAuthenticated: true, tenantId: 'ten' });
  });

  it('bootstrap with an expired token clears it', async () => {
    await AsyncStorage.setItem(TOKEN, 'old');
    installFakeApi({ 'GET /api/v2/auth/me': 401 });
    await useStore.getState().bootstrap();
    expect(useStore.getState().isAuthenticated).toBe(false);
    expect(await AsyncStorage.getItem(TOKEN)).toBeNull();
  });

  it('signIn sends only the email, stores the token, loads identity and resets authLoading', async () => {
    const api = installFakeApi({
      'POST /api/v2/auth/business/login': { body: { token: 'jwt' } },
      'GET /api/v2/auth/me': { body: { tenant_id: 'ten', name_display: 'Jane' } },
    });
    await useStore.getState().signIn('jane@acme.co');
    expect(api.calls[0].body).toEqual({ email: 'jane@acme.co' });
    expect(await getToken()).toBe('jwt');                      // in the keystore
    expect(await AsyncStorage.getItem(TOKEN)).toBeNull();      // never in plain storage
    expect(useStore.getState()).toMatchObject({ isAuthenticated: true, authLoading: false, tenantId: 'ten' });
  });

  it('a failed signIn rethrows, leaves the user signed out and resets authLoading', async () => {
    installFakeApi({ 'POST /api/v2/auth/business/login': { status: 401, body: { error: { message: 'Unknown email' } } } });
    await expect(useStore.getState().signIn('x@y.z')).rejects.toThrow('Unknown email');
    expect(useStore.getState()).toMatchObject({ isAuthenticated: false, authLoading: false });
  });

  it('signOut clears the token and state even if the server call fails', async () => {
    await AsyncStorage.setItem(TOKEN, 't');
    useStore.setState({ isAuthenticated: true, tenantId: 'x', approvals: [approval('a')] });
    installFakeApi({ 'POST /api/v2/auth/logout': 500 });
    await useStore.getState().signOut();
    expect(useStore.getState()).toMatchObject({ isAuthenticated: false, tenantId: null, approvals: [] });
    expect(await AsyncStorage.getItem(TOKEN)).toBeNull();
  });
});

describe('approvals', () => {
  beforeEach(() => useStore.setState({ tenantId: 'ten', userNameDisplay: 'Jane' }));

  it('loadApprovals needs a tenant, and maps the tab to a status', async () => {
    useStore.setState({ tenantId: null });
    const none = installFakeApi({});
    await useStore.getState().loadApprovals();
    expect(none.calls).toHaveLength(0);

    useStore.setState({ tenantId: 'ten', approvalsTab: 'history' });
    const api = installFakeApi({ 'GET /api/v2/approvals': { body: { approvals: [approval('h1')] } } });
    await useStore.getState().loadApprovals();
    expect(api.calls[0].url).toContain('status=approved');
    expect(useStore.getState().approvals).toHaveLength(1);
  });

  it('approveItem posts the decider and removes the card', async () => {
    useStore.setState({ approvals: [approval('a'), approval('b')] });
    const api = installFakeApi({ 'POST /api/v2/approvals/a/approve': { body: {} } });
    await useStore.getState().approveItem('a');
    expect(api.calls[0].body).toEqual({ decided_by: 'Jane' });
    expect(useStore.getState().approvals.map((a) => a.request_id)).toEqual(['b']);
    expect(useStore.getState().approvalsError).toBeNull();
  });

  it('409 (already decided elsewhere) drops the stale card with a message and does not throw', async () => {
    useStore.setState({ approvals: [approval('a')] });
    installFakeApi({ 'POST /api/v2/approvals/a/approve': { status: 409, body: { error: { code: 'CONFLICT', message: 'x' } } } });
    await expect(useStore.getState().approveItem('a')).resolves.toBeUndefined();
    expect(useStore.getState().approvals).toEqual([]);
    expect(useStore.getState().approvalsError).toBe('That request was already decided.');
  });

  it('other failures keep the card and surface the reason (regression: was an unhandled rejection)', async () => {
    useStore.setState({ approvals: [approval('a')] });
    installFakeApi({ 'POST /api/v2/approvals/a/reject': { status: 403, body: { error: { message: 'Not an approver' } } } });
    await expect(useStore.getState().rejectItem('a')).resolves.toBeUndefined();
    expect(useStore.getState().approvals).toHaveLength(1);
    expect(useStore.getState().approvalsError).toBe('Could not submit decision: Not an approver');
  });
});

describe('dashboard', () => {
  it('sums balance_owed, ignoring junk values', async () => {
    installFakeApi({
      'GET /api/v2/workspace/entities': {
        body: [
          { custom_attributes: { balance_owed: '1500.50' } },
          { custom_attributes: { balance_owed: 'n/a' } },
          { custom_attributes: {} },
          { custom_attributes: { balance_owed: 500 } },
        ],
      },
      'GET /api/v2/workspace/capacity': { body: { resources: [] } },
    });
    await useStore.getState().loadDashboard();
    expect(useStore.getState()).toMatchObject({ totalOutstandingMadeni: 2000.5, dashboardLoading: false });
  });

  it('survives both endpoints failing', async () => {
    installFakeApi({ 'GET /api/v2/workspace/entities': 500, 'GET /api/v2/workspace/capacity': 500 });
    await useStore.getState().loadDashboard();
    expect(useStore.getState()).toMatchObject({ totalOutstandingMadeni: null, capacity: null, dashboardLoading: false });
    expect(useStore.getState().dashboardError).toBeTruthy();
  });

  it('shows the last figures, dated, when the server cannot be reached', async () => {
    await AsyncStorage.setItem(TOKEN, 't');
    installFakeApi({
      'GET /api/v2/workspace/entities': { body: [{ custom_attributes: { balance_owed: 500 } }] },
      'GET /api/v2/workspace/capacity': { body: { resources: [] } },
    });
    await useStore.getState().loadDashboard();
    expect(useStore.getState().dashboardSavedAt).toBeNull();
    installFakeApi({ 'GET /api/v2/workspace/entities': 503, 'GET /api/v2/workspace/capacity': 503 });
    await useStore.getState().loadDashboard();
    expect(useStore.getState()).toMatchObject({ totalOutstandingMadeni: 500, dashboardError: null, dashboardSavedAt: expect.any(Number) });
  });
});
