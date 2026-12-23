import AxeBuilder from '@axe-core/playwright';
import { expect, test as base, type Page, type Request, type Route } from '@playwright/test';

export const NOW = new Date('2026-11-18T09:30:00+03:00');

export interface Call { method: string; path: string; query: URLSearchParams; body: any }
type Reply = { status?: number; body?: unknown };
type Answer = (call: Call) => Reply | Promise<Reply>;
type Handler = Answer | object;

const CORS = {
  'access-control-allow-origin': '*',
  'access-control-allow-headers': '*',
  'access-control-allow-methods': '*',
};

/** Answers the app's API calls. A call no test described is answered 501 and fails the test. */
export class FakeApi {
  calls: Call[] = [];
  unexpected: string[] = [];
  private routes = new Map<string, Handler>();

  /** `on('GET /api/v2/x/:id', body)` or a function returning `{ status, body }`. */
  on(route: string, handler: Handler): this {
    this.routes.set(route, handler);
    return this;
  }

  sent(method: string, path: string): Call[] {
    return this.calls.filter((c) => c.method === method && c.path === path);
  }

  private find(method: string, path: string): Handler | undefined {
    const exact = this.routes.get(`${method} ${path}`);
    if (exact !== undefined) return exact;
    const parts = path.split('/');
    for (const [route, handler] of this.routes) {
      const [m, pattern] = route.split(' ');
      const want = pattern.split('/');
      if (m === method && want.length === parts.length && want.every((w, i) => w.startsWith(':') || w === parts[i])) return handler;
    }
    return undefined;
  }

  async handle(route: Route, request: Request): Promise<void> {
    if (request.method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    const url = new URL(request.url());
    let body: any = null;
    try { body = request.postDataJSON(); } catch { /* a file upload */ }
    const call: Call = { method: request.method(), path: url.pathname, query: url.searchParams, body };
    this.calls.push(call);
    const handler = this.find(call.method, call.path);
    if (handler === undefined) {
      this.unexpected.push(`${call.method} ${call.path}`);
      return route.fulfill({ status: 501, headers: CORS, json: { error: 'not described in this test' } });
    }
    const reply: Reply = typeof handler === 'function' ? await (handler as Answer)(call) : { body: handler };
    return route.fulfill({ status: reply.status ?? 200, headers: CORS, json: reply.body ?? {} });
  }
}

export const test = base.extend<{ api: FakeApi }>({
  api: [async ({ page, baseURL }, use) => {
    const api = new FakeApi();
    await page.clock.setFixedTime(NOW);
    // Nothing leaves this machine: web fonts, analytics and chart widgets are dropped, so runs are the same offline.
    await page.route((url) => url.origin !== new URL(baseURL!).origin, (route, request) => (
      new URL(request.url()).pathname.startsWith('/api/') ? api.handle(route, request) : route.abort()
    ));
    await page.routeWebSocket((url) => url.pathname.startsWith('/api/'), () => { /* accepted, silent */ });
    api.on('POST /api/v2/analytics/track', {});
    await use(api);
    expect(api.unexpected, 'API calls the test did not describe').toEqual([]);
  }, { auto: true }],
});

/** Fails on WCAG A and AA problems that axe rates serious or critical. */
export async function expectAccessible(page: Page): Promise<void> {
  const { violations } = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa']).analyze();
  const found = violations
    .filter((v) => v.impact === 'serious' || v.impact === 'critical')
    .map((v) => `${v.id}: ${v.help} (${v.nodes.slice(0, 3).map((n) => n.target.join(' ')).join(', ')})`);
  expect(found).toEqual([]);
}

export { expect };
