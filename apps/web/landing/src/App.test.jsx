import React from 'react';
import { describe, expect, it } from 'vitest';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { axe } from 'vitest-axe';
import App from './App.jsx';

describe('Landing page', () => {
  it('renders every section with its heading', () => {
    render(<App />);
    expect(screen.getByRole('heading', { level: 2, name: /one engine, three ways to use it/i })).toBeInTheDocument();
    expect(screen.getByRole('heading', { level: 2, name: /straightforward pricing/i })).toBeInTheDocument();
    expect(screen.getByRole('heading', { level: 2, name: /frequently asked questions/i })).toBeInTheDocument();
    expect(screen.getByRole('main')).toBeInTheDocument();
    expect(screen.getByRole('contentinfo')).toBeInTheDocument();
  });

  it('every "Open Senti" call to action points at the real app URL, never a dead "#"', () => {
    render(<App />);
    const ctas = screen.getAllByRole('link', { name: /open senti/i });
    expect(ctas.length).toBeGreaterThanOrEqual(2);
    for (const a of ctas) expect(a.getAttribute('href')).toMatch(/^https:\/\//);
  });

  it('in-page nav anchors all resolve to a section that exists', () => {
    const { container } = render(<App />);
    const nav = screen.getByRole('navigation');
    const anchors = within(nav).getAllByRole('link').map((a) => a.getAttribute('href')).filter((h) => h.startsWith('#') && h.length > 1);
    expect(anchors.length).toBeGreaterThanOrEqual(4);
    for (const href of new Set(anchors)) {
      expect(container.querySelector(href), `${href} has no target`).not.toBeNull();
    }
  });

  it('the product preview shows the correct reducing-balance EMI for KES 500,000 at 13% over 24 months', () => {
    render(<App />);
    const P = 500_000;
    const r = 0.13 / 12;
    const n = 24;
    const emi = Math.round((P * r * (1 + r) ** n) / ((1 + r) ** n - 1));
    const formatted = `KES ${emi.toLocaleString('en-US')}`;
    // The page claims this figure is computed with the real amortization formula; it must be.
    expect(screen.getAllByText(new RegExp(formatted.replace(/[,]/g, ',')))).not.toHaveLength(0);
    expect(document.body.textContent).not.toContain('23,779');
  });

  it('pricing comparison is a real table with column headers', () => {
    render(<App />);
    const table = screen.getByRole('table');
    expect(within(table).getAllByRole('columnheader').length).toBeGreaterThanOrEqual(3);
  });

  it('the mobile menu toggles, reports its state, and is out of the tab order while closed', async () => {
    const user = userEvent.setup();
    const { container } = render(<App />);
    const toggle = screen.getByRole('button', { name: /open menu/i });
    const panel = container.querySelector('#mobile-menu');
    expect(toggle).toHaveAttribute('aria-expanded', 'false');
    expect(toggle).toHaveAttribute('aria-controls', 'mobile-menu');
    expect(panel.className).toMatch(/\binvisible\b/);

    await user.click(toggle);
    expect(screen.getByRole('button', { name: /close menu/i })).toHaveAttribute('aria-expanded', 'true');
    expect(panel.className).not.toMatch(/\binvisible\b/);
    expect(document.body.style.overflow).toBe('hidden');

    await user.click(within(panel).getByRole('link', { name: /pricing/i }));
    expect(screen.getByRole('button', { name: /open menu/i })).toBeInTheDocument();
    expect(document.body.style.overflow).toBe('');
  });

  it('respects prefers-reduced-motion by revealing content immediately', () => {
    window.matchMedia = (query) => ({
      matches: query.includes('prefers-reduced-motion'),
      media: query,
      addEventListener() {},
      removeEventListener() {},
      addListener() {},
      removeListener() {},
    });
    const { container } = render(<App />);
    expect(container.querySelectorAll('.revealed').length).toBeGreaterThan(0);
  });
});

describe('accessibility (axe)', () => {
  it('landing page has no violations', async () => {
    const { container } = render(<App />);
    expect(await axe(container)).toHaveNoViolations();
  });
});
