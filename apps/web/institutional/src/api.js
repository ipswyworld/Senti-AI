// apps/web/institutional/src/api.js
//
// Real API client for Senti Institutional. Previously this app had zero
// API client of any kind (confirmed by audit — 907-line App.jsx reading
// entirely from src/data/mockData.js, no fetch/axios call anywhere).
// This is the first real wiring: auth against the institutional-tier
// endpoints added in core/api/src/api/handlers/auth.rs (institutional
// had no self-serve register/login before this change either — it was
// staff-bootstrap only), plus the Layer 0 multi-workspace endpoints so
// one login can move between the personal/business/institutional
// workspaces it belongs to.
//
// Deliberately mirrors apps/web/personal/src/api.js's shape (same
// sentiFetch contract: throws ApiError, no silent mock fallback) so the
// pattern stays consistent across tiers rather than diverging per app.

const API_URL = import.meta.env.VITE_API_URL || 'http://localhost:8000';
const TOKEN_KEY = 'senti_institutional_token';

class ApiError extends Error {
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
    fromBody || STATUS_FALLBACKS[resp.status] || 'Request failed',
    resp.status,
    { retryAfter: Number.isFinite(retryAfter) && retryAfter > 0 ? retryAfter : undefined },
  );
};

const PUBLIC_PATHS = [
  '/api/v2/auth/institutional/register',
  '/api/v2/auth/institutional/login',
];

export const getToken = () => localStorage.getItem(TOKEN_KEY) || '';
export const setToken = (token) => localStorage.setItem(TOKEN_KEY, token);
export const clearToken = () => localStorage.removeItem(TOKEN_KEY);

