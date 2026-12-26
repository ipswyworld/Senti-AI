import React from 'react';
import { describe, expect, it } from 'vitest';
import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { axe } from 'vitest-axe';
import App from './App.jsx';
import { callsTo, jsonResponse, mockFetch } from '../../test-utils/fetch.js';

const workspaceRoutes = {
  '/api/v2/auth/me': { tenant_id: 'tenant-1' },
  '/api/v2/auth/workspaces': { workspaces: [{ tenant_id: 'tenant-1', tier: 'business', name: 'Baraka Hardware', role: 'accountant', is_active: true }] },
  '/api/v2/approvals': { approvals: [] },
  '/api/v2/workspace/entities': [],
};

describe('Senti Business: signed out', () => {
  it('opens on the login form', () => {
    mockFetch();
    render(<App />);
    expect(screen.getByRole('heading', { name: /senti business/i })).toBeInTheDocument();
    expect(screen.getByLabelText(/business email/i)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /launch workspace/i })).toBeInTheDocument();
  });

  it('a failed login shows the error and does NOT create a session (regression: it used to log in with a mock token)', async () => {
    mockFetch({ 'POST /api/v2/auth/business/login': jsonResponse({ message: 'Email not registered' }, { status: 404 }) });
    const user = userEvent.setup();
    render(<App />);
    await user.type(screen.getByLabelText(/business email/i), 'nobody@example.co.ke');
    await user.click(screen.getByRole('button', { name: /launch workspace/i }));

    expect(await screen.findByText(/email not registered/i)).toBeInTheDocument();
    expect(document.cookie).not.toContain('senti_business_token');
    expect(screen.queryByText(/mock/i)).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: /sign out/i })).not.toBeInTheDocument();
  });

  it('a backend outage is reported as an error, not as a working offline session', async () => {
    mockFetch({ 'POST /api/v2/auth/business/login': () => { throw new TypeError('Failed to fetch'); } });
    const user = userEvent.setup();
    render(<App />);
    await user.type(screen.getByLabelText(/business email/i), 'a@b.co.ke');
    await user.click(screen.getByRole('button', { name: /launch workspace/i }));
    expect(await screen.findByText(/failed to fetch|check your connection/i)).toBeInTheDocument();
    expect(document.cookie).not.toContain('senti_business_token');
  });

  it('a successful login stores the real token and opens the workspace, calling /me with it', async () => {
    const fetchMock = mockFetch({
      'POST /api/v2/auth/business/login': { token: 'real-jwt' },
      ...workspaceRoutes,
    });
    const user = userEvent.setup();
    render(<App />);
    await user.type(screen.getByLabelText(/business email/i), 'treasurer@sacco.co.ke');
    await user.click(screen.getByRole('button', { name: /launch workspace/i }));

    expect(await screen.findByRole('button', { name: /sign out/i })).toBeInTheDocument();
    expect(document.cookie).toContain('senti_business_token=real-jwt');
    // The sidebar names the caller's own workspace and role (it used to show an invented SACCO and "Treasurer")
    expect(await screen.findByText('Baraka Hardware')).toBeInTheDocument();
    expect(screen.getByText('Accountant')).toBeInTheDocument();
    await waitFor(() => expect(callsTo(fetchMock, '/api/v2/auth/me').length).toBeGreaterThan(0));
    expect(callsTo(fetchMock, '/api/v2/auth/me')[0][1].headers.Authorization).toBe('Bearer real-jwt');
  });

  it('a failed registration shows the error and creates no session', async () => {
    mockFetch({ 'POST /api/v2/auth/business/register': jsonResponse({ message: 'Email already registered' }, { status: 409 }) });
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole('button', { name: /^register$/i }));
    await user.clear(screen.getByLabelText(/organization name/i));
    await user.type(screen.getByLabelText(/organization name/i), 'Test SACCO');
    await user.type(screen.getByLabelText(/admin name/i), 'Test Admin');
    await user.type(screen.getByLabelText(/business email/i), 'dup@sacco.co.ke');
    await user.click(screen.getByRole('button', { name: /register organization/i }));
    expect(await screen.findByText(/email already registered/i)).toBeInTheDocument();
    expect(document.cookie).not.toContain('senti_business_token');
  });
});

describe('Senti Business: signed in', () => {
  it('a stored session opens the workspace shell and signing out clears it', async () => {
    document.cookie = 'senti_business_token=real-jwt; path=/';
    mockFetch({ 'POST /api/v2/auth/logout': {}, ...workspaceRoutes });
    const user = userEvent.setup();
    render(<App />);
    expect(screen.getByRole('button', { name: /workspace dashboard/i })).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: /sign out/i }));
    expect(await screen.findByLabelText(/business email/i)).toBeInTheDocument();
    expect(document.cookie).not.toContain('real-jwt');
  });
});

describe('accessibility (axe)', () => {
  it('login screen has no violations', async () => {
    mockFetch();
    const { container } = render(<App />);
    expect(await axe(container)).toHaveNoViolations();
  });

  it('register screen has no violations', async () => {
    mockFetch();
    const user = userEvent.setup();
    const { container } = render(<App />);
    await user.click(screen.getByRole('button', { name: /^register$/i }));
    expect(await axe(container)).toHaveNoViolations();
  });

  it('workspace dashboard has no violations', async () => {
    document.cookie = 'senti_business_token=real-jwt; path=/';
    mockFetch(workspaceRoutes);
    const { container } = render(<App />);
    await screen.findByRole('button', { name: /sign out/i });
    expect(await axe(container)).toHaveNoViolations();
  });
});
