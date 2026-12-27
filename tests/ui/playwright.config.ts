import { defineConfig, devices } from '@playwright/test';

// Browser tests for the web apps (A-21). The gateway is not started: support/api.ts answers every API call,
// so a run needs no database and the data never changes. Real end-to-end checks against the running stack are
// tests/e2e/*.py.
const APPS = {
  landing: { dir: 'apps/web/landing', port: 5295 },
  personal: { dir: 'apps/web/personal', port: 5291 },
  business: { dir: 'apps/web/business', port: 5298 },
  institutional: { dir: 'apps/web/institutional', port: 5292 },
  marketplace: { dir: 'apps/web/marketplace', port: 5293 },
  developers: { dir: 'apps/web/developer_portal', port: 5294 },
  staff: { dir: 'senti_control_centre', port: 5296 },
};
const url = (app: keyof typeof APPS) => `http://localhost:${APPS[app].port}`;

export default defineConfig({
  testDir: './specs',
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 1 : 0,
  workers: process.env.CI ? 2 : undefined,
  reporter: process.env.CI ? [['github'], ['html', { open: 'never' }]] : 'list',
  use: {
    locale: 'en-KE',
    timezoneId: 'Africa/Nairobi',
    colorScheme: 'light',
    trace: 'on-first-retry',
    contextOptions: { reducedMotion: 'reduce' },
  },
  expect: { toHaveScreenshot: { animations: 'disabled', maxDiffPixelRatio: 0.005 } },
  // Fonts differ between systems, so each one has its own baselines; CI compares against the linux ones.
  snapshotPathTemplate: '{testDir}/../baselines/{platform}/{projectName}/{arg}{ext}',
  projects: [
    { name: 'landing', testMatch: /landing\..*spec\.ts/, use: { ...devices['Desktop Chrome'], baseURL: url('landing') } },
    { name: 'personal', testMatch: /personal\..*spec\.ts/, use: { ...devices['Desktop Chrome'], baseURL: url('personal') } },
    { name: 'personal-phone', testMatch: /personal\..*spec\.ts/, use: { ...devices['Pixel 7'], baseURL: url('personal') } },
    { name: 'business', testMatch: /business\..*spec\.ts/, use: { ...devices['Desktop Chrome'], baseURL: url('business') } },
    { name: 'institutional', testMatch: /institutional\..*spec\.ts/, use: { ...devices['Desktop Chrome'], baseURL: url('institutional') } },
    { name: 'marketplace', testMatch: /marketplace\..*spec\.ts/, use: { ...devices['Desktop Chrome'], baseURL: url('marketplace') } },
    { name: 'developers', testMatch: /developers\..*spec\.ts/, use: { ...devices['Desktop Chrome'], baseURL: url('developers') } },
    { name: 'staff', testMatch: /staff\..*spec\.ts/, use: { ...devices['Desktop Chrome'], baseURL: url('staff') } },
  ],
  webServer: Object.values(APPS).map(({ dir, port }) => ({
    command: `npm run dev -- --port ${port} --strictPort`,
    cwd: `../../${dir}`,
    url: `http://localhost:${port}`,
    reuseExistingServer: !process.env.CI,
    timeout: 120_000,
  })),
});
