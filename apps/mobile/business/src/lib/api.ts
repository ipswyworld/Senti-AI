// apps/mobile/business/src/lib/api.ts
//
// Real API client for Senti Business mobile (task #248). Previously
// this app had zero API client of any kind - confirmed by direct
// inspection: AuthScreen.tsx faked login with setTimeout, useStore.ts's
// signIn ignored its own email/company arguments and hardcoded
// "Acacia Technologies" / "John Barasa", and no lib/ directory existed.
//
// Config note: this app has no native android/ios project scaffolding
// yet (confirmed - unlike apps/mobile/personal, which got that build
// out in an earlier session). react-native-config requires native
// linking that doesn't exist here, so API_BASE_URL is a plain editable
// constant below rather than an env-var read that would silently no-op
// without native setup. Swap this for react-native-config once this
// app gets the same native scaffolding treatment personal did.
import { createSecureTokenStore } from './secureToken';

export const API_BASE_URL = 'http://10.0.2.2:8000'; // Android emulator loopback to host; override for device/iOS testing

// The session token lives in the platform keystore, not AsyncStorage (see secureToken.ts).
const tokenStore = createSecureTokenStore('senti.business.session', 'senti_business_token');

export class ApiError extends Error {
  status: number;
  constructor(message: string, status: number) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
  }
}

export const getToken = tokenStore.getToken;
export const setToken = tokenStore.setToken;
export const clearToken = tokenStore.clearToken;

async function sentiFetch(path: string, options: RequestInit = {}): Promise<any> {
  const token = await getToken();

  let resp: Response;
  try {
    resp = await fetch(`${API_BASE_URL}${path}`, {
      ...options,
      headers: {
        'Content-Type': 'application/json',
        ...(token ? { Authorization: `Bearer ${token}` } : {}),
        ...(options.headers || {}),
      },
    });
  } catch (err) {
    throw new ApiError('Network error - check your connection', 0);
  }

  // A 401 from the sign-in endpoints is bad credentials, not an expired session.
  const isAuthAttempt = /^\/api\/v2\/auth\/business\/(login|register)/.test(path);
  if (resp.status === 401 && !isAuthAttempt) {
    await clearToken();
    throw new ApiError('Session expired, please sign in again', 401);
  }

  if (!resp.ok) {
    const body = await resp.json().catch(() => ({ error: resp.statusText }));
    throw new ApiError(body.error?.message || body.error || body.message || 'Request failed', resp.status);
  }

  return resp.status === 204 ? null : resp.json();
}

// ── AUTH (business tier - email only, no password) ───────────
// core/api/src/api/handlers/auth.rs: business_register/business_login
export const authRegister = (orgName: string, name: string, email: string) =>
  sentiFetch('/api/v2/auth/business/register', {
    method: 'POST',
    body: JSON.stringify({ org_name: orgName, name, email }),
  });

export const authLogin = (email: string) =>
  sentiFetch('/api/v2/auth/business/login', { method: 'POST', body: JSON.stringify({ email }) });

export const authMe = () => sentiFetch('/api/v2/auth/me');
export const authLogout = () => sentiFetch('/api/v2/auth/logout', { method: 'POST' }).catch(() => null);

// ── APPROVALS (real, approvals.rs) ───────────────────────────
export const listApprovals = (tenantId: string, status: string = 'pending') =>
  sentiFetch(`/api/v2/approvals?tenant_id=${encodeURIComponent(tenantId)}&status=${encodeURIComponent(status)}`);
export const approveRequest = (requestId: string, decidedBy: string) =>
  sentiFetch(`/api/v2/approvals/${requestId}/approve`, { method: 'POST', body: JSON.stringify({ decided_by: decidedBy }) });
export const rejectRequest = (requestId: string, decidedBy: string, reason?: string) =>
  sentiFetch(`/api/v2/approvals/${requestId}/reject`, { method: 'POST', body: JSON.stringify({ decided_by: decidedBy, reason: reason ?? null }) });

// ── WORKSPACE / LEDGER (real, this session's #238-#242 engine) ──
export const getWorkspaceConfig = () => sentiFetch('/api/v2/workspace/config');
export const getCapacityStatus = () => sentiFetch('/api/v2/workspace/capacity');
export const listBusinessEntities = (entityType?: string) =>
  sentiFetch(`/api/v2/workspace/entities${entityType ? `?entity_type=${encodeURIComponent(entityType)}` : ''}`);

// Real P&L/Balance Sheet figures computed from gl_accounts +
// gl_journal_lines - see workspace_config.rs's get_ledger_summary.
export interface LedgerSummary {
  revenue: number;
  expenses: number;
  net_income: number;
  assets: number;
  liabilities: number;
  equity: number;
  as_of: string;
}
export const getLedgerSummary = (): Promise<LedgerSummary> => sentiFetch('/api/v2/workspace/ledger/summary');

// Idempotency-key-aware sale posting (#248's offline-safety hook - see
// core/api/src/api/handlers/ledger_widgets.rs's record_sale, which now
// dedupes by this key so a queued item safely replayed after
// reconnecting never double-posts).
export interface RecordSaleInput {
  amount: number;
  payment_method: 'cash' | 'mpesa' | 'bank' | 'credit';
  description?: string;
  customer_entity_id?: string;
  idempotency_key: string;
}
export const recordSale = (input: RecordSaleInput) =>
  sentiFetch('/api/v2/workspace/ledger/sale', { method: 'POST', body: JSON.stringify(input) });

export { sentiFetch };
