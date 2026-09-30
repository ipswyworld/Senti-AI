import React from 'react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { axe } from 'vitest-axe';
import DeveloperPortal, { apiErrorMessage } from './App.jsx';
import { authHeader, callsTo, jsonResponse, mockFetch } from '../../test-utils/fetch.js';

const signedInRoutes = (over = {}) => ({
  '/api/v2/developer/keys': [
    { key_id: 'k1', name: 'Prod backend', key_prefix: 'sk_live_ab12', environment: 'production', is_active: true, created_at: '2026-01-05T00:00:00Z' },
  ],
  '/api/v2/developer/webhooks': [],
  '/api/v2/developer/usage': { total_requests: 10, success_rate: 100, avg_latency_ms: 12, requests_today: 2, top_endpoints: [] },
  ...over,
});

const signIn = () => { document.cookie = 'senti_dev_token=dev-jwt; path=/'; };

beforeEach(() => {
  vi.stubGlobal('confirm', () => true);
  vi.stubGlobal('alert', vi.fn());
  vi.stubGlobal('location', { ...window.location, href: 'http://localhost/' });
});

describe('apiErrorMessage', () => {
  it.each([
    [{ error: 'bad phone' }, 400, 'bad phone'],
    [{ message: 'msg' }, 400, 'msg'],
    [{ detail: 'legacy' }, 400, 'legacy'],
    [{ error: { message: 'nested' } }, 500, 'nested'],
    [{}, 403, /permission/i],
    [{}, 409, /conflict/i],
    [{}, 429, /too many requests/i],
    [{}, 500, 'Request failed'],
  ])('%j / %i', (body, status, expected) => {
    const msg = apiErrorMessage(body, status);
    if (expected instanceof RegExp) expect(msg).toMatch(expected);
    else expect(msg).toBe(expected);
  });
});

describe('Developer Portal: signed out', () => {
  it('shows the authentication card and makes no API calls', () => {
    const fetchMock = mockFetch();
    render(<DeveloperPortal />);
    expect(screen.getByText(/developer portal authentication/i)).toBeInTheDocument();
    expect(screen.getByLabelText(/phone number/i)).toBeInTheDocument();
    expect(fetchMock).not.toHaveBeenCalled();
  });

  it('a failed login shows the SERVER message and does not sign in', async () => {
    mockFetch({ 'POST /api/v2/auth/login': jsonResponse({ error: 'Phone number not registered' }, { status: 404 }) });
    const user = userEvent.setup();
    render(<DeveloperPortal />);
    await user.type(screen.getByLabelText(/phone number/i), '0700000000');
    await user.click(document.querySelector('button[type=submit]'));
    expect(await screen.findByText(/phone number not registered/i)).toBeInTheDocument();
    expect(document.cookie).not.toContain('senti_dev_token');
  });

  it('a rate-limited login is explained, not silently accepted', async () => {
    mockFetch({ 'POST /api/v2/auth/login': new Response('', { status: 429 }) });
    const user = userEvent.setup();
    render(<DeveloperPortal />);
    await user.type(screen.getByLabelText(/phone number/i), '0700000000');
    await user.click(document.querySelector('button[type=submit]'));
    expect(await screen.findByText(/too many requests/i)).toBeInTheDocument();
  });

  it('a network outage is an error, not a fake "mock" session', async () => {
    mockFetch({ 'POST /api/v2/auth/login': () => { throw new TypeError('Failed to fetch'); } });
    const user = userEvent.setup();
    render(<DeveloperPortal />);
    await user.type(screen.getByLabelText(/phone number/i), '0700000000');
    await user.click(document.querySelector('button[type=submit]'));
    expect(await screen.findByText(/failed to fetch|check your connection/i)).toBeInTheDocument();
    expect(document.cookie).not.toContain('mock');
  });

  it('a successful login loads keys with the bearer token', async () => {
    const fetchMock = mockFetch({ 'POST /api/v2/auth/login': { token: 'dev-jwt' }, ...signedInRoutes() });
    const user = userEvent.setup();
    render(<DeveloperPortal />);
    await user.type(screen.getByLabelText(/phone number/i), '0700000000');
    await user.click(document.querySelector('button[type=submit]'));
    expect(await screen.findByRole('button', { name: /sign out/i })).toBeInTheDocument();
    await waitFor(() => expect(callsTo(fetchMock, '/api/v2/developer/keys').length).toBeGreaterThan(0));
    expect(authHeader(callsTo(fetchMock, '/api/v2/developer/keys')[0][1])).toBe('Bearer dev-jwt');
  });
});

