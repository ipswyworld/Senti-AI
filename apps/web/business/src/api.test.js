import { beforeEach, describe, expect, it, vi } from 'vitest';
import { authHeader, callsTo, jsonResponse, mockFetch } from '../../test-utils/fetch.js';
import {
  ApiError,
  approveRequest,
  changeMemberRole,
  downloadVatExport,
  issueInvoice,
  parseErrorBody,
  authMe,
  getToken,
  listApprovals,
  listBusinessEntities,
  recordSale,
  sentiFetch,
} from './api.js';

let loc;
beforeEach(() => {
  loc = { href: 'http://localhost/dashboard' };
  vi.stubGlobal('location', loc);
});

describe('token lookup', () => {
  it('prefers the business cookie over the legacy localStorage token', () => {
    document.cookie = 'senti_business_token=cookie-tok; path=/';
    localStorage.setItem('senti_token', 'ls-tok');
    expect(getToken()).toBe('cookie-tok');
  });

  it('falls back to localStorage, then to empty', () => {
    expect(getToken()).toBe('');
    localStorage.setItem('senti_token', 'ls-tok');
    expect(getToken()).toBe('ls-tok');
  });
});

describe('sentiFetch', () => {
  it('sends the token as a Bearer credential', async () => {
    document.cookie = 'senti_business_token=cookie-tok; path=/';
    const fetchMock = mockFetch({ '/api/v2/auth/me': { tenant_id: 't1' } });
    await authMe();
    expect(authHeader(callsTo(fetchMock, '/api/v2/auth/me')[0][1])).toBe('Bearer cookie-tok');
  });

  it('omits Authorization when there is no token', async () => {
    const fetchMock = mockFetch({ '/x': {} });
    await sentiFetch('/x');
    expect(authHeader(fetchMock.mock.calls[0][1])).toBeUndefined();
  });

  it('401 clears the cookie + token, redirects, and THROWS (it used to resolve null and hide the failure)', async () => {
    document.cookie = 'senti_business_token=stale; path=/';
    localStorage.setItem('senti_token', 'stale');
    mockFetch({ '/x': jsonResponse({ error: 'expired' }, { status: 401 }) });
    await expect(sentiFetch('/x')).rejects.toMatchObject({ name: 'ApiError', status: 401 });
    expect(document.cookie).not.toContain('senti_business_token=stale');
    expect(localStorage.getItem('senti_token')).toBeNull();
    expect(loc.href).toBe('/login');
  });

  it.each([
    [403, { error: 'Not a member of this tenant' }, 'Not a member of this tenant'],
    [409, { message: 'Already decided' }, 'Already decided'],
    [429, { error: 'Slow down' }, 'Slow down'],
    [500, { error: { message: 'boom' } }, 'boom'],
  ])('%i keeps the server message and status', async (status, body, message) => {
    mockFetch({ '/x': jsonResponse(body, { status }) });
    const err = await sentiFetch('/x').catch((e) => e);
    expect(err).toBeInstanceOf(ApiError);
    expect(err).toMatchObject({ status, message });
  });

  it.each([
    [403, /permission/i],
    [409, /conflict/i],
    [429, /too many requests/i],
  ])('%i with an empty body still reads sensibly', async (status, pattern) => {
    mockFetch({ '/x': new Response('', { status }) });
    const err = await sentiFetch('/x').catch((e) => e);
    expect(err.status).toBe(status);
    expect(err.message).toMatch(pattern);
  });

  it('429 exposes Retry-After', async () => {
    mockFetch({ '/x': new Response('', { status: 429, headers: { 'Retry-After': '12' } }) });
    expect((await sentiFetch('/x').catch((e) => e)).retryAfter).toBe(12);
  });

  it('wraps a network failure as ApiError(0)', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')));
    await expect(sentiFetch('/x')).rejects.toMatchObject({ name: 'ApiError', status: 0 });
  });

  it('204 resolves to null; non-JSON 200 is an error', async () => {
    mockFetch({ '/a': new Response(null, { status: 204 }), '/b': new Response('<html/>', { status: 200 }) });
    await expect(sentiFetch('/a')).resolves.toBeNull();
    await expect(sentiFetch('/b')).rejects.toBeInstanceOf(ApiError);
  });
});

