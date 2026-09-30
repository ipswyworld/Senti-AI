import { beforeEach, describe, expect, it, vi } from 'vitest';
import { authHeader, callsTo, jsonResponse, mockFetch } from '../../../apps/web/test-utils/fetch.js';
import { api, authApi, adminApi, track } from './api';
import { useAuthStore } from '../stores/authStore';

let loc: { href: string };

beforeEach(() => {
  loc = { href: 'http://localhost/' };
  vi.stubGlobal('location', loc);
  useAuthStore.setState({ user: null, token: null });
  vi.spyOn(console, 'error').mockImplementation(() => {});
  vi.spyOn(console, 'warn').mockImplementation(() => {});
});

const signIn = (token = 'staff-jwt') =>
  useAuthStore.setState({
    token,
    user: { user_id: 'u1', employee_id: 'E1', work_email: 'a@senti.ai', display_name: 'A', role: 'cto', roles: ['cto'], mfa_enabled: false, last_login_at: null },
  });

describe('request: auth header and params', () => {
  it('sends the staff token as a Bearer credential', async () => {
    signIn();
    const fetchMock = mockFetch({ '/api/v2/admin/dashboard': { ok: 1 } });
    await adminApi.dashboard();
    expect(authHeader(callsTo(fetchMock, '/api/v2/admin/dashboard')[0][1])).toBe('Bearer staff-jwt');
  });

  it('sends no Authorization header when signed out', async () => {
    const fetchMock = mockFetch({ '/x': {} });
    await api.get('/x');
    expect(authHeader(fetchMock.mock.calls[0][1])).toBeUndefined();
  });

  it('serialises params and drops undefined/null ones', async () => {
    const fetchMock = mockFetch({ '/x': {} });
    await api.get('/x', { a: 1, b: undefined, c: null, d: 'x y' });
    const url = callsTo(fetchMock, '/x')[0][0];
    expect(url.searchParams.get('a')).toBe('1');
    expect(url.searchParams.has('b')).toBe(false);
    expect(url.searchParams.has('c')).toBe(false);
    expect(url.searchParams.get('d')).toBe('x y');
  });

  it('JSON-encodes bodies and uses the right verb', async () => {
    const fetchMock = mockFetch({ '/x': {} });
    await api.post('/x', { a: 1 });
    await api.patch('/x', { b: 2 });
    await api.put('/x', { c: 3 });
    await api.delete('/x');
    expect(fetchMock.mock.calls.map(([, i]) => i.method)).toEqual(['POST', 'PATCH', 'PUT', 'DELETE']);
    expect(JSON.parse(fetchMock.mock.calls[0][1].body)).toEqual({ a: 1 });
    expect(fetchMock.mock.calls[3][1].body).toBeUndefined();
  });
});

describe('request: error handling', () => {
  it('401 with a session logs the staff member out and throws "Session expired"', async () => {
    signIn();
    mockFetch({ '/x': jsonResponse({ error: 'expired' }, { status: 401 }) });
    await expect(api.get('/x')).rejects.toMatchObject({ name: 'ApiError', status: 401, message: 'Session expired' });
    expect(useAuthStore.getState().token).toBeNull();
    expect(loc.href).toBe('/login');
  });

  it('a wrong password on the login form shows the server message and does NOT bounce/reload the page (regression)', async () => {
    mockFetch({ 'POST /api/v2/auth/staff/login': jsonResponse({ error: 'Invalid credentials' }, { status: 401 }) });
    const err: any = await authApi.login('a@senti.ai', 'bad').catch((e) => e);
    expect(err).toMatchObject({ status: 401, message: 'Invalid credentials' });
    expect(loc.href).toBe('http://localhost/');
  });

  it.each([
    [403, { error: 'Requires compliance_officer' }, 'Requires compliance_officer'],
    [409, { message: 'Approval already decided' }, 'Approval already decided'],
    [429, { error: 'Rate limited' }, 'Rate limited'],
    [500, { error: { message: 'kaboom' } }, 'kaboom'],
  ])('%i keeps status and the server message', async (status, body, message) => {
    signIn();
    mockFetch({ '/x': jsonResponse(body, { status }) });
    await expect(api.get('/x')).rejects.toMatchObject({ name: 'ApiError', status, message });
    expect(useAuthStore.getState().token).toBe('staff-jwt'); // not a logout
  });

  it.each([
    [403, /permission/i],
    [409, /conflict/i],
    [429, /too many requests/i],
  ])('%i with an empty body still reads sensibly', async (status, pattern) => {
    signIn();
    mockFetch({ '/x': new Response('', { status }) });
    await expect(api.get('/x')).rejects.toMatchObject({ status, message: expect.stringMatching(pattern) });
  });

  it('a network failure is re-thrown (not faked with mock data) unless the dev flag is explicitly on', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')));
    await expect(api.get('/api/v2/admin/tenants')).rejects.toThrow(/failed to fetch/i);
  });

  it('mock fallback requires BOTH dev mode and VITE_ENABLE_MOCK_FALLBACK=true', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')));
    vi.stubEnv('VITE_ENABLE_MOCK_FALLBACK', 'true');
    vi.stubEnv('DEV', false as any);
    await expect(api.get('/api/v2/admin/tenants')).rejects.toThrow();
    vi.stubEnv('DEV', true as any);
    const data: any = await api.get('/api/v2/admin/tenants');
    expect(Array.isArray(data)).toBe(true);
    expect(console.warn).toHaveBeenCalledWith(expect.stringContaining('[MOCK DATA]'));
  });

  it('a real 5xx is never masked by mock data even with the flag on', async () => {
    vi.stubEnv('VITE_ENABLE_MOCK_FALLBACK', 'true');
    mockFetch({ '/api/v2/admin/tenants': jsonResponse({ error: 'db down' }, { status: 503 }) });
    await expect(api.get('/api/v2/admin/tenants')).rejects.toMatchObject({ status: 503, message: 'db down' });
  });

  it('204 resolves to undefined', async () => {
    mockFetch({ 'DELETE /x': new Response(null, { status: 204 }) });
    await expect(api.delete('/x')).resolves.toBeUndefined();
  });
});

describe('track (fire-and-forget analytics)', () => {
  it('posts the event but never throws into the caller when the call fails', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('offline')));
    expect(() => track('page_view', { path: '/' })).not.toThrow();
    await new Promise((r) => setTimeout(r, 0));
  });

  it('sends the control_centre app tag', async () => {
    const fetchMock = mockFetch({ 'POST /api/v2/analytics/track': {} });
    track('page_view', { path: '/x' });
    await vi.waitFor(() => expect(fetchMock).toHaveBeenCalled());
    expect(JSON.parse(fetchMock.mock.calls[0][1].body)).toEqual({ event: 'page_view', app: 'control_centre', properties: { path: '/x' } });
  });
});

describe('authApi', () => {
  it('login posts to the real staff endpoint', async () => {
    const fetchMock = mockFetch({ 'POST /api/v2/auth/staff/login': { token: 't', staff_id: 's', display_name: 'D', role: 'cto', expires_in: 1 } });
    await authApi.login('a@senti.ai', 'pw');
    expect(JSON.parse(callsTo(fetchMock, '/api/v2/auth/staff/login')[0][1].body)).toEqual({ email: 'a@senti.ai', password: 'pw' });
  });
});
