const API_URL = import.meta.env.VITE_API_URL || 'http://localhost:8000';

const getCookie = (name) => {
  const value = `; ${document.cookie}`;
  const parts = value.split(`; ${name}=`);
  if (parts.length === 2) return parts.pop().split(';').shift();
  return null;
};

export class ApiError extends Error {
  constructor(message, status, { retryAfter, code, requiredRole, yourRole } = {}) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
    this.retryAfter = retryAfter ?? null;
    // Machine-readable reason when the server gives one, e.g. 'workspace_role_required' (A-45 role gate) with the
    // role the route needs and the caller's current role.
    this.code = code ?? null;
    this.requiredRole = requiredRole ?? null;
    this.yourRole = yourRole ?? null;
  }
}

// Wording for responses whose body has no message of its own (rate limiters
// and gateways often answer with an empty body).
const STATUS_FALLBACKS = {
  403: "You don't have permission to do that.",
  409: 'That conflicts with the current state - refresh and try again.',
  429: 'Too many requests - please wait a moment and try again.',
  503: 'The service is temporarily unavailable - please try again shortly.',
};

// Error bodies come in three shapes:
//   gateway AppError       {"error": {"code": "FORBIDDEN", "message": "..."}}
//   role gate (A-45)       {"error": "workspace_role_required", "message": "...", "required_role", "your_role"}
//   business engine (FastAPI, proxied as-is)  {"detail": "..."} or {"detail": [{"msg": "..."}]}
const ERROR_CODE = /^[a-z][a-z0-9_]*$/;

export const parseErrorBody = (body) => {
  const raw = body?.error ?? body?.message ?? body?.detail;
  let code;
  let message;
  if (typeof raw === 'string') {
    if (ERROR_CODE.test(raw) && raw.includes('_')) {
      code = raw;
      message = typeof body?.message === 'string' ? body.message : undefined;
    } else {
      message = raw;
    }
  } else if (Array.isArray(raw)) {
    message = raw.map((d) => d?.msg).filter(Boolean).join('; ') || undefined;
  } else if (raw && typeof raw === 'object') {
    message = raw.message;
    code = raw.code;
  }
  if (!message && typeof body?.detail === 'string') message = body.detail;
  return { message, code, requiredRole: body?.required_role, yourRole: body?.your_role };
};

const toApiError = async (resp) => {
  const body = await resp.json().catch(() => ({}));
  const { message, code, requiredRole, yourRole } = parseErrorBody(body);
  const retryAfter = Number(resp.headers?.get?.('Retry-After'));
  return new ApiError(
    message || STATUS_FALLBACKS[resp.status] || resp.statusText || 'Request failed',
    resp.status,
    {
      retryAfter: Number.isFinite(retryAfter) && retryAfter > 0 ? retryAfter : undefined,
      code,
      requiredRole,
      yourRole,
    },
  );
};

export const getToken = () =>
  getCookie('senti_business_token') || localStorage.getItem('senti_token') || '';

const expireSession = () => {
  document.cookie = 'senti_business_token=; Max-Age=0; path=/;';
  localStorage.removeItem('senti_token');
  window.location.href = '/login';
  throw new ApiError('Session expired, please sign in again', 401);
};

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
        // For a FormData body the browser sets the type itself, with the part boundary the server needs.
        ...(options.body instanceof FormData ? {} : { 'Content-Type': 'application/json' }),
        ...(token ? { 'Authorization': `Bearer ${token}` } : {}),
        ...(options.headers || {}),
      },
    });
  } catch (err) {
    if (err?.name === 'AbortError') throw err;
    throw new ApiError('Network error - check your connection', 0);
  }

  if (resp.status === 401) expireSession();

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

// Every workspace of this login, with its real name and the caller's role; `is_active` marks the current one.
export const listWorkspaces = () => sentiFetch('/api/v2/auth/workspaces');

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