describe('request shaping', () => {
  it('listApprovals sends tenant_id and status as encoded query params', async () => {
    const fetchMock = mockFetch({ '/api/v2/approvals': { approvals: [] } });
    await listApprovals('ten ant&1');
    const [[url]] = callsTo(fetchMock, '/api/v2/approvals');
    expect(url.searchParams.get('tenant_id')).toBe('ten ant&1');
    expect(url.searchParams.get('status')).toBe('pending');
  });

  it('approveRequest posts the decider and a null reason by default', async () => {
    const fetchMock = mockFetch({ 'POST /api/v2/approvals/r1/approve': {} });
    await approveRequest('r1', 'admin-7');
    expect(JSON.parse(callsTo(fetchMock, '/api/v2/approvals/r1/approve')[0][1].body)).toEqual({
      decided_by: 'admin-7',
      reason: null,
    });
  });

  it('listBusinessEntities only adds entity_type when given', async () => {
    const fetchMock = mockFetch({ '/api/v2/workspace/entities': [] });
    await listBusinessEntities();
    await listBusinessEntities('CUSTOMER_DEBTOR');
    const calls = callsTo(fetchMock, '/api/v2/workspace/entities');
    expect(calls[0][0].search).toBe('');
    expect(calls[1][0].searchParams.get('entity_type')).toBe('CUSTOMER_DEBTOR');
  });

  it('ledger writes are POSTs with the input untouched', async () => {
    const fetchMock = mockFetch({ 'POST /api/v2/workspace/ledger/sale': { ok: true } });
    const input = { amount: 1200, customer: 'c1' };
    await recordSale(input);
    const [[, init]] = callsTo(fetchMock, '/api/v2/workspace/ledger/sale');
    expect(init.method).toBe('POST');
    expect(JSON.parse(init.body)).toEqual(input);
  });
});

describe('A-45 error shapes and requests', () => {
  it('the workspace role gate keeps its message, code and roles (it used to surface "workspace_role_required")', async () => {
    mockFetch({ '/x': jsonResponse({
      error: 'workspace_role_required',
      message: 'This needs the accountant role or higher in this workspace; you are cashier.',
      required_role: 'accountant',
      your_role: 'cashier',
    }, { status: 403 }) });
    const err = await sentiFetch('/x').catch((e) => e);
    expect(err).toMatchObject({
      status: 403,
      code: 'workspace_role_required',
      requiredRole: 'accountant',
      yourRole: 'cashier',
      message: 'This needs the accountant role or higher in this workspace; you are cashier.',
    });
  });

  it('business engine (FastAPI) errors read their detail', async () => {
    mockFetch({ '/a': jsonResponse({ detail: 'a line discount cannot exceed the line amount' }, { status: 400 }) });
    expect((await sentiFetch('/a').catch((e) => e)).message).toBe('a line discount cannot exceed the line amount');
    expect(parseErrorBody({ detail: [{ msg: 'field required' }] }).message).toBe('field required');
    expect(parseErrorBody({ error: { code: 'FORBIDDEN', message: 'nope' } })).toMatchObject({ code: 'FORBIDDEN', message: 'nope' });
  });

  it('invoice actions always send a JSON object body and never a tenant_id', async () => {
    const fetchMock = mockFetch({ 'POST /api/v2/business/invoices/i1/issue': {} });
    await issueInvoice('i1');
    const [[url, init]] = callsTo(fetchMock, '/api/v2/business/invoices/i1/issue');
    expect(JSON.parse(init.body)).toEqual({});
    expect(url.searchParams.get('tenant_id')).toBeNull();
  });

  it('downloadVatExport returns the CSV blob and the server file name', async () => {
    document.cookie = 'senti_business_token=tok; path=/';
    const fetchMock = mockFetch({
      '/api/v2/business/kra/vat-export': new Response('a,b\n', { status: 200, headers: { 'Content-Disposition': 'attachment; filename="vat_purchases_2026-11.csv"' } }),
    });
    const { blob, filename } = await downloadVatExport('2026-11', 'purchases');
    expect(filename).toBe('vat_purchases_2026-11.csv');
    expect(await blob.text()).toBe('a,b\n');
    const [[url, init]] = callsTo(fetchMock, '/api/v2/business/kra/vat-export');
    expect(url.searchParams.get('register')).toBe('purchases');
    expect(authHeader(init)).toBe('Bearer tok');
  });

  it('changeMemberRole is a PATCH with the role only', async () => {
    const fetchMock = mockFetch({ 'PATCH /api/v2/tenant/users/h1/role': { role: 'cashier' } });
    await changeMemberRole('h1', 'cashier');
    const [[, init]] = callsTo(fetchMock, '/api/v2/tenant/users/h1/role');
    expect(init.method).toBe('PATCH');
    expect(JSON.parse(init.body)).toEqual({ role: 'cashier' });
  });
});
