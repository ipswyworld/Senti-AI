import AsyncStorage from '@react-native-async-storage/async-storage';
import {
  ApiError,
  approveRequest,
  authLogin,
  authMe,
  clearToken,
  getToken,
  listApprovals,
  recordSale,
  rejectRequest,
  sentiFetch,
  setToken,
} from '../api';
import { installFakeApi } from '../../../jest/fakeApi';

const fetchMock = jest.fn();
const res = (status: number, body?: any) => ({
  status,
  ok: status >= 200 && status < 300,
  statusText: `status ${status}`,
  json: async () => {
    if (body === undefined) throw new Error('no body');
    return body;
  },
});

beforeEach(async () => {
  fetchMock.mockReset();
  (global as any).fetch = fetchMock;
  await AsyncStorage.clear();
});

describe('token helpers', () => {
  it('round-trips and clears', async () => {
    await setToken('t');
    expect(await getToken()).toBe('t');
    await clearToken();
    expect(await getToken()).toBeNull();
  });
});

describe('sentiFetch', () => {
  it('sends the bearer token; omits it when signed out', async () => {
    fetchMock.mockResolvedValue(res(200, {}));
    await sentiFetch('/x');
    expect(fetchMock.mock.calls[0][1].headers.Authorization).toBeUndefined();
    await setToken('tok');
    await sentiFetch('/x');
    expect(fetchMock.mock.calls[1][1].headers.Authorization).toBe('Bearer tok');
    expect(fetchMock.mock.calls[1][1].headers['Content-Type']).toBe('application/json');
  });

  it('network failure -> ApiError status 0', async () => {
    fetchMock.mockRejectedValue(new TypeError('x'));
    const err = await sentiFetch('/x').catch((e) => e);
    expect(err).toBeInstanceOf(ApiError);
    expect(err.status).toBe(0);
  });

  it('401 clears the token and reports an expired session', async () => {
    await setToken('stale');
    fetchMock.mockResolvedValue(res(401, { error: { message: 'expired' } }));
    const err = await sentiFetch('/api/v2/approvals').catch((e) => e);
    expect(err.status).toBe(401);
    expect(err.message).toMatch(/Session expired/);
    expect(await getToken()).toBeNull();
  });

  it('401 from business login is bad credentials: keeps the token, shows the server message', async () => {
    await setToken('existing');
    fetchMock.mockResolvedValue(res(401, { error: { code: 'UNAUTHORIZED', message: 'Unknown email' } }));
    const err = await authLogin('a@b.co').catch((e) => e);
    expect(err.message).toBe('Unknown email');
    expect(await getToken()).toBe('existing');
  });

  it.each([
    [403, { error: { code: 'FORBIDDEN', message: 'Not your tenant' } }, 'Not your tenant'],
    [409, { error: { code: 'CONFLICT', message: 'Already decided' } }, 'Already decided'],
    [429, { error: { code: 'RATE_LIMITED', message: 'Slow down' } }, 'Slow down'],
    [400, { error: 'plain string' }, 'plain string'],
    [500, { message: 'legacy' }, 'legacy'],
  ])('status %i surfaces a readable message', async (status, body, expected) => {
    fetchMock.mockResolvedValue(res(status, body));
    const err = await sentiFetch('/x').catch((e) => e);
    expect(err).toBeInstanceOf(ApiError);
    expect(err.status).toBe(status);
    expect(err.message).toBe(expected);
  });

  it('204 resolves to null', async () => {
    fetchMock.mockResolvedValue(res(204));
    await expect(sentiFetch('/x')).resolves.toBeNull();
  });
});

describe('endpoint contracts', () => {
  it('encodes listApprovals query params', async () => {
    const api = installFakeApi({ 'GET /api/v2/approvals': { body: { approvals: [] } } });
    await listApprovals('ten ant&1', 'pending');
    expect(api.calls[0].url).toBe('/api/v2/approvals?tenant_id=ten%20ant%261&status=pending');
  });

  it('approve/reject post the decider; reject sends null reason by default', async () => {
    const api = installFakeApi({
      'POST /api/v2/approvals/r1/approve': { body: {} },
      'POST /api/v2/approvals/r2/reject': { body: {} },
    });
    await approveRequest('r1', 'Jane');
    await rejectRequest('r2', 'Jane');
    expect(api.calls[0].body).toEqual({ decided_by: 'Jane' });
    expect(api.calls[1].body).toEqual({ decided_by: 'Jane', reason: null });
  });

  it('recordSale posts the idempotency key in the body', async () => {
    const api = installFakeApi({ 'POST /api/v2/workspace/ledger/sale': { body: { journal_id: 'j1' } } });
    await recordSale({ amount: 10, payment_method: 'cash', idempotency_key: 'k' });
    expect(api.calls[0].body).toEqual({ amount: 10, payment_method: 'cash', idempotency_key: 'k' });
  });

  it('authMe hits /auth/me', async () => {
    const api = installFakeApi({ 'GET /api/v2/auth/me': { body: { tenant_id: 't' } } });
    await expect(authMe()).resolves.toEqual({ tenant_id: 't' });
    expect(api.calls[0].path).toBe('/api/v2/auth/me');
  });
});
