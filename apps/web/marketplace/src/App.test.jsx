import React from 'react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { axe } from 'vitest-axe';
import App, { ApiError, authHeaders, errorMessage, getToken, sentiFetch } from './App.jsx';
import { authHeader, callsTo, jsonResponse, mockFetch } from '../../test-utils/fetch.js';

const item = (over = {}) => ({
  slug: 'paye-calc',
  section_id: 'tools',
  item_type: 'tool',
  name: 'PAYE Calculator',
  tagline: 'Kenya PAYE in one tap',
  min_tier: 'personal',
  is_free: true,
  pricing_model: 'free',
  install_count: 120,
  rating_avg: 4.5,
  is_activated: false,
  is_featured: false,
  tags: [],
  ...over,
});

let alertSpy;
beforeEach(() => {
  alertSpy = vi.fn();
  vi.stubGlobal('alert', alertSpy);
  window.alert = alertSpy;
});

describe('token + error helpers', () => {
  it('getToken reads "token" first, then the Personal app\'s "senti_token"', () => {
    expect(getToken()).toBe('');
    localStorage.setItem('senti_token', 'personal-tok');
    expect(getToken()).toBe('personal-tok');
    localStorage.setItem('token', 'legacy-tok');
    expect(getToken()).toBe('legacy-tok');
  });

  it('authHeaders never emits a "Bearer " header with an empty token', () => {
    expect(authHeaders()).toEqual({});
    localStorage.setItem('senti_token', 't');
    expect(authHeaders({ 'X-A': '1' })).toEqual({ Authorization: 'Bearer t', 'X-A': '1' });
  });

  it.each([
    [{ error: 'nope' }, 409, 'nope'],
    [{ error: { message: 'nested' } }, 500, 'nested'],
    [{ message: 'plain' }, 400, 'plain'],
    [{}, 403, /permission/i],
    [{}, 429, /too many requests/i],
    [{}, 401, /session has expired/i],
    [{}, 502, /Request failed \(502\)/],
  ])('errorMessage(%j, %i)', (body, status, expected) => {
    const msg = errorMessage(body, status);
    if (expected instanceof RegExp) expect(msg).toMatch(expected);
    else expect(msg).toBe(expected);
  });
});

describe('sentiFetch', () => {
  it('sends the bearer token and throws ApiError with status for 403/409/429', async () => {
    localStorage.setItem('senti_token', 't');
    const fetchMock = mockFetch({ '/x': jsonResponse({ error: 'Not allowed' }, { status: 403 }) });
    const err = await sentiFetch('/x').catch((e) => e);
    expect(err).toBeInstanceOf(ApiError);
    expect(err).toMatchObject({ status: 403, message: 'Not allowed' });
    expect(authHeader(fetchMock.mock.calls[0][1])).toBe('Bearer t');

    mockFetch({ '/y': new Response('', { status: 429 }) });
    await expect(sentiFetch('/y')).rejects.toMatchObject({ status: 429, message: expect.stringMatching(/too many/i) });
    mockFetch({ '/z': jsonResponse({ message: 'dup' }, { status: 409 }) });
    await expect(sentiFetch('/z')).rejects.toMatchObject({ status: 409, message: 'dup' });
  });

  it('401 clears both token keys, redirects, and throws instead of resolving null', async () => {
    const loc = { href: 'http://localhost/' };
    vi.stubGlobal('location', loc);
    localStorage.setItem('token', 'a');
    localStorage.setItem('senti_token', 'b');
    mockFetch({ '/x': jsonResponse({}, { status: 401 }) });
    await expect(sentiFetch('/x')).rejects.toMatchObject({ status: 401 });
    expect(localStorage.getItem('token')).toBeNull();
    expect(localStorage.getItem('senti_token')).toBeNull();
    expect(loc.href).toBe('/login');
  });

  it('network failure becomes ApiError(0)', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('offline')));
    await expect(sentiFetch('/x')).rejects.toMatchObject({ name: 'ApiError', status: 0 });
  });
});

