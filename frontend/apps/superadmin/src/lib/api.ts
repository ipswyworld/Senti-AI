// frontend/apps/superadmin/src/lib/api.ts

import { useAuthStore } from '../stores/authStore';

const BASE_URL = import.meta.env.VITE_API_URL || 'http://localhost:8000';

class ApiError extends Error {
  constructor(public status: number, message: string) {
    super(message);
    this.name = 'ApiError';
  }
}

async function request<T>(
  method: string,
  path:   string,
  body?:  any,
  params?: Record<string, any>,
): Promise<T> {
  const token = useAuthStore.getState().token;

  const url   = new URL(`${BASE_URL}${path}`);
  if (params) {
    Object.entries(params).forEach(([k, v]) => {
      if (v !== undefined && v !== null) url.searchParams.set(k, String(v));
    });
  }

  const headers: Record<string, string> = {
    'Content-Type': 'application/json',
  };
  if (token) headers['Authorization'] = `Bearer ${token}`;

  const resp = await fetch(url.toString(), {
    method,
    headers,
    body: body ? JSON.stringify(body) : undefined,
  });

  if (resp.status === 401) {
    useAuthStore.getState().logout();
    throw new ApiError(401, 'Session expired');
  }

  if (!resp.ok) {
    const err = await resp.json().catch(() => ({ error: resp.statusText }));
    throw new ApiError(resp.status, err.error || err.message || 'Request failed');
  }

  if (resp.status === 204) return undefined as T;
  return resp.json();
}

export const api = {
  get:    <T>(path: string, params?: Record<string, any>) =>
    request<T>('GET', path, undefined, params),
  post:   <T>(path: string, body?: any) =>
    request<T>('POST', path, body),
  patch:  <T>(path: string, body?: any) =>
    request<T>('PATCH', path, body),
  put:    <T>(path: string, body?: any) =>
    request<T>('PUT', path, body),
  delete: <T>(path: string) =>
    request<T>('DELETE', path),
};

// ── AUTH ─────────────────────────────────────────────────────
export const authApi = {
  login:          (email: string, password: string) =>
    api.post<{ access_token: string; user: any }>('/api/v2/auth/login', { email, password }),
  verifyMfa:      (token: string, code: string) =>
    api.post<{ access_token: string }>('/api/v2/auth/mfa/verify', { token, code }),
  me:             () => api.get<any>('/api/v2/auth/me'),
  logout:         () => api.post('/api/v2/auth/logout'),
};

