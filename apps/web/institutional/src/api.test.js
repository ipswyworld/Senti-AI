import { beforeEach, describe, expect, it, vi } from 'vitest';
import { authHeader, callsTo, jsonResponse, mockFetch } from '../../test-utils/fetch.js';
import * as api from './api.js';

let loc;
beforeEach(() => {
  loc = { href: 'http://localhost/' };
  vi.stubGlobal('location', loc);
});

describe('token helpers', () => {
  it('round-trips through localStorage under the institutional key', () => {
    expect(api.getToken()).toBe('');
    api.setToken('abc');
    expect(localStorage.getItem('senti_institutional_token')).toBe('abc');
    expect(api.getToken()).toBe('abc');
    api.clearToken();
    expect(api.getToken()).toBe('');
  });
});

describe('sentiFetch', () => {
  it('sends the institutional token as a Bearer credential', async () => {
    api.setToken('inst-tok');
    const fetchMock = mockFetch({ '/api/v2/auth/me': {} });
    await api.authMe();
    expect(authHeader(callsTo(fetchMock, '/api/v2/auth/me')[0][1])).toBe('Bearer inst-tok');
  });

  it('401 clears the token, redirects and throws', async () => {
    api.setToken('stale');
    mockFetch({ '/api/v2/auth/me': jsonResponse({}, { status: 401 }) });
    await expect(api.authMe()).rejects.toMatchObject({ name: 'ApiError', status: 401 });
    expect(api.getToken()).toBe('');
    expect(loc.href).toBe('/login');
  });

  it('401 from the login endpoint itself does not redirect (wrong email)', async () => {
    mockFetch({ '/api/v2/auth/institutional/login': jsonResponse({ error: 'Unknown institution' }, { status: 401 }) });
    await expect(api.authLogin('x@y.z')).rejects.toMatchObject({ status: 401 });
    expect(loc.href).toBe('http://localhost/');
  });

  it.each([
    [403, { error: 'Compliance role required' }, 'Compliance role required'],
    [409, { message: 'Case already closed' }, 'Case already closed'],
    [429, { error: 'Slow down' }, 'Slow down'],
  ])('%i keeps the server message and status', async (status, body, message) => {
    mockFetch({ '/x': jsonResponse(body, { status }) });
    const err = await api.sentiFetch('/x').catch((e) => e);
    expect(err).toBeInstanceOf(api.ApiError);
    expect(err).toMatchObject({ status, message });
  });

  it.each([
    [403, /permission/i],
    [409, /conflict/i],
    [429, /too many requests/i],
  ])('%i with an empty body still reads sensibly', async (status, pattern) => {
    mockFetch({ '/x': new Response('', { status }) });
    const err = await api.sentiFetch('/x').catch((e) => e);
    expect(err.message).toMatch(pattern);
  });

  it('wraps network failure as ApiError(0)', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')));
    await expect(api.listBranches()).rejects.toMatchObject({ status: 0 });
  });

  it('non-JSON 200 is an error, 204 is null', async () => {
    mockFetch({ '/a': new Response('nope', { status: 200 }), '/b': new Response(null, { status: 204 }) });
    await expect(api.sentiFetch('/a')).rejects.toBeInstanceOf(api.ApiError);
    await expect(api.sentiFetch('/b')).resolves.toBeNull();
  });
});

describe('endpoints', () => {
  it('authRegister posts the real field names and defaults country_code to null', async () => {
    const fetchMock = mockFetch({ 'POST /api/v2/auth/institutional/register': { token: 't' } });
    await api.authRegister('Acme SACCO', 'Jane', 'j@acme.co.ke');
    expect(JSON.parse(callsTo(fetchMock, '/api/v2/auth/institutional/register')[0][1].body)).toEqual({
      org_name: 'Acme SACCO',
      name: 'Jane',
      email: 'j@acme.co.ke',
      country_code: null,
    });
  });

  it('switchWorkspace stores the freshly scoped token it gets back', async () => {
    api.setToken('old');
    mockFetch({ 'POST /api/v2/auth/workspaces/switch': { token: 'scoped' } });
    await api.switchWorkspace('tenant-2');
    expect(api.getToken()).toBe('scoped');
  });

  it('switchWorkspace keeps the old token when the switch is refused', async () => {
    api.setToken('old');
    mockFetch({ 'POST /api/v2/auth/workspaces/switch': jsonResponse({ error: 'Not a member' }, { status: 403 }) });
    await expect(api.switchWorkspace('tenant-9')).rejects.toMatchObject({ status: 403 });
    expect(api.getToken()).toBe('old');
  });

  it('encodes query parameters', async () => {
    const fetchMock = mockFetch({ '/api/v2/compliance/cases': [], '/api/v2/institutional/loans/applications': [] });
    await api.listCases('on hold&1');
    await api.listLoanApplications();
    await api.listLoanApplications('submitted');
    expect(callsTo(fetchMock, '/api/v2/compliance/cases')[0][0].searchParams.get('status')).toBe('on hold&1');
    const loans = callsTo(fetchMock, '/api/v2/institutional/loans/applications');
    expect(loans[0][0].search).toBe('');
    expect(loans[1][0].searchParams.get('status')).toBe('submitted');
  });

  it('decideLoanApplication sends nulls (not undefined) for optional fields', async () => {
    const fetchMock = mockFetch({ 'PATCH /api/v2/institutional/loans/applications/l1/decision': {} });
    await api.decideLoanApplication('l1', 'approved');
    expect(JSON.parse(callsTo(fetchMock, '/api/v2/institutional/loans/applications/l1/decision')[0][1].body)).toEqual({
      decision: 'approved',
      approved_amount: null,
      decision_reason: null,
    });
  });

  it('authLogout never rejects', async () => {
    mockFetch({ '/api/v2/auth/logout': jsonResponse({}, { status: 500 }) });
    await expect(api.authLogout()).resolves.toBeNull();
  });
});
