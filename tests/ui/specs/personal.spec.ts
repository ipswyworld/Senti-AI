import { expect, expectAccessible, test } from '../support/api';
import { personalAccount, signInPersonal, thread } from '../support/data';

test.describe('signing in', () => {
  test('a wrong number is explained, a right one opens the dashboard', async ({ page, api }) => {
    personalAccount(api);
    api.on('POST /api/v2/auth/login', { token: 'test-session', user_hash: 'abcd1234', tier: 'personal', expires_in: 3600 });
    await page.goto('/');
    await expect(page).toHaveURL(/\/login$/);
    await expectAccessible(page);

    await page.getByLabel('Phone number').fill('12345');
    await page.getByRole('button', { name: 'Continue' }).click();
    await expect(page.getByRole('alert')).toContainText('valid Kenyan number');
    expect(api.sent('POST', '/api/v2/auth/login')).toHaveLength(0);

    await page.getByLabel('Phone number').fill('0712345678');
    await page.getByRole('button', { name: 'Continue' }).click();
    await expect(page.getByRole('heading', { level: 1 })).toContainText('Wanjiru');
    expect(api.sent('POST', '/api/v2/auth/login')[0].body).toEqual({ phone: '0712345678' });
  });

  test('an ended session goes back to sign-in', async ({ page, api }) => {
    personalAccount(api);
    api.on('GET /api/v2/auth/me', () => ({ status: 401 }));
    await signInPersonal(page);
    await page.goto('/currency');
    await expect(page.getByRole('button', { name: 'Continue' })).toBeVisible();
  });
});

test.describe('signed in', () => {
  test.beforeEach(async ({ page, api }) => {
    personalAccount(api);
    await signInPersonal(page);
  });

  test('the dashboard shows this month and records an expense', async ({ page, api }) => {
    api.on('POST /api/v2/me/transactions', ({ body }) => ({ body: { transaction_id: 'x-9', source: 'manual', occurred_at: '2026-11-18T06:30:00Z', ...body } }));
    await page.goto('/');
    await expect(page.getByText('KES 25,400')).toBeVisible();
    await expectAccessible(page);

    await page.getByRole('button', { name: 'Add', exact: true }).click();
    await page.getByPlaceholder('Amount (KES)').fill('350');
    await page.getByPlaceholder('Description (optional)').fill('Lunch');
    await page.getByRole('button', { name: 'Save transaction' }).click();
    await expect(page.getByText('Added.')).toBeVisible();
    expect(api.sent('POST', '/api/v2/me/transactions')[0].body).toEqual({ amount_kes: 350, direction: 'expense', category: 'food', description: 'Lunch' });
  });

  test('a first question starts a conversation and shows the answer', async ({ page, api }) => {
    const created = { ...thread, thread_id: 't-2', title: 'PAYE', message_count: 0 };
    api
      .on('POST /api/v2/chat/thread', created)
      .on('GET /api/v2/chat/thread/:id', { ...created, messages: [] })
      .on('PATCH /api/v2/chat/thread/:id', {})
      .on('POST /api/v2/personal/process', { response: 'PAYE on a salary' })
      .on('POST /api/v2/chat/message', {
        message_id: 'm-2', thread_id: 't-2', response: 'Your PAYE is shown on your payslip.', fee_used: true,
        response_type: 'text', latency_ms: 20, blocks: null,
        trust_assessment: { hallucination_risk: 'low', grounded_by_fee: true, source_count: 1, summary: '' },
      });
    await page.goto('/chat');
    await page.getByPlaceholder(/Ask Senti anything/).fill('What is my PAYE?');
    await page.getByRole('button', { name: 'Send message' }).click();
    await expect(page.getByText('Your PAYE is shown on your payslip.')).toBeVisible();
    await expect(page.getByText('What is my PAYE?').first()).toBeVisible();
    await expect(page).toHaveURL(/\/chat\/t-2$/);
    await expectAccessible(page);
  });

  test('currency: shows the converted amount, and the reason when there is no rate', async ({ page, api }) => {
    api.on('POST /api/v2/currency/convert', ({ body }) => (
      body.to_ccy === 'KES' ? { body: { converted: 12950, rate: 129.5 } } : { body: { error: 'No rate for TZS today.' } }
    ));
    await page.goto('/currency');
    await page.getByRole('button', { name: 'Convert', exact: true }).click();
    await expect(page.getByText('12,950 KES')).toBeVisible();
    await page.getByLabel('To', { exact: true }).selectOption('TZS');
    await page.getByRole('button', { name: 'Convert', exact: true }).click();
    await expect(page.getByText('No rate for TZS today.')).toBeVisible();
  });

  for (const [name, path] of [['dashboard', '/'], ['currency', '/currency'], ['calculators', '/calculators']]) {
    test(`${name} looks the same @visual`, async ({ page }) => {
      await page.goto(path);
      await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
      await page.waitForLoadState('networkidle');
      await expect(page).toHaveScreenshot(`${name}.png`, { fullPage: true });
    });
  }
});

test('sign-in looks the same @visual', async ({ page }) => {
  await page.goto('/login');
  await expect(page).toHaveScreenshot('login.png');
});
