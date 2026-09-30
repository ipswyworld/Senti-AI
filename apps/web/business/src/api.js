const API_URL = import.meta.env.VITE_API_URL || 'http://localhost:8000';

const getCookie = (name) => {
  const value = `; ${document.cookie}`;
  const parts = value.split(`; ${name}=`);
  if (parts.length === 2) return parts.pop().split(';').shift();
  return null;
};

export class ApiError extends Error {
  constructor(message, status, { retryAfter } = {}) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
    this.retryAfter = retryAfter ?? null;
  }
}

// Wording for responses whose body has no message of its own (rate limiters
// and gateways often answer with an empty body).
const STATUS_FALLBACKS = {
  403: "You don't have permission to do that.",
  409: 'That conflicts with the current state - refresh and try again.',
  429: 'Too many requests - please wait a moment and try again.',
};

const toApiError = async (resp) => {
  const body = await resp.json().catch(() => ({}));
  const raw = body?.error ?? body?.message;
  const fromBody = typeof raw === 'string' ? raw : raw?.message;
  const retryAfter = Number(resp.headers?.get?.('Retry-After'));
  return new ApiError(
    fromBody || STATUS_FALLBACKS[resp.status] || resp.statusText || 'Request failed',
    resp.status,
    { retryAfter: Number.isFinite(retryAfter) && retryAfter > 0 ? retryAfter : undefined },
  );
};

export const getToken = () =>
  getCookie('senti_business_token') || localStorage.getItem('senti_token') || '';

// Throws ApiError on every failure (network, 4xx, 5xx) - nothing is swallowed.
// A 401 additionally clears the session and sends the user to /login; it used
// to `return null`, which callers could not tell apart from "no data".
const sentiFetch = async (path, options = {}) => {
  const token = getToken();

  let resp;
  try {
    resp = await fetch(`${API_URL}${path}`, {
      ...options,
      headers: {
        'Content-Type': 'application/json',
        ...(token ? { 'Authorization': `Bearer ${token}` } : {}),
        ...(options.headers || {}),
      },
    });
  } catch (err) {
    if (err?.name === 'AbortError') throw err;
    throw new ApiError('Network error - check your connection', 0);
  }

  if (resp.status === 401) {
    document.cookie = 'senti_business_token=; Max-Age=0; path=/;';
    localStorage.removeItem('senti_token');
    window.location.href = '/login';
    throw new ApiError('Session expired, please sign in again', 401);
  }

  if (!resp.ok) throw await toApiError(resp);

  if (resp.status === 204) return null;
  try {
    return await resp.json();
  } catch {
    throw new ApiError('Unexpected response from the server', resp.status);
  }
};

// ── REAL DATA METHODS (task #249) ───────────────────────────
// Previously this file exported only the raw sentiFetch primitive;
// App.jsx's dashboard panels (PAR30 monitor, loan qualifier, tasks
// queue) used hardcoded seed arrays instead of calling any of the real
// endpoints below - all of which already exist (auth.rs's MeResponse,
// approvals.rs, and this session's workspace_config.rs/ledger_widgets.rs/
// template_synthesis.rs). Named here so App.jsx stops inventing data.

export const authMe = () => sentiFetch('/api/v2/auth/me');

// approvals.rs's list_approvals takes tenant_id as a query param rather
// than deriving it from the JWT - mirrored here exactly, not guessed.
export const listApprovals = (tenantId, status = 'pending') =>
  sentiFetch(`/api/v2/approvals?tenant_id=${encodeURIComponent(tenantId)}&status=${encodeURIComponent(status)}`);
export const approveRequest = (requestId, decidedBy, reason) =>
  sentiFetch(`/api/v2/approvals/${requestId}/approve`, { method: 'POST', body: JSON.stringify({ decided_by: decidedBy, reason: reason ?? null }) });
export const rejectRequest = (requestId, decidedBy, reason) =>
  sentiFetch(`/api/v2/approvals/${requestId}/reject`, { method: 'POST', body: JSON.stringify({ decided_by: decidedBy, reason: reason ?? null }) });

// Workspace/template/widget engine (#238-#242).
export const listBusinessTemplates = () => sentiFetch('/api/v2/business-templates');
export const applyTemplate = (templateKey) =>
  sentiFetch('/api/v2/workspace/apply-template', { method: 'POST', body: JSON.stringify({ template_key: templateKey }) });
export const getWorkspaceConfig = () => sentiFetch('/api/v2/workspace/config');
export const listInstalledWidgets = () => sentiFetch('/api/v2/workspace/widgets');
export const listBusinessEntities = (entityType) =>
  sentiFetch(`/api/v2/workspace/entities${entityType ? `?entity_type=${encodeURIComponent(entityType)}` : ''}`);
export const createBusinessEntity = (input) =>
  sentiFetch('/api/v2/workspace/entities', { method: 'POST', body: JSON.stringify(input) });
export const getCapacityStatus = () => sentiFetch('/api/v2/workspace/capacity');

// Core ledger widgets (#240) - every business-tier financial action
// posts a real double-entry journal entry through these.
export const recordSale = (input) => sentiFetch('/api/v2/workspace/ledger/sale', { method: 'POST', body: JSON.stringify(input) });
export const recordDebtPayment = (input) => sentiFetch('/api/v2/workspace/ledger/debt-payment', { method: 'POST', body: JSON.stringify(input) });
export const recordExpense = (input) => sentiFetch('/api/v2/workspace/ledger/expense', { method: 'POST', body: JSON.stringify(input) });
export const adjustStock = (input) => sentiFetch('/api/v2/workspace/stock/adjust', { method: 'POST', body: JSON.stringify(input) });
export const recordShiftCashdrop = (input) => sentiFetch('/api/v2/workspace/shift/cashdrop', { method: 'POST', body: JSON.stringify(input) });

export { sentiFetch, API_URL };
