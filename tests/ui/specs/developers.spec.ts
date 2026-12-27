import { expect, expectAccessible, test } from '../support/api';

test('a failed sign-in is shown', async ({ page, api }) => {
  api.on('POST /api/v2/auth/login', () => ({ status: 404, body: { error: 'Phone number not registered' } }));
  await page.goto('/');
  await expectAccessible(page);
  await page.getByLabel(/phone number/i).fill('0700000000');
  await page.locator('button[type=submit]').click();
  await expect(page.getByText('Phone number not registered')).toBeVisible();
});

test('signed in: the API keys', async ({ page, context, api, baseURL }) => {
  api
    .on('GET /api/v2/developer/keys', [{ key_id: 'k-1', name: 'Shop backend', key_prefix: 'sk_test_ab12', environment: 'sandbox', is_active: true, created_at: '2026-01-05T00:00:00Z' }])
    .on('GET /api/v2/developer/webhooks', [])
    .on('GET /api/v2/developer/usage', { total_requests: 10, success_rate: 100, avg_latency_ms: 12, requests_today: 2, top_endpoints: [] });
  await context.addCookies([{ name: 'senti_dev_token', value: 'test-session', url: baseURL! }]);
  await page.goto('/');
  await page.getByRole('button', { name: 'API Keys', exact: true }).click();
  await expect(page.getByText('Shop backend')).toBeVisible();
  await expectAccessible(page);
});
