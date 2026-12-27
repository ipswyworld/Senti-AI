import { expect, expectAccessible, test } from '../support/api';

test('a failed sign-in is shown and opens nothing', async ({ page, api }) => {
  api.on('POST /api/v2/auth/institutional/login', () => ({ status: 404, body: { error: 'Institution not found' } }));
  await page.goto('/');
  await expectAccessible(page);
  await page.getByLabel('Email', { exact: true }).fill('nobody@example.co.ke');
  await page.getByRole('button', { name: 'Sign in', exact: true }).click();
  await expect(page.getByText('Institution not found')).toBeVisible();
  await expect(page.getByText('Open compliance cases')).toHaveCount(0);
});

test('signed in: the dashboard and the branches', async ({ page, api }) => {
  api
    .on('GET /api/v2/auth/me', { name_display: 'Umoja SACCO', tier: 'institutional' })
    .on('GET /api/v2/auth/workspaces', { workspaces: [{ tenant_id: 't-1', name: 'Umoja SACCO', tier: 'institutional', role: 'owner', is_active: true }] })
    .on('GET /api/v2/institutional/portal-config', () => ({ status: 200, body: {} }))
    .on('GET /api/v2/compliance/cases', [])
    .on('GET /api/v2/sentinel/alerts', [])
    .on('GET /api/v2/institutional/loans/applications', [])
    .on('GET /api/v2/institutional/branches', []);
  await page.addInitScript(() => localStorage.setItem('senti_institutional_token', 'test-session'));
  await page.goto('/');
  await expect(page.getByText(/open compliance cases/i)).toBeVisible();
  await expectAccessible(page);
  await page.getByRole('button', { name: 'Branches', exact: true }).click();
  await expect(page.getByText(/no branches yet/i)).toBeVisible();
  await expectAccessible(page);
});