// File downloads (CSV exports): same auth and error handling as sentiFetch, but the body is returned as a Blob with
// the server's suggested file name.
const sentiDownload = async (path) => {
  const token = getToken();
  let resp;
  try {
    resp = await fetch(`${API_URL}${path}`, {
      headers: token ? { 'Authorization': `Bearer ${token}` } : {},
    });
  } catch (err) {
    if (err?.name === 'AbortError') throw err;
    throw new ApiError('Network error - check your connection', 0);
  }
  if (resp.status === 401) expireSession();
  if (!resp.ok) throw await toApiError(resp);
  const disposition = resp.headers?.get?.('Content-Disposition') || '';
  const match = /filename="?([^";]+)"?/i.exec(disposition);
  return { blob: await resp.blob(), filename: match ? match[1] : null };
};

const query = (params) => {
  const q = new URLSearchParams();
  Object.entries(params).forEach(([k, v]) => {
    if (v !== undefined && v !== null && v !== '') q.set(k, String(v));
  });
  const s = q.toString();
  return s ? `?${s}` : '';
};
const post = (path, body) => sentiFetch(path, { method: 'POST', body: JSON.stringify(body ?? {}) });

// ── A-45: SALES INVOICES, RECEIPTS, KRA VAT EXPORT ─────────────
// Gateway: core/api/src/api/handlers/business.rs (proxy_invoice_*, proxy_receipt_*, proxy_kra_*), engine:
// models/senti_ml/business/business_main.py. The gateway pins tenant_id to the caller's workspace, so it is never
// sent from here. Bodies are always JSON objects (the engine's routes take `body: dict`). Amounts go as decimal
// strings so nothing is rounded through floating point.

export const listInvoices = ({ status, limit } = {}) =>
  sentiFetch(`/api/v2/business/invoices${query({ status, limit })}`);
export const getArAging = (asOf) => sentiFetch(`/api/v2/business/invoices/ar-aging${query({ as_of: asOf })}`);
export const getInvoice = (invoiceId) => sentiFetch(`/api/v2/business/invoices/${encodeURIComponent(invoiceId)}`);
export const createInvoice = (input) => post('/api/v2/business/invoices', input);
export const issueInvoice = (invoiceId, invoiceDate) =>
  post(`/api/v2/business/invoices/${encodeURIComponent(invoiceId)}/issue`, invoiceDate ? { invoice_date: invoiceDate } : {});
export const recordInvoicePayment = (invoiceId, { amount, method, reference, paidOn }) =>
  post(`/api/v2/business/invoices/${encodeURIComponent(invoiceId)}/payments`, {
    amount,
    method,
    reference: reference || null,
    ...(paidOn ? { paid_on: paidOn } : {}),
  });
export const voidInvoice = (invoiceId, reason) =>
  post(`/api/v2/business/invoices/${encodeURIComponent(invoiceId)}/void`, { reason });

// source_type: 'invoice' | 'invoice_payment' | 'pos_sale'; channel: 'sms' | 'whatsapp'.
export const sendReceipt = ({ sourceType, sourceId, channel, phone }) =>
  post('/api/v2/business/receipts/send', { source_type: sourceType, source_id: sourceId, channel, phone });
export const listReceipts = (sourceId) => sentiFetch(`/api/v2/business/receipts${query({ source_id: sourceId })}`);

// The engine lists deliveries per source, and a payment receipt is filed under the payment's id, so an invoice's
// full receipt log is the invoice's own deliveries plus each payment's, newest first.
export const listInvoiceDeliveries = async (invoice) => {
  const sources = [
    { id: invoice.invoice_id, label: 'Invoice' },
    ...(invoice.payments || []).map((p) => ({ id: p.payment_id, label: `Payment ${p.reference || ''}`.trim() })),
  ].filter((s) => s.id);
  const lists = await Promise.all(sources.map((s) =>
    listReceipts(s.id).then((rows) => (rows || []).map((r) => ({ ...r, source_label: s.label })))));
  return lists.flat().sort((a, b) => String(b.created_at).localeCompare(String(a.created_at)));
};