describe('Marketplace screen', () => {
  it('renders the catalog returned by the API', async () => {
    mockFetch({ '/api/v2/marketplace': { items: [item(), item({ slug: 'budget', name: 'Budget Coach' })] } });
    render(<App />);
    expect(await screen.findByText('PAYE Calculator')).toBeInTheDocument();
    expect(screen.getByText('Budget Coach')).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: /expand senti ai/i })).toBeInTheDocument();
  });

  it('sends the Personal app\'s senti_token as a Bearer credential (regression: only "token" was read)', async () => {
    localStorage.setItem('senti_token', 'personal-jwt');
    const fetchMock = mockFetch({ '/api/v2/marketplace': { items: [] } });
    render(<App />);
    await screen.findByText(/no addons found/i);
    expect(authHeader(callsTo(fetchMock, '/api/v2/marketplace')[0][1])).toBe('Bearer personal-jwt');
  });

  it('sends no Authorization header at all when signed out (not "Bearer ")', async () => {
    const fetchMock = mockFetch({ '/api/v2/marketplace': { items: [] } });
    render(<App />);
    await screen.findByText(/no addons found/i);
    expect(authHeader(callsTo(fetchMock, '/api/v2/marketplace')[0][1])).toBeUndefined();
  });

  it.each([
    [500, { error: 'catalog exploded' }, /catalog exploded/],
    [403, {}, /permission/i],
    [429, {}, /too many requests/i],
  ])('shows an honest error state for HTTP %i, never a fake catalog', async (status, body, pattern) => {
    mockFetch({ '/api/v2/marketplace': jsonResponse(body, { status }) });
    render(<App />);
    expect(await screen.findByText(/couldn't load the marketplace/i)).toBeInTheDocument();
    expect(screen.getByText(pattern)).toBeInTheDocument();
    expect(screen.queryByText('PAYE Calculator')).not.toBeInTheDocument();
  });

  it('a response without an items array is an empty catalog, not a crash', async () => {
    mockFetch({ '/api/v2/marketplace': {} });
    render(<App />);
    expect(await screen.findByText(/no addons found/i)).toBeInTheDocument();
  });

  it('network failure shows the error state with a working retry', async () => {
    let fail = true;
    mockFetch({
      '/api/v2/marketplace': () => {
        if (fail) throw new TypeError('Failed to fetch');
        return { items: [item()] };
      },
    });
    const user = userEvent.setup();
    render(<App />);
    expect(await screen.findByText(/couldn't load the marketplace/i)).toBeInTheDocument();
    fail = false;
    await user.click(screen.getByRole('button', { name: /try again/i }));
    expect(await screen.findByText('PAYE Calculator')).toBeInTheDocument();
  });

  it('typing in search re-queries with the search param', async () => {
    const fetchMock = mockFetch({ '/api/v2/marketplace': { items: [] } });
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText(/no addons found/i);
    await user.type(screen.getByPlaceholderText(/search tools/i), 'vat');
    await waitFor(() => {
      const last = callsTo(fetchMock, '/api/v2/marketplace').at(-1)[0];
      expect(last.searchParams.get('search')).toBe('vat');
    });
  });

  it('activating an item posts its slug and marks it installed', async () => {
    localStorage.setItem('senti_token', 'jwt');
    const fetchMock = mockFetch({
      '/api/v2/marketplace': { items: [item()] },
      'POST /api/v2/marketplace/activate': {},
    });
    const user = userEvent.setup();
    render(<App />);
    await user.click(await screen.findByRole('button', { name: /add free/i }));
    await waitFor(() => expect(screen.getByRole('button', { name: /installed/i })).toBeInTheDocument());
    const [[, init]] = callsTo(fetchMock, '/api/v2/marketplace/activate');
    expect(JSON.parse(init.body)).toEqual({ item_slug: 'paye-calc' });
    expect(authHeader(init)).toBe('Bearer jwt');
  });

  it('a refused activation (403/409) alerts the real reason and does not mark it installed', async () => {
    mockFetch({
      '/api/v2/marketplace': { items: [item()] },
      'POST /api/v2/marketplace/activate': jsonResponse({ error: { message: 'Upgrade required' } }, { status: 403 }),
    });
    const user = userEvent.setup();
    render(<App />);
    await user.click(await screen.findByRole('button', { name: /add free/i }));
    await waitFor(() => expect(alertSpy).toHaveBeenCalledWith(expect.stringContaining('Upgrade required')));
    expect(screen.queryByRole('button', { name: /installed/i })).not.toBeInTheDocument();
  });

  it('a rate-limited activation gets a readable message, not "Unknown error"', async () => {
    mockFetch({
      '/api/v2/marketplace': { items: [item()] },
      'POST /api/v2/marketplace/activate': new Response('', { status: 429 }),
    });
    const user = userEvent.setup();
    render(<App />);
    await user.click(await screen.findByRole('button', { name: /add free/i }));
    await waitFor(() => expect(alertSpy).toHaveBeenCalledWith(expect.stringMatching(/too many requests/i)));
  });

  it('a network failure during activation says nothing was activated', async () => {
    mockFetch({
      '/api/v2/marketplace': { items: [item()] },
      'POST /api/v2/marketplace/activate': () => { throw new TypeError('offline'); },
    });
    const user = userEvent.setup();
    render(<App />);
    await user.click(await screen.findByRole('button', { name: /add free/i }));
    await waitFor(() => expect(alertSpy).toHaveBeenCalledWith(expect.stringMatching(/nothing was activated/i)));
    expect(screen.queryByRole('button', { name: /installed/i })).not.toBeInTheDocument();
  });

  it('MCP connect refuses non-HTTPS server URLs without calling the API', async () => {
    const fetchMock = mockFetch({
      '/api/v2/marketplace': { items: [item({ slug: 'bank-mcp', name: 'Bank MCP', item_type: 'mcp', section_id: 'mcp' })] },
    });
    const user = userEvent.setup();
    render(<App />);
    await user.click(await screen.findByRole('button', { name: /^connect$/i }));
    await user.type(screen.getByPlaceholderText('https://...'), 'http://insecure.example.com');
    await user.click(screen.getByRole('button', { name: /connect server/i }));
    expect(alertSpy).toHaveBeenCalledWith(expect.stringMatching(/only secure https/i));
    expect(callsTo(fetchMock, '/api/v2/marketplace/connect-mcp')).toHaveLength(0);
  });

  it('MCP connect posts url + key over HTTPS with the bearer token', async () => {
    localStorage.setItem('senti_token', 'jwt');
    const fetchMock = mockFetch({
      '/api/v2/marketplace': { items: [item({ slug: 'bank-mcp', name: 'Bank MCP', item_type: 'mcp', section_id: 'mcp' })] },
      'POST /api/v2/marketplace/connect-mcp': {},
    });
    const user = userEvent.setup();
    render(<App />);
    await user.click(await screen.findByRole('button', { name: /^connect$/i }));
    await user.type(screen.getByPlaceholderText('https://...'), 'https://mcp.bank.example/sse');
    await user.type(screen.getByPlaceholderText('sk_live_...'), 'secret');
    await user.click(screen.getByRole('button', { name: /connect server/i }));
    await waitFor(() => expect(callsTo(fetchMock, '/api/v2/marketplace/connect-mcp')).toHaveLength(1));
    const [[, init]] = callsTo(fetchMock, '/api/v2/marketplace/connect-mcp');
    expect(JSON.parse(init.body)).toEqual({ item_slug: 'bank-mcp', server_url: 'https://mcp.bank.example/sse', api_key: 'secret' });
    expect(authHeader(init)).toBe('Bearer jwt');
  });
});

describe('accessibility (axe)', () => {
  it('catalog screen: list the violations that remain', async () => {
    mockFetch({ '/api/v2/marketplace': { items: [item()] } });
    const { container } = render(<App />);
    await screen.findByText('PAYE Calculator');
    const results = await axe(container);
    expect(results).toHaveNoViolations();
  });
});
