// Route-table fetch fake for screen/store tests. Any request with no
// matching route fails the test loudly (rejects), so a screen can never
// silently reach a real network.
export type Route = number | { status?: number; body?: any; headers?: Record<string, string> } | ((req: Req) => any);
export interface Req { method: string; url: string; path: string; body: any; headers: Record<string, string> }

export function installFakeApi(routes: Record<string, Route>) {
  const calls: Req[] = [];
  const fn = jest.fn(async (url: string, init: any = {}) => {
    const u = String(url).replace(/^http:\/\/api\.test/, '');
    const path = u.split('?')[0];
    const method = (init.method || 'GET').toUpperCase();
    const req: Req = {
      method,
      url: u,
      path,
      body: init.body ? JSON.parse(init.body) : undefined,
      headers: init.headers || {},
    };
    calls.push(req);
    const key = `${method} ${path}`;
    if (!(key in routes)) throw new Error(`Unmocked request: ${key}`);
    let r: any = routes[key];
    if (typeof r === 'function') r = r(req);
    if (typeof r === 'number') r = { status: r };
    const status = r.status ?? 200;
    const headers = r.headers ?? {};
    return {
      status,
      ok: status >= 200 && status < 300,
      statusText: `status ${status}`,
      headers: { get: (k: string) => headers[k] ?? null },
      json: async () => r.body ?? {},
    };
  });
  (global as any).fetch = fn;
  return { calls, fetch: fn };
}
