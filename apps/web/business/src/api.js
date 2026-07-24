const API_URL = import.meta.env.VITE_API_URL || 'http://localhost:8000';

const getCookie = (name) => {
  const value = `; ${document.cookie}`;
  const parts = value.split(`; ${name}=`);
  if (parts.length === 2) return parts.pop().split(';').shift();
  return null;
};

const sentiFetch = async (path, options = {}) => {
  const token = getCookie('senti_business_token') || localStorage.getItem('senti_token') || '';
  const resp = await fetch(`${API_URL}${path}`, {
    ...options,
    headers: {
      'Content-Type': 'application/json',
      ...(token ? { 'Authorization': `Bearer ${token}` } : {}),
      ...(options.headers || {}),
    },
  });

  if (resp.status === 401) {
    document.cookie = 'senti_business_token=; Max-Age=0; path=/;';
    window.location.href = '/login';
    return null;
  }

  if (!resp.ok) {
    const err = await resp.json().catch(() => ({ error: resp.statusText }));
    throw new Error(err.error || 'Request failed');
  }

  return resp.status === 204 ? null : resp.json();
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