const sentiFetch = async (path, options = {}) => {
  const token = getToken();

  let resp;
  try {
    resp = await fetch(`${API_URL}${path}`, {
      ...options,
      headers: {
        'Content-Type': 'application/json',
        ...(token ? { Authorization: `Bearer ${token}` } : {}),
        ...(options.headers || {}),
      },
    });
  } catch (err) {
    if (err?.name === 'AbortError') throw err;
    throw new ApiError('Network error - check your connection', 0);
  }

  if (resp.status === 401) {
    clearToken();
    if (!PUBLIC_PATHS.includes(path)) {
      window.location.href = '/login';
    }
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

// ── AUTH (institutional tier) ───────────────────────────────
// core/api/src/api/handlers/auth.rs: institutional_register/institutional_login
export const authRegister = (orgName, name, email, countryCode) =>
  sentiFetch('/api/v2/auth/institutional/register', {
    method: 'POST',
    body: JSON.stringify({ org_name: orgName, name, email, country_code: countryCode ?? null }),
  });

export const authLogin = (email) =>
  sentiFetch('/api/v2/auth/institutional/login', {
    method: 'POST',
    body: JSON.stringify({ email }),
  });

// Real response shape (core/api/src/api/handlers/auth.rs MeResponse):
// { user_hash_prefix, tier, mode, tenant_id, expires_in_secs, name_display, member_since }
export const authMe = () => sentiFetch('/api/v2/auth/me');

export const authLogout = () =>
  sentiFetch('/api/v2/auth/logout', { method: 'POST' }).catch(() => null);

// ── WORKSPACES (Layer 0 multi-workspace identity) ───────────
// One login can hold the implicit personal workspace plus any number of
// business/institutional tenant memberships. list_workspaces enumerates
// them; switch_workspace mints a freshly-scoped token without a re-login.
export const listWorkspaces = () => sentiFetch('/api/v2/auth/workspaces');

export const switchWorkspace = (tenantId) =>
  sentiFetch('/api/v2/auth/workspaces/switch', {
    method: 'POST',
    body: JSON.stringify({ tenant_id: tenantId ?? null }),
  }).then((res) => {
    setToken(res.token);
    return res;
  });

// ── CHAT (Layer 0, shared with Personal/Business) ───────────
// core/api/src/api/handlers/chat.rs — same real contract as
// apps/web/personal/src/api.js and the fixed apps/web/business chat
// component (#252). Not yet called from App.jsx (that's #250's full
// rebuild), but ready for it rather than making #250 re-derive this.
export const listThreads = () => sentiFetch('/api/v2/chat/thread');

export const createThread = (title) =>
  sentiFetch('/api/v2/chat/thread', { method: 'POST', body: JSON.stringify({ title: title ?? null }) });

export const getThread = (threadId) => sentiFetch(`/api/v2/chat/thread/${threadId}`);

export const sendMessage = (content, threadId) =>
  sentiFetch('/api/v2/chat/message', {
    method: 'POST',
    body: JSON.stringify({ content, thread_id: threadId ?? null }),
  });

// ── INSTITUTIONAL PORTAL CONFIG (org-side tenant admin seed) ─
// core/api/src/institutional/portal_config.rs — real tenant-scoped
// branding/marketplace-activation/MCP-connection config, already built
// but never called from this app until now.
export const getPortalConfig = () => sentiFetch('/api/v2/institutional/portal-config');

// ── TENANT ADMIN (task #243) ─────────────────────────────────
// core/api/src/api/handlers/ict_admin.rs — real, already built before
// this session (portal_configs/branding/roles CRUD); this app simply
// never called any of it. Field shapes match BrandingInput/
// PortalConfigInput exactly (verified by reading the handler source).
export const listPortalConfigs = () => sentiFetch('/api/v2/tenant/portal-configs');
export const createPortalConfig = (input) =>
  sentiFetch('/api/v2/tenant/portal-configs', { method: 'POST', body: JSON.stringify(input) });
export const updatePortalConfig = (id, input) =>
  sentiFetch(`/api/v2/tenant/portal-configs/${id}`, { method: 'PUT', body: JSON.stringify(input) });
export const deletePortalConfig = (id) =>
  sentiFetch(`/api/v2/tenant/portal-configs/${id}`, { method: 'DELETE' });

export const getBranding = () => sentiFetch('/api/v2/tenant/branding');
export const updateBranding = (input) =>
  sentiFetch('/api/v2/tenant/branding', { method: 'PUT', body: JSON.stringify(input) });

export const listRoles = () => sentiFetch('/api/v2/tenant/roles');
export const createRole = (input) =>
  sentiFetch('/api/v2/tenant/roles', { method: 'POST', body: JSON.stringify(input) });

// ── BRANCHES (task #243/#247) ────────────────────────────────
export const listBranches = () => sentiFetch('/api/v2/institutional/branches');
export const createBranch = (branchName, branchCode, region) =>
  sentiFetch('/api/v2/institutional/branches', {
    method: 'POST', body: JSON.stringify({ branch_name: branchName, branch_code: branchCode, region: region ?? null }),
  });
export const updateBranch = (branchId, patch) =>
  sentiFetch(`/api/v2/institutional/branches/${branchId}`, { method: 'PATCH', body: JSON.stringify(patch) });
export const tellerBranchSummary = (branchId, since) =>
  sentiFetch(`/api/v2/institutional/branches/${branchId}/teller-summary${since ? `?since=${encodeURIComponent(since)}` : ''}`);

// ── AML/COMPLIANCE CASES (task #244) ─────────────────────────
// core/api/src/compliance/case_management.rs — real, already built;
// this app never called it either.
export const listCases = (status = 'open') => sentiFetch(`/api/v2/compliance/cases?status=${encodeURIComponent(status)}`);
export const createCase = (subjectRef, caseType) =>
  sentiFetch('/api/v2/compliance/cases', {
    method: 'POST', body: JSON.stringify({ subject_ref: subjectRef, case_type: caseType }),
  });
export const assignCase = (caseId, investigator) =>
  sentiFetch(`/api/v2/compliance/cases/${caseId}/assign`, { method: 'POST', body: JSON.stringify({ investigator }) });
export const listCaseNotes = (caseId) => sentiFetch(`/api/v2/compliance/cases/${caseId}/notes`);
export const addCaseNote = (caseId, note) =>
  sentiFetch(`/api/v2/compliance/cases/${caseId}/notes`, { method: 'POST', body: JSON.stringify({ note }) });
export const closeCase = (caseId, resolution) =>
  sentiFetch(`/api/v2/compliance/cases/${caseId}/close`, { method: 'POST', body: JSON.stringify({ resolution }) });

// ── SENTINEL (task #245) ─────────────────────────────────────
// core/api/src/sentinel_operations.rs / sentinel.rs — real, already
// built; this app never called it either.
export const listSentinelAlerts = () => sentiFetch('/api/v2/sentinel/alerts');
export const updateSentinelAlert = (alertId, status, assignedTo) =>
  sentiFetch(`/api/v2/sentinel/alerts/${alertId}`, {
    method: 'PATCH', body: JSON.stringify({ status, assigned_to: assignedTo ?? null }),
  });
export const runSentinelDetections = () => sentiFetch('/api/v2/sentinel/run-detections', { method: 'POST' });
export const runSentinelOpsDetections = () => sentiFetch('/api/v2/sentinel/operations/run-detections', { method: 'POST' });
export const sentinelCorrelation = () => sentiFetch('/api/v2/sentinel/correlation');
export const sentinelSequenceAnomalies = () => sentiFetch('/api/v2/sentinel/sequence-anomalies');

// ── LOAN ORIGINATION (task #246) ─────────────────────────────
export const listLoanApplications = (status) =>
  sentiFetch(`/api/v2/institutional/loans/applications${status ? `?status=${encodeURIComponent(status)}` : ''}`);
export const submitLoanApplication = (input) =>
  sentiFetch('/api/v2/institutional/loans/applications', { method: 'POST', body: JSON.stringify(input) });
export const decideLoanApplication = (applicationId, decision, approvedAmount, reason) =>
  sentiFetch(`/api/v2/institutional/loans/applications/${applicationId}/decision`, {
    method: 'PATCH',
    body: JSON.stringify({ decision, approved_amount: approvedAmount ?? null, decision_reason: reason ?? null }),
  });

export { ApiError, sentiFetch, API_URL };
