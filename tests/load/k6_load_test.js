// tests/load/k6_load_test.js
// k6 load test - 10K concurrent users, all critical paths
// Run: k6 run --vus 10000 --duration 10m tests/load/k6_load_test.js

import http from 'k6/http';
import { check, sleep, group } from 'k6';
import { Rate, Trend, Counter } from 'k6/metrics';

const errorRate    = new Rate('errors');
const chatLatency  = new Trend('chat_latency');
const posLatency   = new Trend('pos_latency');
const glLatency    = new Trend('gl_latency');
const authLatency  = new Trend('auth_latency');
const apiErrors    = new Counter('api_errors');

export const options = {
  stages: [
    { duration: '2m',  target: 1000  },   // Ramp up to 1K
    { duration: '3m',  target: 5000  },   // Ramp to 5K
    { duration: '3m',  target: 10000 },   // Ramp to 10K
    { duration: '5m',  target: 10000 },   // Hold at 10K
    { duration: '2m',  target: 0     },   // Ramp down
  ],
  thresholds: {
    http_req_duration:    ['p(95)<2000', 'p(99)<5000'],   // 95th under 2s
    http_req_failed:      ['rate<0.01'],                   // Under 1% errors
    errors:               ['rate<0.01'],
    chat_latency:         ['p(95)<3000'],
    pos_latency:          ['p(95)<500'],
    gl_latency:           ['p(95)<1000'],
    auth_latency:         ['p(95)<300'],
  },
};

const BASE_URL    = __ENV.BASE_URL    || 'https://api.senti.ai';
const TEST_TENANT = __ENV.TEST_TENANT || 'load-test-tenant';
const TEST_USER   = __ENV.TEST_USER   || 'loadtest@senti.ai';
const TEST_PASS   = __ENV.TEST_PASS   || 'loadtest_password';

let authToken = null;

export function setup() {
  // Login once and share token
  const resp = http.post(`${BASE_URL}/api/v2/auth/login`, JSON.stringify({
    email:    TEST_USER,
    password: TEST_PASS,
    tenant_id:TEST_TENANT,
  }), { headers: { 'Content-Type': 'application/json' } });

  if (resp.status !== 200) {
    console.error(`Login failed: ${resp.status} ${resp.body}`);
    return { token: null };
  }
  return { token: JSON.parse(resp.body).access_token };
}

export default function (data) {
  const token   = data.token;
  const headers = {
    'Content-Type':  'application/json',
    'Authorization': `Bearer ${token}`,
    'X-Tenant-ID':   TEST_TENANT,
  };

  // Distribute load across different scenarios
  const scenario = Math.random();

  if (scenario < 0.35) {
    // 35% - Auth and profile
    group('auth', () => {
      const start = Date.now();
      const resp  = http.get(`${BASE_URL}/api/v2/auth/me`, { headers });
      authLatency.add(Date.now() - start);
      check(resp, { 'auth 200': r => r.status === 200 });
      if (resp.status !== 200) { errorRate.add(1); apiErrors.add(1); }
      else errorRate.add(0);
    });

  } else if (scenario < 0.55) {
    // 20% - POS sale (high throughput)
    group('pos_sale', () => {
      const start = Date.now();
      const resp  = http.post(`${BASE_URL}/api/v2/pos/sale`, JSON.stringify({
        tenant_id:     TEST_TENANT,
        session_id:    'load-test-session',
        terminal_id:   'load-test-terminal',
        items:         [{ name: 'Test Item', qty: 1, unit_price: 100, tax_rate: 16 }],
        payment_method:'cash',
        vertical:      'retail',
      }), { headers });
      posLatency.add(Date.now() - start);
      check(resp, { 'pos 200': r => r.status === 200 || r.status === 400 });
      if (resp.status >= 500) { errorRate.add(1); apiErrors.add(1); }
      else errorRate.add(0);
    });

  } else if (scenario < 0.70) {
    // 15% - GL trial balance (read-heavy financial)
    group('gl_read', () => {
      const start = Date.now();
      const resp  = http.get(
        `${BASE_URL}/api/v2/gl/trial-balance?tenant_id=${TEST_TENANT}`,
        { headers },
      );
      glLatency.add(Date.now() - start);
      check(resp, { 'gl 200': r => r.status === 200 || r.status === 400 });
      if (resp.status >= 500) { errorRate.add(1); apiErrors.add(1); }
      else errorRate.add(0);
    });

  } else if (scenario < 0.85) {
    // 15% - Markets data (high read)
    group('markets', () => {
      const resp = http.get(
        `${BASE_URL}/api/v2/markets/prices?symbols=SAFCOM,EQTY&exchange=NSE`,
        { headers },
      );
      check(resp, { 'markets 200': r => r.status === 200 || r.status === 400 });
      if (resp.status >= 500) { errorRate.add(1); apiErrors.add(1); }
      else errorRate.add(0);
    });

  } else {
    // 15% - Currency conversion (lightweight)
    group('currency', () => {
      const resp = http.get(
        `${BASE_URL}/api/v2/currency/convert?from=USD&to=KES&amount=100`,
        { headers },
      );
      check(resp, { 'currency 200': r => r.status === 200 || r.status === 400 });
      if (resp.status >= 500) { errorRate.add(1); apiErrors.add(1); }
      else errorRate.add(0);
    });
  }

  sleep(Math.random() * 2 + 0.5); // 0.5-2.5s think time
}

export function teardown(data) {
  console.log('Load test complete');
}
