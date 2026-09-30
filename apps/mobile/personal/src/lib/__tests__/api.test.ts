import AsyncStorage from '@react-native-async-storage/async-storage';
import {
  api,
  ApiError,
  authApi,
  chatApi,
  clearToken,
  getToken,
  parseErrorBody,
  setToken,
  transactionsApi,
} from '../api';

type FakeResponse = {
  status: number;
  ok: boolean;
  statusText?: string;
  headers: { get: (k: string) => string | null };
  json: () => Promise<any>;
};

function res(status: number, body?: any, headers: Record<string, string> = {}): FakeResponse {
  return {
    status,
    ok: status >= 200 && status < 300,
    statusText: `status ${status}`,
    headers: { get: (k: string) => headers[k] ?? headers[k.toLowerCase()] ?? null },
    json: async () => {
      if (body === undefined) throw new Error('no body');
      return body;
    },
  };
}

const fetchMock = jest.fn();

beforeEach(async () => {
  fetchMock.mockReset();
  (global as any).fetch = fetchMock;
  await AsyncStorage.clear();
});

describe('token storage helpers', () => {
  it('round-trips and clears the token', async () => {
    expect(await getToken()).toBeNull();
    await setToken('abc');
    expect(await getToken()).toBe('abc');
    await clearToken();
    expect(await getToken()).toBeNull();
  });
});

describe('request headers', () => {
  it('sends the bearer token and platform header when a token is stored', async () => {
    await setToken('tok-123');
    fetchMock.mockResolvedValue(res(200, { ok: true }));
    await api.get('/api/v2/ping');
    const [url, init] = fetchMock.mock.calls[0];
    expect(url).toBe('http://api.test/api/v2/ping');
    expect(init.method).toBe('GET');
    expect(init.headers.Authorization).toBe('Bearer tok-123');
    expect(init.headers['X-Platform']).toBe('mobile-personal');
    expect(init.headers['Content-Type']).toBe('application/json');
  });

  it('omits Authorization when signed out', async () => {
    fetchMock.mockResolvedValue(res(200, {}));
    await api.get('/api/v2/ping');
    expect(fetchMock.mock.calls[0][1].headers.Authorization).toBeUndefined();
  });

  it('encodes query params and JSON bodies', async () => {
    fetchMock.mockResolvedValue(res(200, {}));
    await api.get('/api/v2/chat/search', { q: 'a b&c' });
    expect(fetchMock.mock.calls[0][0]).toBe('http://api.test/api/v2/chat/search?q=a+b%26c');
    await api.post('/x', { a: 1 });
    expect(fetchMock.mock.calls[1][1].body).toBe('{"a":1}');
  });

  it('forwards extra headers such as Idempotency-Key', async () => {
    fetchMock.mockResolvedValue(res(200, {}));
    await api.post('/api/v2/pay', { amount: 5 }, { headers: { 'Idempotency-Key': 'k1' } });
    expect(fetchMock.mock.calls[0][1].headers['Idempotency-Key']).toBe('k1');
  });

  it('returns undefined for 204', async () => {
    fetchMock.mockResolvedValue(res(204));
    await expect(api.delete('/x')).resolves.toBeUndefined();
  });
});

