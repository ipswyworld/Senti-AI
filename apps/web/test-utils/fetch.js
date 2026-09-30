// Tiny fetch mocking helpers shared by the web app tests.
import { vi } from 'vitest';

export function jsonResponse(body, { status = 200, statusText = '', headers = {} } = {}) {
  const noBody = status === 204 || status === 205 || status === 304 || body === undefined;
  return new Response(noBody ? null : JSON.stringify(body), {
    status,
    statusText,
    headers: { 'Content-Type': 'application/json', ...headers },
  });
}

// Replaces global fetch with a vi.fn that routes by "METHOD /path" or "/path"
// (query string and origin ignored). A handler is either a value (returned as a
// 200 JSON body), a Response, or a function (url, init) => value | Response.
// Anything without a handler answers 404 so a missing mock fails loudly instead
// of hanging or silently succeeding.
export function mockFetch(routes = {}) {
  const fn = vi.fn(async (input, init = {}) => {
    const url = new URL(typeof input === 'string' ? input : input.url, 'http://localhost');
    const method = (init.method || 'GET').toUpperCase();
    const handler = routes[`${method} ${url.pathname}`] ?? routes[url.pathname];
    if (handler === undefined) {
      return jsonResponse({ error: `no mock for ${method} ${url.pathname}` }, { status: 404 });
    }
    const out = typeof handler === 'function' ? await handler(url, init) : handler;
    return out instanceof Response ? out : jsonResponse(out);
  });
  vi.stubGlobal('fetch', fn);
  return fn;
}

// [url, init] pairs of every call, with the path only (no origin).
export function callsTo(fn, pathname) {
  return fn.mock.calls
    .map(([u, init]) => [new URL(typeof u === 'string' ? u : u.url, 'http://localhost'), init || {}])
    .filter(([u]) => u.pathname === pathname);
}

export function authHeader(init) {
  const h = init?.headers || {};
  return h.Authorization ?? h.authorization;
}