describe('Developer Portal: signed in', () => {
  it('lists API keys from the API', async () => {
    signIn();
    mockFetch(signedInRoutes());
    const user = userEvent.setup();
    render(<DeveloperPortal />);
    await user.click(await screen.findByRole('button', { name: /^api keys$/i }));
    expect(await screen.findByText('Prod backend')).toBeInTheDocument();
    expect(screen.getByText(/sk_live_ab12/)).toBeInTheDocument();
  });

  it('a failing keys endpoint is shown to the user (it used to be console.error only)', async () => {
    signIn();
    mockFetch(signedInRoutes({ '/api/v2/developer/keys': jsonResponse({ error: 'keys table offline' }, { status: 500 }) }));
    render(<DeveloperPortal />);
    expect(await screen.findByRole('alert')).toHaveTextContent(/couldn't load your api keys.*keys table offline/i);
  });

  it('a 401 from any call signs the user out', async () => {
    signIn();
    mockFetch(signedInRoutes({ '/api/v2/developer/keys': jsonResponse({}, { status: 401 }) }));
    render(<DeveloperPortal />);
    expect(await screen.findByText(/developer portal authentication/i)).toBeInTheDocument();
    expect(document.cookie).not.toContain('dev-jwt');
  });

  it('revoking a key works when the API answers 204 No Content (regression: res.json() on an empty body threw)', async () => {
    signIn();
    const fetchMock = mockFetch(signedInRoutes({ 'DELETE /api/v2/developer/keys/k1': new Response(null, { status: 204 }) }));
    const user = userEvent.setup();
    render(<DeveloperPortal />);
    await user.click(await screen.findByRole('button', { name: /^api keys$/i }));
    await user.click(await screen.findByRole('button', { name: /revoke/i }));
    await waitFor(() => expect(callsTo(fetchMock, '/api/v2/developer/keys/k1')).toHaveLength(1));
    expect(window.alert).not.toHaveBeenCalled();
  });

  it('revoke failures surface the server message (403/409)', async () => {
    signIn();
    mockFetch(signedInRoutes({ 'DELETE /api/v2/developer/keys/k1': jsonResponse({ error: 'Key already revoked' }, { status: 409 }) }));
    const user = userEvent.setup();
    render(<DeveloperPortal />);
    await user.click(await screen.findByRole('button', { name: /^api keys$/i }));
    await user.click(await screen.findByRole('button', { name: /revoke/i }));
    await waitFor(() => expect(window.alert).toHaveBeenCalledWith(expect.stringContaining('Key already revoked')));
  });

  it('creating a key reveals the secret once', async () => {
    signIn();
    const fetchMock = mockFetch(signedInRoutes({ 'POST /api/v2/developer/keys': { key: 'sk_live_FULLSECRET' } }));
    const user = userEvent.setup();
    render(<DeveloperPortal />);
    await user.click(await screen.findByRole('button', { name: /^api keys$/i }));
    await user.click(await screen.findByRole('button', { name: /^create key$/i }));
    await user.type(screen.getByLabelText(/key name/i), 'CI key');
    const modalButtons = screen.getAllByRole('button', { name: /create key/i });
    await user.click(modalButtons[modalButtons.length - 1]);
    expect(await screen.findByText('sk_live_FULLSECRET')).toBeInTheDocument();
    const [[, init]] = callsTo(fetchMock, '/api/v2/developer/keys').filter(([, i]) => i.method === 'POST');
    expect(JSON.parse(init.body)).toEqual({ name: 'CI key', environment: 'production' });
  });

  it('sign out clears the session cookie', async () => {
    signIn();
    mockFetch(signedInRoutes());
    const user = userEvent.setup();
    render(<DeveloperPortal />);
    await user.click(await screen.findByRole('button', { name: /sign out/i }));
    expect(await screen.findByText(/developer portal authentication/i)).toBeInTheDocument();
    expect(document.cookie).not.toContain('dev-jwt');
  });
});

describe('accessibility (axe)', () => {
  it('sign-in card has no violations', async () => {
    mockFetch();
    const { container } = render(<DeveloperPortal />);
    expect(await axe(container)).toHaveNoViolations();
  });
});
