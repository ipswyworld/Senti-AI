import { beforeEach, describe, expect, it, vi } from 'vitest';
import { authHeader, callsTo, jsonResponse, mockFetch } from '../../test-utils/fetch.js';
import {
  ApiError,
  authLogin,
  authLogout,
  authMe,
  createTransaction,
  getCurrencyRates,
  searchChat,
  replyToMessage,
  sendMessage,
  sentiFetch,
  uploadDocument,
} from './api';

// window.location.href = '/login' would make jsdom log "not implemented: navigation".
let loc: { href: string };
beforeEach(() => {
  loc = { href: 'http://localhost/dashboard' };
  vi.stubGlobal('location', loc);
});

describe('sentiFetch: auth header', () => {
  it('sends the stored token as a Bearer credential', async () => {
    localStorage.setItem('senti_token', 'tok-123');
    const fetchMock = mockFetch({ '/api/v2/auth/me': { tier: 'personal' } });
    await authMe();
    const [[url, init]] = callsTo(fetchMock, '/api/v2/auth/me');
    expect(url.pathname).toBe('/api/v2/auth/me');
    expect(authHeader(init)).toBe('Bearer tok-123');
    expect(init.headers['Content-Type']).toBe('application/json');
  });

  it('sends no Authorization header at all when signed out', async () => {
    const fetchMock = mockFetch({ '/api/v2/auth/login': { token: 't' } });
    await authLogin('0712345678');
    const [[, init]] = callsTo(fetchMock, '/api/v2/auth/login');
    expect(authHeader(init)).toBeUndefined();
    expect(init.method).toBe('POST');
    expect(JSON.parse(init.body)).toEqual({ phone: '0712345678' });
  });

  it('lets a caller-supplied header override the defaults', async () => {
    const fetchMock = mockFetch({ '/x': {} });
    await sentiFetch('/x', { headers: { 'X-Trace': '1' } });
    expect(fetchMock.mock.calls[0][1].headers['X-Trace']).toBe('1');
  });
});

describe('sentiFetch: error handling', () => {
  it('401 clears the token, redirects to /login and throws ApiError(401)', async () => {
    localStorage.setItem('senti_token', 'stale');
    mockFetch({ '/api/v2/auth/me': jsonResponse({ error: 'expired' }, { status: 401 }) });
    await expect(authMe()).rejects.toMatchObject({ name: 'ApiError', status: 401 });
    expect(localStorage.getItem('senti_token')).toBeNull();
    expect(loc.href).toBe('/login');
  });

  it('401 on a public auth path does not redirect (wrong credentials, already on the form)', async () => {
    mockFetch({ '/api/v2/auth/login': jsonResponse({}, { status: 401 }) });
    await expect(authLogin('0700000000')).rejects.toMatchObject({ status: 401 });
    expect(loc.href).toBe('http://localhost/dashboard');
  });

  it.each([
    [403, { error: 'Staff only' }, 'Staff only'],
    [409, { message: 'Already exists' }, 'Already exists'],
    [429, { error: 'Slow down' }, 'Slow down'],
    [500, { error: { message: 'boom' } }, 'boom'],
  ])('%i surfaces the server message and status', async (status, body, message) => {
    mockFetch({ '/x': jsonResponse(body, { status }) });
    const err = await sentiFetch<never>('/x').catch((e) => e);
    expect(err).toBeInstanceOf(ApiError);
    expect(err.status).toBe(status);
    expect(err.message).toBe(message);
  });

  it.each([
    [403, /permission/i],
    [409, /conflict/i],
    [429, /too many requests/i],
    [502, /request failed/i],
  ])('%i with an empty body still gets a useful message', async (status, pattern) => {
    mockFetch({ '/x': new Response('', { status }) });
    const err = await sentiFetch<never>('/x').catch((e) => e);
    expect(err.status).toBe(status);
    expect(err.message).toMatch(pattern);
  });

  it('429 exposes Retry-After so callers can back off', async () => {
    mockFetch({ '/x': new Response('', { status: 429, headers: { 'Retry-After': '30' } }) });
    const err = await sentiFetch<never>('/x').catch((e) => e);
    expect(err.retryAfter).toBe(30);
  });

  it('a network failure becomes ApiError(0), not a swallowed null', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')));
    await expect(authMe()).rejects.toMatchObject({ name: 'ApiError', status: 0 });
  });

  it('a user abort is re-thrown as-is so the UI can tell "stopped" from "failed"', async () => {
    const abort = Object.assign(new Error('aborted'), { name: 'AbortError' });
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(abort));
    const err = await sendMessage('t1', 'hi', { signal: new AbortController().signal }).catch((e) => e);
    expect(err).toBe(abort);
  });

  it('204 resolves to null', async () => {
    mockFetch({ 'DELETE /api/v2/chat/thread/t1': new Response(null, { status: 204 }) });
    await expect(sentiFetch('/api/v2/chat/thread/t1', { method: 'DELETE' })).resolves.toBeNull();
  });

  it('a 200 with a non-JSON body is a failure, not a raw SyntaxError', async () => {
    mockFetch({ '/x': new Response('<html>bad gateway</html>', { status: 200 }) });
    const err = await sentiFetch<never>('/x').catch((e) => e);
    expect(err).toBeInstanceOf(ApiError);
  });

  it('authLogout never rejects (the caller is signing out regardless)', async () => {
    mockFetch({ '/api/v2/auth/logout': jsonResponse({ error: 'x' }, { status: 500 }) });
    await expect(authLogout()).resolves.toBeNull();
  });
});