// ── ADMIN ─────────────────────────────────────────────────────
export const adminApi = {
  // Dashboard
  dashboard:      () => api.get<any>('/api/v2/admin/dashboard'),
  systemHealth:   () => api.get<any>('/api/v2/admin/system/health'),

  // Nodes
  nodes:          () => api.get<{ nodes: any[]; total: number }>('/api/v2/admin/nodes'),
  dispatch:       (node_id: string, action: string, params: any) =>
    api.post('/api/v2/admin/dispatch', { node_id, action, params }),

  // Tenants
  tenants:        (p?: any) => api.get<any>('/api/v2/admin/tenants', p),
  tenant:         (id: string) => api.get<any>(`/api/v2/admin/tenants/${id}`),
  createTenant:   (body: any) => api.post('/api/v2/admin/tenants', body),
  updateTenant:   (id: string, body: any) => api.patch(`/api/v2/admin/tenants/${id}`, body),
  suspendTenant:  (id: string, reason: string) =>
    api.post(`/api/v2/admin/tenants/${id}/suspend`, { reason }),
  reactivateTenant:(id: string) =>
    api.post(`/api/v2/admin/tenants/${id}/reactivate`),

  // Users
  users:          (p?: any) => api.get<any>('/api/v2/admin/users', p),
  user:           (hash: string) => api.get<any>(`/api/v2/admin/users/${hash}`),
  suspendUser:    (hash: string, reason: string) =>
    api.post(`/api/v2/admin/users/${hash}/suspend`, { reason }),
  forcePasswordReset:(hash: string) =>
    api.post(`/api/v2/admin/users/${hash}/force-password-reset`),

  // Team
  teamMembers:    (p?: any) => api.get<any>('/api/v2/team/members', p),
  inviteMember:   (body: any) => api.post('/api/v2/team/members', body),
  roles:          () => api.get<any>('/api/v2/team/roles'),
  assignRole:     (userId: string, body: any) =>
    api.post(`/api/v2/team/members/${userId}/roles`, body),
  revokeRole:     (userId: string, roleKey: string) =>
    api.delete(`/api/v2/team/members/${userId}/roles/${roleKey}`),
  jitRequests:    (p?: any) => api.get<any>('/api/v2/team/jit-requests', p),
  approveJit:     (id: string, body: any) =>
    api.post(`/api/v2/team/jit-requests/${id}/approve`, body),
  denyJit:        (id: string, body: any) =>
    api.post(`/api/v2/team/jit-requests/${id}/deny`, body),

  // Subscriptions & Billing
  subscriptions:  (p?: any) => api.get<any>('/api/v2/admin/subscriptions', p),
  revenue:        () => api.get<any>('/api/v2/admin/billing/revenue'),
  billingHistory: (tenantId: string) =>
    api.get<any>(`/api/v2/admin/billing/${tenantId}/history`),

  // Service health
  serviceHealth:  () => api.get<any>('/api/v2/admin/services/health'),

  // Incidents
  incidents:      (p?: any) => api.get<any>('/api/v2/admin/incidents', p),
  createIncident: (body: any) => api.post('/api/v2/admin/incidents', body),
  updateIncident: (id: string, body: any) =>
    api.patch(`/api/v2/admin/incidents/${id}`, body),

  // Security
  securityEvents: (p?: any) => api.get<any>('/api/v2/admin/security/events', p),
  activeSessions: (p?: any) => api.get<any>('/api/v2/admin/security/sessions', p),
  forceLogout:    (sessionId: string) =>
    api.delete(`/api/v2/admin/security/sessions/${sessionId}`),
  auditChain:     (tenantId: string) =>
    api.get<any>('/api/v2/admin/audit/verify', { tenant_id: tenantId }),
  auditLog:       (p?: any) => api.get<any>('/api/v2/admin/audit/log', p),
  certificates:   () => api.get<any>('/api/v2/admin/security/certificates'),
  watchlistHits:  (p?: any) => api.get<any>('/api/v2/admin/watchlist/hits', p),
  reviewQueue:    (p?: any) => api.get<any>('/api/v2/admin/review-queue', p),

  // Compliance
  complianceDashboard: () => api.get<any>('/api/v2/admin/compliance/dashboard'),
  consentRecords: (p?: any) => api.get<any>('/api/v2/admin/compliance/consent', p),
  legalHolds:     (p?: any) => api.get<any>('/api/v2/admin/compliance/legal-holds', p),
  createLegalHold:(body: any) => api.post('/api/v2/legal-hold', body),
  dataRetention:  (p?: any) => api.get<any>('/api/v2/admin/compliance/retention', p),
  evidenceVault:  (p?: any) => api.get<any>('/api/v2/admin/compliance/evidence', p),
  regulatorExport:(tenantId: string, type: string) =>
    api.post('/api/v2/admin/compliance/regulator-export', { tenant_id: tenantId, type }),

  // Feature flags
  flags:          () => api.get<any>('/api/v2/admin/flags'),
  updateFlag:     (key: string, body: any) =>
    api.patch(`/api/v2/admin/flags/${key}`, body),

  // Providers
  providers:      () => api.get<any>('/api/v2/admin/providers'),
  providerNodes:  (id: string) => api.get<any>(`/api/v2/admin/providers/${id}/nodes`),
  providerCost:   (id: string) => api.get<any>(`/api/v2/admin/providers/${id}/cost`),

  // Announcements
  announcements:  (p?: any) => api.get<any>('/api/v2/admin/announcements', p),
  createAnnouncement:(body: any) => api.post('/api/v2/admin/announcements', body),
  deleteAnnouncement:(id: string) => api.delete(`/api/v2/admin/announcements/${id}`),

  // Changelog
  changelog:      (p?: any) => api.get<any>('/api/v2/admin/changelog', p),
  addChangelog:   (body: any) => api.post('/api/v2/admin/changelog', body),

  // Scheduled jobs
  scheduledJobs:  () => api.get<any>('/api/v2/admin/scheduled-jobs'),
  toggleJob:      (id: string, enabled: boolean) =>
    api.patch(`/api/v2/admin/scheduled-jobs/${id}`, { enabled }),
  triggerJob:     (id: string) =>
    api.post(`/api/v2/admin/scheduled-jobs/${id}/trigger`),

  // Approvals
  approvals:      (p?: any) => api.get<any>('/api/v2/approvals', p),
  approveRequest: (id: string, body: any) =>
    api.post(`/api/v2/approvals/${id}/approve`, body),
  rejectRequest:  (id: string, body: any) =>
    api.post(`/api/v2/approvals/${id}/reject`, body),

  // Kafka
  kafkaTopics:    () => api.get<any>('/api/v2/admin/kafka/topics'),
  kafkaGroups:    () => api.get<any>('/api/v2/admin/kafka/groups'),

  // ERP
  erpConnections: (p?: any) => api.get<any>('/api/v2/admin/erp/connections', p),
  forceERPSync:   (id: string) => api.post(`/api/v2/erp/sync/${id}`),

  // Payments
  paymentDashboard:() => api.get<any>('/api/v2/admin/payments/dashboard'),
  payments:       (p?: any) => api.get<any>('/api/v2/admin/payments', p),

  // Markets
  marketsStatus:  () => api.get<any>('/api/v2/admin/markets/status'),

  // DocGen
  docgenQueue:    (p?: any) => api.get<any>('/api/v2/admin/docgen/queue', p),

  // Notifications
  notificationLog:(p?: any) => api.get<any>('/api/v2/admin/notifications/log', p),

  // Workflow rules
  workflowRules:  (p?: any) => api.get<any>('/api/v2/admin/workflow-rules', p),
  toggleWorkflow: (id: string, active: boolean) =>
    api.patch(`/api/v2/admin/workflow-rules/${id}`, { is_active: active }),

  // Models
  models:         () => api.get<any>('/api/v2/admin/models'),
  promoteModel:   (id: string) => api.post(`/api/v2/admin/models/${id}/promote`),
  archiveModel:   (id: string) => api.post(`/api/v2/admin/models/${id}/archive`),

  // Marketplace
  marketplaceItems:(p?: any) => api.get<any>('/api/v2/marketplace/items', p),
  activateItem:   (id: string, tenantId: string) =>
    api.post(`/api/v2/marketplace/items/${id}/activate`, { tenant_id: tenantId }),

  // Config & Kill switches
  config:         () => api.get<any>('/api/v2/admin/config'),
  updateConfig:   (key: string, value: string) =>
    api.patch(`/api/v2/admin/config/${key}`, { value }),
  killSwitches:   () => api.get<any>('/api/v2/admin/kill-switches'),
  toggleKillSwitch:(key: string, enabled: boolean) =>
    api.post('/api/v2/admin/kill-switch', { key, enabled }),

  // Database
  dbStatus:       () => api.get<any>('/api/v2/admin/database/status'),
  dbMigrations:   () => api.get<any>('/api/v2/admin/database/migrations'),
  dbSlowQueries:  () => api.get<any>('/api/v2/admin/database/slow-queries'),
};
