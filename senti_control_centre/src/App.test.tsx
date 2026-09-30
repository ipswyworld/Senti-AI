import React from 'react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { axe } from 'vitest-axe';
import App from './App';
import { useAuthStore } from './stores/authStore';
import { queryClient } from './lib/queryClient';
import { authHeader, callsTo, jsonResponse, mockFetch } from '../../apps/web/test-utils/fetch.js';

class FakeSocket {
  static instances: FakeSocket[] = [];
  onopen: any; onmessage: any; onclose: any; onerror: any;
  readyState = 0;
  constructor(public url: string) { FakeSocket.instances.push(this); }
  send() {}
  close() {}
  addEventListener() {}
  removeEventListener() {}
}

const staff = { user_id: 'u1', employee_id: 'E1', work_email: 'cto@senti.ai', display_name: 'Joe Njoroge', role: 'cto', roles: ['cto'], mfa_enabled: false, last_login_at: null };

beforeEach(() => {
  FakeSocket.instances = [];
  queryClient.clear(); // module-level cache would otherwise leak between tests
  vi.stubGlobal('WebSocket', FakeSocket);
  vi.spyOn(console, 'error').mockImplementation(() => {});
  useAuthStore.setState({ user: null, token: null, loading: false });
  window.history.pushState({}, '', '/');
});

describe('Control Centre: signed out', () => {
  it('redirects a protected route to the staff login', async () => {
    mockFetch();
    window.history.pushState({}, '', '/platform/tenants');
    render(<App />);
    expect(await screen.findByText(/staff control room/i)).toBeInTheDocument();
    expect(window.location.pathname).toBe('/login');
  });

  it('requires both fields before calling the API', async () => {
    const fetchMock = mockFetch();
    const user = userEvent.setup();
    window.history.pushState({}, '', '/login');
    render(<App />);
    await user.click(await screen.findByRole('button', { name: /sign in/i }));
    expect(screen.getByText(/email and password are required/i)).toBeInTheDocument();
    expect(callsTo(fetchMock, '/api/v2/auth/staff/login')).toHaveLength(0);
  });

  it('shows the server error for bad credentials and stays on the login page (regression: the page used to reload)', async () => {
    mockFetch({ 'POST /api/v2/auth/staff/login': jsonResponse({ error: 'Invalid credentials' }, { status: 401 }) });
    const loc = { ...window.location, href: 'http://localhost/login' };
    const user = userEvent.setup();
    window.history.pushState({}, '', '/login');
    render(<App />);
    await user.type(await screen.findByPlaceholderText('you@senti.ai'), 'cto@senti.ai');
    await user.type(screen.getByPlaceholderText(/•+/), 'wrong');
    await user.click(screen.getByRole('button', { name: /sign in/i }));
    expect(await screen.findByText('Invalid credentials')).toBeInTheDocument();
    expect(useAuthStore.getState().token).toBeNull();
    void loc;
  });

  it('a 429 on login is explained', async () => {
    mockFetch({ 'POST /api/v2/auth/staff/login': new Response('', { status: 429 }) });
    const user = userEvent.setup();
    window.history.pushState({}, '', '/login');
    render(<App />);
    await user.type(await screen.findByPlaceholderText('you@senti.ai'), 'cto@senti.ai');
    await user.type(screen.getByPlaceholderText(/•+/), 'pw');
    await user.click(screen.getByRole('button', { name: /sign in/i }));
    expect(await screen.findByText(/too many requests/i)).toBeInTheDocument();
  });

  it('a successful login stores the token and opens the workspace', async () => {
    const fetchMock = mockFetch({
      'POST /api/v2/auth/staff/login': { token: 'staff-jwt', staff_id: 'u1', display_name: 'Joe Njoroge', role: 'cto', expires_in: 3600 },
    });
    const user = userEvent.setup();
    window.history.pushState({}, '', '/login');
    render(<App />);
    await user.type(await screen.findByPlaceholderText('you@senti.ai'), 'cto@senti.ai');
    await user.type(screen.getByPlaceholderText(/•+/), 'pw');
    await user.click(screen.getByRole('button', { name: /sign in/i }));
    await waitFor(() => expect(useAuthStore.getState().token).toBe('staff-jwt'));
    expect(window.location.pathname).toBe('/');
    expect(JSON.parse(callsTo(fetchMock, '/api/v2/auth/staff/login')[0][1].body)).toEqual({ email: 'cto@senti.ai', password: 'pw' });
  });
});

describe('Control Centre: signed in', () => {
  it('renders the workstation shell and sends the staff bearer token on its API calls', async () => {
    useAuthStore.setState({ user: staff, token: 'staff-jwt' });
    const fetchMock = mockFetch({
      '/api/v2/workspace/compose': { capabilities: [], nav_sections: [] },
    });
    render(<App />);
    await waitFor(() => expect(callsTo(fetchMock, '/api/v2/workspace/compose').length).toBeGreaterThan(0));
    expect(authHeader(callsTo(fetchMock, '/api/v2/workspace/compose')[0][1])).toBe('Bearer staff-jwt');
    expect(screen.queryByText(/staff control room/i)).not.toBeInTheDocument();
    expect(document.querySelector('nav')).not.toBeNull();
  });

  it('a 401 from any API call ends the session', async () => {
    // (logout() assigns window.location.href; jsdom logs "not implemented: navigation", which is fine here)
    useAuthStore.setState({ user: staff, token: 'expired' });
    mockFetch({ '/api/v2/workspace/compose': jsonResponse({ error: 'expired' }, { status: 401 }) });
    render(<App />);
    // react-query retries the failed query twice (1s + 2s backoff) before the error surfaces
    await waitFor(() => expect(useAuthStore.getState().token).toBeNull(), { timeout: 15000 });
  });
});

describe('accessibility (axe)', () => {
  it('staff login has no violations: see the test output for the rules that remain', async () => {
    mockFetch();
    window.history.pushState({}, '', '/login');
    const { container } = render(<App />);
    await screen.findByText(/staff control room/i);
    expect(await axe(container)).toHaveNoViolations();
  });
});
