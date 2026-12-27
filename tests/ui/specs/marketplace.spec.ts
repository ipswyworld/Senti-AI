import { expect, expectAccessible, test } from '../support/api';

const item = {
  slug: 'paye-calc', section_id: 'tools', item_type: 'tool', name: 'PAYE Calculator', tagline: 'Kenya PAYE in one tap',
  min_tier: 'personal', is_free: true, pricing_model: 'free', install_count: 120, rating_avg: 4.5,
  is_activated: false, is_featured: false, tags: [],
};

test('lists what the catalogue returns', async ({ page, api }) => {
  api.on('GET /api/v2/marketplace', { items: [item] });
  await page.goto('/');
  await expect(page.getByText('PAYE Calculator')).toBeVisible();
  await expectAccessible(page);
});

test('a catalogue that fails to load says so and shows no items', async ({ page, api }) => {
  api.on('GET /api/v2/marketplace', () => ({ status: 500, body: { error: 'catalogue offline' } }));
  await page.goto('/');
  await expect(page.getByText('catalogue offline')).toBeVisible();
  await expect(page.getByText('PAYE Calculator')).toHaveCount(0);
});