export const getVatSummary = (period) => sentiFetch(`/api/v2/business/kra/vat-summary${query({ period })}`);
// register: 'sales' | 'sales_unregistered' | 'purchases'
export const downloadVatExport = (period, register) =>
  sentiDownload(`/api/v2/business/kra/vat-export${query({ period, register })}`);

// ── A-45: WORKSPACE MEMBERS & ROLES (core/api/src/api/handlers/ict_admin.rs) ──
export const listMembers = () => sentiFetch('/api/v2/tenant/users');
export const inviteMember = ({ email, name, role }) => post('/api/v2/tenant/users/invite', { email, name, role });
export const changeMemberRole = (userHash, role) =>
  sentiFetch(`/api/v2/tenant/users/${encodeURIComponent(userHash)}/role`, { method: 'PATCH', body: JSON.stringify({ role }) });
export const removeMember = (userHash) =>
  sentiFetch(`/api/v2/tenant/users/${encodeURIComponent(userHash)}`, { method: 'DELETE' });

// ── COUNTERCHECK ENGINE: ISSUES FOUND (core/api/src/countercheck/mod.rs) ──
// status: 'active' (open + acknowledged, the default) | 'open' | 'acknowledged' | 'resolved' | 'dismissed' | 'all'
export const listFindings = ({ status, severity, checker, limit } = {}) =>
  sentiFetch(`/api/v2/countercheck/findings${query({ status, severity, checker, limit })}`);
export const runCountercheck = (checkers) => post('/api/v2/countercheck/run', checkers ? { checkers } : {});
// status: 'acknowledged' | 'resolved' | 'dismissed' | 'open'. Dismissing needs a note.
export const updateFinding = (findingId, status, note) =>
  sentiFetch(`/api/v2/countercheck/findings/${encodeURIComponent(findingId)}`, {
    method: 'PATCH',
    body: JSON.stringify(note ? { status, note } : { status }),
  });
export const applyFindingFix = (findingId) => post(`/api/v2/countercheck/findings/${encodeURIComponent(findingId)}/fix`);

// ── RECORDS AND KNOWLEDGE VAULT (core/api/src/records/mod.rs) ──
const recordPath = (id, rest = '') => `/api/v2/records/${encodeURIComponent(id)}${rest}`;
const upload = (path, file, fields) => {
  const form = new FormData();
  Object.entries(fields).forEach(([k, v]) => { if (v) form.append(k, String(v)); });
  form.append('file', file);
  return sentiFetch(path, { method: 'POST', body: form });
};
export const listRecords = (filters = {}) => sentiFetch(`/api/v2/records${query(filters)}`);
export const getRecord = (id) => sentiFetch(recordPath(id));
export const createRecord = ({ file, ...fields }) => upload('/api/v2/records', file, fields);
export const addRecordVersion = (id, { file, note }) => upload(recordPath(id, '/versions'), file, { note });
export const updateRecord = (id, changes) => sentiFetch(recordPath(id), { method: 'PATCH', body: JSON.stringify(changes) });
export const deleteRecord = (id) => sentiFetch(recordPath(id), { method: 'DELETE' });
export const checkoutRecord = (id) => post(recordPath(id, '/checkout'));
export const releaseRecord = (id) => post(recordPath(id, '/release'));
export const setRecordHold = (id, on, note) => post(recordPath(id, '/hold'), { on, note });
export const downloadRecord = (id, version) => sentiDownload(recordPath(id, `/versions/${version}/download`));

// ── FX IMPACT, SUPPORT AND ANNOUNCEMENTS (core/api/src/fx_impact.rs, platform_ops.rs) ──
export const getFxImpact = ({ currency, newRate, oldRate }) =>
  sentiFetch(`/api/v2/business/fx-impact${query({ currency, new_rate: newRate, old_rate: oldRate })}`);
export const listTickets = () => sentiFetch('/api/v2/support/tickets');
export const openTicket = ({ subject, body }) => post('/api/v2/support/tickets', { subject, body });
export const listAnnouncements = () => sentiFetch('/api/v2/announcements');

export { sentiFetch, sentiDownload, API_URL };
