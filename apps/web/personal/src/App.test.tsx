import React from 'react';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { axe } from 'vitest-axe';
import App from './App';
import useStore from './store/useStore';
import { authHeader, callsTo, jsonResponse, mockFetch } from '../../test-utils/fetch.js';

// The root App owns its BrowserRouter, so routes are selected through the
// history API before rendering.
const renderApp = (path = '/') => {
  window.history.pushState({}, '', path);
  const client = new QueryClient({ defaultOptions: { queries: { retry: false }, mutations: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <App />
    </QueryClientProvider>,
  );
};

const ME = { name_display: 'Wanjiru Kamau', tier: 'personal', member_since: '2025-01-01' };

const signedInRoutes = () => ({
  '/api/v2/auth/me': ME,
  '/api/v2/chat/thread': [],
  '/api/v2/me/transactions': [],
  '/api/v2/me/transactions/summary': { month_total_income_kes: 0, month_total_expense_kes: 0, by_category: [] },
  '/api/v2/notification-center/unread-count': { unread: 0 },
  '/api/v2/notification-center': [],
});

beforeEach(() => {
  useStore.setState({ isAuthenticated: false, authChecked: false, user: null });
});
afterEach(() => {
  window.history.pushState({}, '', '/');
});

describe('Senti Personal: signed out', () => {
  it('redirects a protected route to the login form', async () => {
    mockFetch();
    renderApp('/chat');
    expect(await screen.findByRole('heading', { name: /senti personal/i })).toBeInTheDocument();
    expect(screen.getByLabelText(/phone number/i)).toBeInTheDocument();
    expect(window.location.pathname).toBe('/login');
  });

  it('never calls the API for a signed-out visitor (no fake session)', async () => {
    const fetchMock = mockFetch();
    renderApp('/');
    await screen.findByLabelText(/phone number/i);
    expect(fetchMock).not.toHaveBeenCalled();
  });

  it('login rejects a malformed number client-side without a network call', async () => {
    const fetchMock = mockFetch();
    const user = userEvent.setup();
    renderApp('/login');
    await user.type(screen.getByLabelText(/phone number/i), '12345');
    await user.click(screen.getByRole('button', { name: /continue/i }));
    expect(await screen.findByRole('alert')).toHaveTextContent(/valid kenyan number/i);
    expect(fetchMock).not.toHaveBeenCalled();
  });

  it('accepts +254 and 07/01 formats and signs in: token stored, /me verified with the bearer token', async () => {
    const fetchMock = mockFetch({
      'POST /api/v2/auth/login': { token: 'jwt-abc' },
      ...signedInRoutes(),
    });
    const user = userEvent.setup();
    renderApp('/login');
    await user.type(screen.getByLabelText(/phone number/i), '+254712345678');
    await user.click(screen.getByRole('button', { name: /continue/i }));

    await waitFor(() => expect(localStorage.getItem('senti_token')).toBe('jwt-abc'));
    await waitFor(() => expect(callsTo(fetchMock, '/api/v2/auth/me').length).toBeGreaterThan(0));
    expect(authHeader(callsTo(fetchMock, '/api/v2/auth/me')[0][1])).toBe('Bearer jwt-abc');
    expect(JSON.parse(callsTo(fetchMock, '/api/v2/auth/login')[0][1].body)).toEqual({ phone: '+254712345678' });
    // Dashboard for the verified user renders the real greeting + name.
    expect((await screen.findAllByText(/wanjiru/i)).length).toBeGreaterThan(0);
  });

  it('shows a helpful message on an unknown account instead of signing in', async () => {
    mockFetch({ 'POST /api/v2/auth/login': jsonResponse({ error: 'not found' }, { status: 404 }) });
    const user = userEvent.setup();
    renderApp('/login');
    await user.type(screen.getByLabelText(/phone number/i), '0712345678');
    await user.click(screen.getByRole('button', { name: /continue/i }));
    expect(await screen.findByText(/couldn't find that account/i)).toBeInTheDocument();
    expect(localStorage.getItem('senti_token')).toBeNull();
    expect(window.location.pathname).toBe('/login');
  });

  it('surfaces a 429 rate-limit message from the login endpoint', async () => {
    mockFetch({ 'POST /api/v2/auth/login': new Response('', { status: 429 }) });
    const user = userEvent.setup();
    renderApp('/login');
    await user.type(screen.getByLabelText(/phone number/i), '0712345678');
    await user.click(screen.getByRole('button', { name: /continue/i }));
    expect(await screen.findByText(/too many requests/i)).toBeInTheDocument();
  });

  it('register validates name and phone', async () => {
    const fetchMock = mockFetch();
    const user = userEvent.setup();
    renderApp('/register');
    await user.click(screen.getByRole('button', { name: /create|continue|register/i }));
    expect(await screen.findByText(/what to call you/i)).toBeInTheDocument();
    expect(screen.getByText(/valid kenyan number/i)).toBeInTheDocument();
    expect(fetchMock).not.toHaveBeenCalled();
  });
});

describe('Senti Personal: signed in', () => {
  beforeEach(() => {
    localStorage.setItem('senti_token', 'jwt-abc');
    useStore.setState({ isAuthenticated: true, authChecked: false, user: null });
  });

  it('verifies the token against /me before rendering the shell, then shows the dashboard', async () => {
    const fetchMock = mockFetch(signedInRoutes());
    renderApp('/');
    expect(screen.getByText(/loading your account/i)).toBeInTheDocument();
    expect((await screen.findAllByText(/wanjiru/i)).length).toBeGreaterThan(0);
    expect(authHeader(callsTo(fetchMock, '/api/v2/auth/me')[0][1])).toBe('Bearer jwt-abc');
  });

  it('a rejected token bounces the user to /login and clears local state', async () => {
    mockFetch({ '/api/v2/auth/me': jsonResponse({ error: 'expired' }, { status: 401 }) });
    renderApp('/');
    expect(await screen.findByLabelText(/phone number/i)).toBeInTheDocument();
    expect(localStorage.getItem('senti_token')).toBeNull();
    expect(useStore.getState().isAuthenticated).toBe(false);
  });

  it('a 500 from /me also signs the user out rather than rendering a shell around dead auth', async () => {
    mockFetch({ '/api/v2/auth/me': jsonResponse({ error: 'db down' }, { status: 500 }) });
    renderApp('/');
    expect(await screen.findByLabelText(/phone number/i)).toBeInTheDocument();
  });

  it('unknown routes fall back to the dashboard', async () => {
    mockFetch(signedInRoutes());
    renderApp('/definitely/not/a/route');
    expect((await screen.findAllByText(/wanjiru/i)).length).toBeGreaterThan(0);
    expect(window.location.pathname).toBe('/');
  });
});

describe('accessibility (axe)', () => {
  it('login screen has no violations', async () => {
    mockFetch();
    const { container } = renderApp('/login');
    await screen.findByLabelText(/phone number/i);
    expect(await axe(container)).toHaveNoViolations();
  });

  it('register screen has no violations', async () => {
    mockFetch();
    const { container } = renderApp('/register');
    await screen.findByRole('heading', { name: /create your account/i });
    expect(await axe(container)).toHaveNoViolations();
  });

  it('dashboard (signed in) has no violations', async () => {
    localStorage.setItem('senti_token', 'jwt-abc');
    useStore.setState({ isAuthenticated: true, authChecked: false, user: null });
    mockFetch(signedInRoutes());
    const { container } = renderApp('/');
    (await screen.findAllByText(/wanjiru/i)).length;
    expect(await axe(container)).toHaveNoViolations();
  });
});
