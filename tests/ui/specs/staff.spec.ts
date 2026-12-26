import { expect, expectAccessible, test } from '../support/api';

// The Control Centre's signed-in pages each load a dozen lists and are not covered here yet.
test('a page opened without a session goes to the staff sign-in', async ({ page }) => {
  await page.goto('/platform/tenants');
  await expect(page).toHaveURL(/\/login$/);
  await expect(page.getByText('Staff Control Room')).toBeVisible();
  await expectAccessible(page);
});

test('a wrong password is shown and stays on the sign-in page', async ({ page, api }) => {
  api.on('POST /api/v2/auth/staff/login', () => ({ status: 401, body: { error: 'Invalid credentials' } }));
  await page.goto('/login');
  await page.getByLabel('Work Email').fill('someone@example.co.ke');
  await page.getByLabel('Password').fill('not-the-password');
  await page.getByRole('button', { name: 'Sign In' }).click();
  await expect(page.getByRole('alert')).toHaveText('Invalid credentials');
  await expect(page).toHaveURL(/\/login$/);
});