describe('request shaping', () => {
  it('encodes user input placed in query strings', async () => {
    const fetchMock = mockFetch({ '/api/v2/chat/search': [], '/api/v2/currency/rates': {} });
    await searchChat('rent & food?');
    await getCurrencyRates('K E S');
    expect(callsTo(fetchMock, '/api/v2/chat/search')[0][0].searchParams.get('q')).toBe('rent & food?');
    expect(callsTo(fetchMock, '/api/v2/currency/rates')[0][0].search).toBe('?base=K%20E%20S');
  });

  it('sendMessage posts thread_id and content and forwards the abort signal', async () => {
    const fetchMock = mockFetch({ 'POST /api/v2/chat/message': { ok: true } });
    const ctl = new AbortController();
    await sendMessage('t9', 'hello', { signal: ctl.signal });
    const [[, init]] = callsTo(fetchMock, '/api/v2/chat/message');
    expect(JSON.parse(init.body)).toEqual({ thread_id: 't9', content: 'hello' });
    expect(init.signal).toBe(ctl.signal);
  });

  it('replyToMessage gives a reply the role and content a message bubble needs', () => {
    const message = replyToMessage({
      message_id: 'm1', thread_id: 't1', response: 'VAT is KES 160', fee_used: true, response_type: 'FEE', latency_ms: 12,
      trust_assessment: { hallucination_risk: 'low', grounded_by_fee: true, source_count: 1, summary: '' },
    });
    expect(message).toMatchObject({ message_id: 'm1', role: 'assistant', content: 'VAT is KES 160', response_type: 'FEE' });
  });

  it('createTransaction passes the collected fields through untouched', async () => {
    const fetchMock = mockFetch({ 'POST /api/v2/me/transactions': { id: 1 } });
    const fields = { amount_kes: 250, direction: 'expense' as const, category: 'food', description: 'lunch' };
    await createTransaction(fields);
    expect(JSON.parse(callsTo(fetchMock, '/api/v2/me/transactions')[0][1].body)).toEqual(fields);
  });
});

describe('uploadDocument', () => {
  const file = new File(['x'], 'r.png', { type: 'image/png' });

  it('sends multipart form data with a Bearer token and no forced JSON content type', async () => {
    localStorage.setItem('senti_token', 'tok');
    const fetchMock = mockFetch({ '/api/v2/business/ocr/process': { ok: true } });
    await uploadDocument(file, 'tenant-1', 'invoice');
    const [[, init]] = callsTo(fetchMock, '/api/v2/business/ocr/process');
    expect(authHeader(init)).toBe('Bearer tok');
    expect(init.headers['Content-Type']).toBeUndefined();
    expect(init.body).toBeInstanceOf(FormData);
    expect(init.body.get('tenant_id')).toBe('tenant-1');
    expect(init.body.get('document_type')).toBe('invoice');
  });

  it('handles an expired session like every other request (regression: it used to ignore 401)', async () => {
    localStorage.setItem('senti_token', 'stale');
    mockFetch({ '/api/v2/business/ocr/process': jsonResponse({}, { status: 401 }) });
    await expect(uploadDocument(file, 't')).rejects.toMatchObject({ status: 401 });
    expect(localStorage.getItem('senti_token')).toBeNull();
    expect(loc.href).toBe('/login');
  });

  it.each([[403], [409], [429]])('%i is thrown with its status', async (status) => {
    mockFetch({ '/api/v2/business/ocr/process': new Response('', { status }) });
    await expect(uploadDocument(file, 't')).rejects.toMatchObject({ name: 'ApiError', status });
  });

  it('network failure is an ApiError(0)', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('offline')));
    await expect(uploadDocument(file, 't')).rejects.toMatchObject({ status: 0 });
  });
});
