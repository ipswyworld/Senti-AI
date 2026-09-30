// Shared Vitest setup for every Senti web app (personal, business, institutional,
// developer_portal, marketplace, landing) and senti_control_centre.
//
// Kept dependency-light on purpose: only packages hoisted to the workspace root
// (vitest, jest-dom, vitest-axe) are imported here. @testing-library/react is
// resolved per app (each app pins its own React 18.3), so RTL's auto-cleanup is
// wired through vitest `globals: true` rather than imported from this file.
import '@testing-library/jest-dom/vitest';
import * as axeMatchers from 'vitest-axe/matchers';
import { afterEach, expect, vi } from 'vitest';

expect.extend(axeMatchers);

// jsdom has no layout engine; these are the browser APIs the apps touch on mount.
if (!window.matchMedia) {
  window.matchMedia = (query) => ({
    matches: false,
    media: query,
    onchange: null,
    addListener: () => {},
    removeListener: () => {},
    addEventListener: () => {},
    removeEventListener: () => {},
    dispatchEvent: () => false,
  });
}

class NoopObserver {
  observe() {}
  unobserve() {}
  disconnect() {}
  takeRecords() { return []; }
}
if (!window.ResizeObserver) window.ResizeObserver = NoopObserver;
if (!window.IntersectionObserver) window.IntersectionObserver = NoopObserver;

window.scrollTo = window.scrollTo || (() => {});
Element.prototype.scrollIntoView = Element.prototype.scrollIntoView || (() => {});

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
  try { localStorage.clear(); } catch { /* ignore */ }
  document.cookie.split(';').forEach((c) => {
    const name = c.split('=')[0].trim();
    if (name) document.cookie = `${name}=; Max-Age=0; path=/;`;
  });
});