describe('error handling', () => {
  it('maps a thrown fetch to network_error (status 0)', async () => {
    fetchMock.mockRejectedValue(new TypeError('Network request failed'));
    const err = await api.get('/x').catch((e) => e);
    expect(err).toBeInstanceOf(ApiError);
    expect(err.message).toBe('network_error');
    expect(err.status).toBe(0);
  });

  it('401 clears the stored token and reports session_expired', async () => {
    await setToken('stale');
    fetchMock.mockResolvedValue(res(401, { error: { code: 'UNAUTHORIZED', message: 'expired' } }));
    const err = await api.get('/api/v2/me/transactions').catch((e) => e);
    expect(err.message).toBe('session_expired');
    expect(err.status).toBe(401);
    expect(await getToken()).toBeNull();
  });

  it('401 from login is bad credentials: keeps token, surfaces the server message', async () => {
    await setToken('existing');
    fetchMock.mockResolvedValue(res(401, { error: { code: 'UNAUTHORIZED', message: 'Unknown phone' } }));
    const err = await authApi.login('0700').catch((e) => e);
    expect(err.message).toBe('Unknown phone');
    expect(await getToken()).toBe('existing');
  });

  it('403 surfaces the structured server message, not [object Object]', async () => {
    fetchMock.mockResolvedValue(res(403, { error: { code: 'FORBIDDEN', message: 'Not allowed' } }));
    const err = await api.post('/x', {}).catch((e) => e);
    expect(err.status).toBe(403);
    expect(err.code).toBe('FORBIDDEN');
    expect(err.message).toBe('Not allowed');
    expect(String(err.message)).not.toContain('[object');
  });

  it('409 carries the CONFLICT code', async () => {
    fetchMock.mockResolvedValue(res(409, { error: { code: 'CONFLICT', message: 'Request already in progress' } }));
    const err = await api.post('/x', {}).catch((e) => e);
    expect(err.status).toBe(409);
    expect(err.code).toBe('CONFLICT');
    expect(err.message).toBe('Request already in progress');
  });

  it('429 exposes Retry-After seconds', async () => {
    fetchMock.mockResolvedValue(
      res(429, { error: { code: 'RATE_LIMITED', message: 'slow down' } }, { 'Retry-After': '12' }),
    );
    const err = await api.get('/x').catch((e) => e);
    expect(err.status).toBe(429);
    expect(err.retryAfterSecs).toBe(12);
  });

  it('429 without a numeric Retry-After yields null', async () => {
    fetchMock.mockResolvedValue(
      res(429, { error: { code: 'RATE_LIMITED', message: 'x' } }, { 'Retry-After': 'Wed, 21 Oct' }),
    );
    const err = await api.get('/x').catch((e) => e);
    expect(err.retryAfterSecs).toBeNull();
  });

  it('uses statusText when a 500 body is not JSON', async () => {
    fetchMock.mockResolvedValue({ ...res(500), json: async () => { throw new Error('html'); } });
    const err = await api.get('/x').catch((e) => e);
    expect(err.status).toBe(500);
    expect(err.message).toBe('status 500');
  });
});

describe('parseErrorBody', () => {
  it('handles nested, string, message and empty shapes', () => {
    expect(parseErrorBody({ error: { code: 'X', message: 'm' } }, 'f')).toEqual({ message: 'm', code: 'X' });
    expect(parseErrorBody({ error: { code: 'X' } }, 'f')).toEqual({ message: 'X', code: 'X' });
    expect(parseErrorBody({ error: 'plain' }, 'f')).toEqual({ message: 'plain', code: null });
    expect(parseErrorBody({ message: 'legacy' }, 'f')).toEqual({ message: 'legacy', code: null });
    expect(parseErrorBody({}, 'f')).toEqual({ message: 'f', code: null });
    expect(parseErrorBody(null, 'f')).toEqual({ message: 'f', code: null });
  });
});

describe('endpoint contracts', () => {
  it('login posts {phone} only', async () => {
    fetchMock.mockResolvedValue(res(200, { token: 't' }));
    await authApi.login('0712345678');
    const [url, init] = fetchMock.mock.calls[0];
    expect(url).toBe('http://api.test/api/v2/auth/login');
    expect(JSON.parse(init.body)).toEqual({ phone: '0712345678' });
  });

  it('sendMessage posts {content, thread_id} with null when no thread', async () => {
    fetchMock.mockResolvedValue(res(200, {}));
    await chatApi.sendMessage('hi');
    expect(JSON.parse(fetchMock.mock.calls[0][1].body)).toEqual({ content: 'hi', thread_id: null });
  });

  it('transactions.create posts the ledger fields', async () => {
    fetchMock.mockResolvedValue(res(200, {}));
    await transactionsApi.create({ amount_kes: 10, direction: 'expense' });
    expect(fetchMock.mock.calls[0][0]).toBe('http://api.test/api/v2/me/transactions');
    expect(fetchMock.mock.calls[0][1].method).toBe('POST');
  });
});
