import React from 'react';
import { describe, expect, it } from 'vitest';
import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { axe } from 'vitest-axe';
import App from './App.jsx';
import { authHeader, callsTo, jsonResponse, mockFetch } from '../../test-utils/fetch.js';

const shellRoutes = {
  '/api/v2/auth/me': { name_display: 'Kenya Commercial SACCO', tier: 'institutional' },
  '/api/v2/auth/workspaces': { workspaces: [{ tenant_id: 't1', name: 'Kenya Commercial SACCO', tier: 'institutional' }] },
  '/api/v2/institutional/portal-config': null,
  '/api/v2/compliance/cases': [{ id: 1 }, { id: 2 }],
  '/api/v2/sentinel/alerts': [{ id: 1 }],
  '/api/v2/institutional/loans/applications': [],
};

describe('Senti Institutional: signed out', () => {
  it('renders the sign-in form', () => {
    mockFetch();
    render(<App />);
    expect(screen.getByRole('heading', { name: /sign in/i })).toBeInTheDocument();
    expect(screen.getByLabelText(/^email$/i)).toBeInTheDocument();
  });

  it('toggles to registration and back', async () => {
    mockFetch();
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole('button', { name: /new institution/i }));
    expect(screen.getByRole('heading', { name: /register your institution/i })).toBeInTheDocument();
    expect(screen.getByLabelText(/institution name/i)).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: /already registered/i }));
    expect(screen.queryByLabelText(/institution name/i)).not.toBeInTheDocument();
  });

  it('a rejected sign-in shows the server message and stores no token', async () => {
    mockFetch({ 'POST /api/v2/auth/institutional/login': jsonResponse({ error: 'Institution not found' }, { status: 404 }) });
    const user = userEvent.setup();
    render(<App />);
    await user.type(screen.getByLabelText(/^email$/i), 'who@nowhere.co.ke');
    await user.click(screen.getByRole('button', { name: /^sign in$/i }));
    expect(await screen.findByText(/institution not found/i)).toBeInTheDocument();
    expect(localStorage.getItem('senti_institutional_token')).toBeNull();
  });

  it('a rate-limited sign-in surfaces a readable message', async () => {
    mockFetch({ 'POST /api/v2/auth/institutional/login': new Response('', { status: 429 }) });
    const user = userEvent.setup();
    render(<App />);
    await user.type(screen.getByLabelText(/^email$/i), 'a@b.co.ke');
    await user.click(screen.getByRole('button', { name: /^sign in$/i }));
    expect(await screen.findByText(/too many requests/i)).toBeInTheDocument();
  });

  it('a successful sign-in stores the token and loads the dashboard with real counts', async () => {
    const fetchMock = mockFetch({ 'POST /api/v2/auth/institutional/login': { token: 'inst-jwt' }, ...shellRoutes });
    const user = userEvent.setup();
    render(<App />);
    await user.type(screen.getByLabelText(/^email$/i), 'ops@kcs.co.ke');
    await user.click(screen.getByRole('button', { name: /^sign in$/i }));

    expect(await screen.findByText(/open compliance cases/i)).toBeInTheDocument();
    expect(localStorage.getItem('senti_institutional_token')).toBe('inst-jwt');
    await waitFor(() => expect(callsTo(fetchMock, '/api/v2/compliance/cases').length).toBeGreaterThan(0));
    expect(authHeader(callsTo(fetchMock, '/api/v2/compliance/cases')[0][1])).toBe('Bearer inst-jwt');
    await waitFor(() => expect(screen.getByText('2')).toBeInTheDocument());
  });
});

describe('Senti Institutional: signed in', () => {
  it('shows an API failure as an error, not as a zero count', async () => {
    localStorage.setItem('senti_institutional_token', 'inst-jwt');
    mockFetch({ ...shellRoutes, '/api/v2/compliance/cases': jsonResponse({ error: 'cases unavailable' }, { status: 500 }) });
    render(<App />);
    expect(await screen.findByText(/cases unavailable/i)).toBeInTheDocument();
  });

  it('sign out clears the token and revokes the server session', async () => {
    localStorage.setItem('senti_institutional_token', 'inst-jwt');
    const fetchMock = mockFetch({ ...shellRoutes, 'POST /api/v2/auth/logout': {} });
    const user = userEvent.setup();
    render(<App />);
    await user.click(await screen.findByRole('button', { name: /sign out/i }));
    expect(await screen.findByRole('heading', { name: /sign in/i })).toBeInTheDocument();
    expect(localStorage.getItem('senti_institutional_token')).toBeNull();
    const [logout] = callsTo(fetchMock, '/api/v2/auth/logout');
    expect(logout).toBeDefined();
    expect(authHeader(logout[1])).toBe('Bearer inst-jwt');
  });

  it('navigates between pages', async () => {
    localStorage.setItem('senti_institutional_token', 'inst-jwt');
    mockFetch({ ...shellRoutes, '/api/v2/institutional/branches': [] });
    const user = userEvent.setup();
    render(<App />);
    await user.click(await screen.findByRole('button', { name: /^branches$/i }));
    expect(await screen.findByText(/no branches yet/i)).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: /add a branch/i })).toBeInTheDocument();
  });
});

describe('accessibility (axe)', () => {
  it('sign-in form has no violations', async () => {
    mockFetch();
    const { container } = render(<App />);
    expect(await axe(container)).toHaveNoViolations();
  });

  it('registration form has no violations', async () => {
    mockFetch();
    const user = userEvent.setup();
    const { container } = render(<App />);
    await user.click(screen.getByRole('button', { name: /new institution/i }));
    expect(await axe(container)).toHaveNoViolations();
  });

  it('dashboard has no violations', async () => {
    localStorage.setItem('senti_institutional_token', 'inst-jwt');
    mockFetch(shellRoutes);
    const { container } = render(<App />);
    await screen.findByText(/open compliance cases/i);
    await waitFor(() => expect(screen.queryByText('Loading…')).not.toBeInTheDocument());
    expect(await axe(container)).toHaveNoViolations();
  });
});
