import { expect, expectAccessible, test } from '../support/api';
import { businessAccount, finding, signInBusiness } from '../support/data';

test('a failed sign-in is shown and opens nothing', async ({ page, api }) => {
  api.on('POST /api/v2/auth/business/login', () => ({ status: 404, body: { message: 'No account uses that email.' } }));
  await page.goto('/');
  await expectAccessible(page);
  await page.getByLabel('Business Email').fill('nobody@example.co.ke');
  await page.getByLabel('Business Email').press('Enter');
  await expect(page.getByText('No account uses that email.')).toBeVisible();
  await expect(page.getByRole('navigation')).toHaveCount(0);
});

test.describe('signed in', () => {
  test.beforeEach(async ({ page, context, api, baseURL }) => {
    businessAccount(api);
    await signInBusiness(context, baseURL!);
    await page.goto('/');
  });

  test('invoices: aging and the list', async ({ page }) => {
    await page.getByRole('navigation').getByRole('button', { name: 'Invoices' }).click();
    await expect(page.getByTestId('ar-total')).toContainText('116,000');
    await expect(page.getByRole('button', { name: 'INV-0001' })).toBeVisible();
    await expectAccessible(page);
  });

  test('issues: a problem the books check found is listed', async ({ page, api }) => {
    api.on('GET /api/v2/countercheck/findings', { findings: [finding], active_by_severity: { high: 1 } });
    await page.getByRole('navigation').getByRole('button', { name: 'Issues Found' }).click();
    await expect(page.getByText('Two invoices from Mwangi Traders')).toBeVisible();
    await expectAccessible(page);
  });

  test('invoices look the same @visual', async ({ page }) => {
    await page.getByRole('navigation').getByRole('button', { name: 'Invoices' }).click();
    await expect(page.getByRole('button', { name: 'INV-0001' })).toBeVisible();
    await expect(page).toHaveScreenshot('invoices.png');
  });
});
