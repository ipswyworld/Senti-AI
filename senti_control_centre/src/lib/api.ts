// senti_control_centre/src/lib/api.ts
// (stale header fixed: this file was inherited from the pre-merge
// web/superadmin/ app; senti_control_centre is the real, current path.)

import { useAuthStore } from '../stores/authStore';
import { getRoleByKey } from './roles';

const BASE_URL = import.meta.env.VITE_API_URL || 'http://localhost:8000';

class ApiError extends Error {
  constructor(public status: number, message: string) {
    super(message);
    this.name = 'ApiError';
  }
}

// Wording for responses whose body carries no message (rate limiters and gateways often
// answer with an empty body), so staff never see a bare "Request failed" for these.
const STATUS_FALLBACKS: Record<number, string> = {
  401: 'Authentication failed - check your credentials',
  403: "You don't have permission to do that",
  409: 'That conflicts with the current state - refresh and try again',
  429: 'Too many requests - please wait a moment and try again',
};

// ── OFFLINE MOCK MODE FALLBACK ─────────────────────────────────
function getMockData<T>(method: string, path: string, body?: any, params?: any): T {
  const TEAM_KEY = 'senti_mock_team_members';
  const getTeam = () => {
    const data = localStorage.getItem(TEAM_KEY);
    if (data) return JSON.parse(data);
    const initial = [
      { user_id: 'mock-user-1', employee_id: 'SENTI-00001', work_email: 'njorojoe19@gmail.com', display_name: 'Joe Njoroge', roles: [{ role_key: 'superadmin', display_name: 'Super Administrator' }], status: 'active', mfa_enabled: true, last_login_at: new Date().toISOString() },
      { user_id: 'mock-user-2', employee_id: 'SENTI-00002', work_email: 's.miller@senti.ai', display_name: 'Sarah Miller', roles: [{ role_key: 'compliance_officer', display_name: 'Compliance Officer' }], status: 'active', mfa_enabled: false, last_login_at: null },
      { user_id: 'mock-user-3', employee_id: 'SENTI-00003', work_email: 'a.chen@senti.ai', display_name: 'Alex Chen', roles: [{ role_key: 'security_director', display_name: 'Security Director / CISO' }], status: 'active', mfa_enabled: true, last_login_at: null }
    ];
    localStorage.setItem(TEAM_KEY, JSON.stringify(initial));
    return initial;
  };
  const saveTeam = (list: any[]) => localStorage.setItem(TEAM_KEY, JSON.stringify(list));

  const USERS_KEY = 'senti_mock_platform_users';
  const getUsers = () => {
    const data = localStorage.getItem(USERS_KEY);
    if (data) return JSON.parse(data);
    const initial = [
      { display_name: 'Alice Mwenya', email: 'alice@acme.com', tenant_name: 'Acme Corp', tier: 'business', status: 'active', mfa_enabled: true, last_login_at: '2026-06-25T14:00:00Z', api_calls_today: 1420, consent_given: true, hashed_profile: 'user-1' },
      { display_name: 'Bob Ochieng', email: 'bob@standard.co.ke', tenant_name: 'Standard Bank', tier: 'institutional', status: 'active', mfa_enabled: true, last_login_at: '2026-06-26T08:30:00Z', api_calls_today: 8900, consent_given: true, hashed_profile: 'user-2' },
      { display_name: 'Charlie Mwangi', email: 'charlie@gmail.com', tenant_name: 'Personal Space', tier: 'personal', status: 'suspended', mfa_enabled: false, last_login_at: '2026-06-20T12:00:00Z', api_calls_today: 0, consent_given: false, hashed_profile: 'user-3' }
    ];
    localStorage.setItem(USERS_KEY, JSON.stringify(initial));
    return initial;
  };

  const cleanPath = path.split('?')[0];

  // Auth login mock
  if (cleanPath === '/api/v2/auth/login' && method === 'POST') {
    const loginEmail = body?.email || 'admin@senti.ai';
    const loginPassword = body?.password || '';

    // Check if user is in senti_mock_credentials (invited users who set password)
    const credentialsRaw = localStorage.getItem('senti_mock_credentials');
    const credentials = credentialsRaw ? JSON.parse(credentialsRaw) : [];
    const matchedUser = credentials.find(
      (c: any) => c.email.toLowerCase() === loginEmail.toLowerCase() && c.password === loginPassword
    );

    if (matchedUser) {
      return {
        access_token: `mock-jwt-token-for-${matchedUser.email}`,
        user: {
          user_id: matchedUser.user_id || `mock-${matchedUser.role}-${Date.now()}`,
          employee_id: matchedUser.employee_id || 'SENTI-00100',
          work_email: matchedUser.email,
          display_name: matchedUser.display_name,
          role: matchedUser.role,
          roles: [matchedUser.role],
          mfa_enabled: false,
          mfa_required: false,
          last_login_at: new Date().toISOString()
        }
      } as any;
    }

    // Default admin fallback
    return {
      access_token: 'mock-jwt-token-for-dev-use',
      user: {
        user_id: 'mock-admin',
        employee_id: 'SENTI-00001',
        work_email: loginEmail,
        display_name: loginEmail.split('@')[0].replace(/[._]/g, ' ').replace(/\b\w/g, (c: string) => c.toUpperCase()),
        role: 'superadmin',
        roles: ['superadmin'],
        mfa_enabled: false,
        mfa_required: false,
        last_login_at: new Date().toISOString()
      }
    } as any;
  }

  // Auth me mock
  if (cleanPath === '/api/v2/auth/me' && method === 'GET') {
    // Check current logged in user from local storage token
    const token = useAuthStore.getState().token;
    if (token && token.startsWith('mock-jwt-token-for-')) {
      const email = token.replace('mock-jwt-token-for-', '');
      const credentialsRaw = localStorage.getItem('senti_mock_credentials');
      const credentials = credentialsRaw ? JSON.parse(credentialsRaw) : [];
      const matchedUser = credentials.find((c: any) => c.email.toLowerCase() === email.toLowerCase());
      if (matchedUser) {
        return {
          user_id: matchedUser.user_id || `mock-${matchedUser.role}-${Date.now()}`,
          employee_id: matchedUser.employee_id || 'SENTI-00100',
          work_email: matchedUser.email,
          display_name: matchedUser.display_name,
          role: matchedUser.role,
          roles: [matchedUser.role],
          mfa_enabled: false,
          last_login_at: new Date().toISOString()
        } as any;
      }
    }

    return {
      user_id: 'mock-admin',
      employee_id: 'SENTI-00001',
      work_email: 'admin@senti.ai',
      display_name: 'Joe Njoroge',
      role: 'superadmin',
      roles: ['superadmin'],
      mfa_enabled: false,
      last_login_at: new Date().toISOString()
    } as any;
  }

  if (cleanPath === '/api/v2/team/members') {
    if (method === 'GET') {
      const list = getTeam();
      return { members: list, total: list.length } as any;
    }
    if (method === 'POST') {
      const list = getTeam();
      const user_id = 'mock-user-' + Math.random().toString(36).substring(2, 11);
      const emp_id = 'SENTI-' + String(list.length + 1).padStart(5, '0');
      const email = body.work_email || body.email || 'unknown@senti.ai';
      const firstName = body.first_name || email.split('@')[0];
      const lastName = body.last_name || '';
      
      const roleKeys = body.role_keys || [body.role || 'superadmin'];
      const rolesMapped = roleKeys.map((k: string) => {
        const roleDef = getRoleByKey(k);
        return {
          role_key: k,
          display_name: roleDef ? roleDef.name : k
        };
      });

      const newMember = {
        user_id,
        employee_id: emp_id,
        work_email: email,
        display_name: `${firstName} ${lastName}`.trim(),
        roles: rolesMapped,
        status: 'pending', // Pending setting password
        mfa_enabled: false,
        last_login_at: null
      };

      list.push(newMember);
      saveTeam(list);

      // Save invitation link in mock database
      const inviteToken = `token-${Math.random().toString(36).substring(2, 15)}`;
      const invitationsRaw = localStorage.getItem('senti_mock_invitations');
      const invitations = invitationsRaw ? JSON.parse(invitationsRaw) : [];
      invitations.push({
        token: inviteToken,
        email: email,
        role: roleKeys[0],
        display_name: newMember.display_name,
        employee_id: emp_id,
        user_id: user_id,
        status: 'pending',
        created_at: new Date().toISOString()
      });
      localStorage.setItem('senti_mock_invitations', JSON.stringify(invitations));

      // Trigger a visual notification with invite link so user can test it!
      import('../stores/notificationStore').then(({ useNotificationStore }) => {
        useNotificationStore.getState().add({
          type: 'success',
          title: `Invite Sent for ${newMember.display_name}`,
          message: `Testing Link: /set-password/${inviteToken}`
        });
      }).catch(err => console.error(err));

      return newMember as any;
    }
  }

  if (cleanPath.startsWith('/api/v2/team/members/') && cleanPath.endsWith('/roles')) {
    const list = getTeam();
    const parts = cleanPath.split('/');
    const userId = parts[5];
    const member = list.find((m: any) => m.user_id === userId);
    if (member) {
      const rKey = body.role_key || body.role;
      const exists = member.roles.some((r: any) => r.role_key === rKey);
      if (!exists) {
        member.roles.push({
          role_key: rKey,
          display_name: rKey === 'superadmin' ? 'Super Administrator' : rKey === 'compliance_officer' ? 'Compliance Officer' : 'Security Operations'
        });
        saveTeam(list);
      }
      return { success: true } as any;
    }
  }

  if (cleanPath.startsWith('/api/v2/team/members/') && cleanPath.includes('/roles/')) {
    const list = getTeam();
    const parts = cleanPath.split('/');
    const userId = parts[5];
    const roleKey = parts[7];
    const member = list.find((m: any) => m.user_id === userId);
    if (member) {
      member.roles = member.roles.filter((r: any) => r.role_key !== roleKey);
      saveTeam(list);
      return { success: true } as any;
    }
  }

  if (cleanPath === '/api/v2/team/roles') {
    return [
      { key: 'superadmin', name: 'Super Administrator', description: 'Complete access to all platform resources' },
      { key: 'compliance_officer', name: 'Compliance Officer', description: 'Access to evidence, watchlists, and regulatory exports' },
      { key: 'secops', name: 'Security Operations', description: 'Manage firewall rules, access tokens, and PKI certs' }
    ] as any;
  }

  if (cleanPath === '/api/v2/admin/dashboard') {
    return {
      overall_score: 96,
      services: [
        { name: 'auth-service', port: 8001, healthy: true, latency_ms: 14, error_rate: 0.1, uptime_pct: 99.95, latency_p95: 14 },
        { name: 'gateway', port: 8000, healthy: true, latency_ms: 8, error_rate: 0.0, uptime_pct: 100.0, latency_p95: 8 },
        { name: 'ingestion-api', port: 8002, healthy: true, latency_ms: 22, error_rate: 0.05, uptime_pct: 99.98, latency_p95: 22 },
        { name: 'compliance-engine', port: 8003, healthy: true, latency_ms: 45, error_rate: 0.2, uptime_pct: 99.9, latency_p95: 45 }
      ],
      incidents: [
        { incident_id: '1', title: 'Kafka partition lag alert on senti.analytics.events', severity: 'P2', status: 'open', created_at: new Date().toISOString() },
        { incident_id: '2', title: 'Database slow query warning on replica-3', severity: 'P3', status: 'acknowledged', created_at: new Date().toISOString() }
      ],
      kafka: { lag: 452, throughput_msg_sec: 8450 },
      mrr_growth: 12.4,
      churn_rate: 1.2,
      total_revenue: 13500000,
      active_incidents: 2,
      active_users: 1420
    } as any;
  }

  if (cleanPath === '/api/v2/admin/users') {
    const list = getUsers();
    return { users: list, total: list.length, stats: { active: 2, mfa_enabled: 2, sessions_active: 3 } } as any;
  }

  if (cleanPath === '/api/v2/admin/tenants') {
    return [
      { tenant_id: '1', name: 'Acme Corp', tier: 'business', status: 'active', user_count: 12, mrr_kes: 150000, api_calls_today: 45120, storage_mb: 420 },
      { tenant_id: '2', name: 'Standard Bank', tier: 'institutional', status: 'active', user_count: 84, mrr_kes: 1200000, api_calls_today: 894500, storage_mb: 8450 },
      { tenant_id: '3', name: 'Dev Co', tier: 'trial', status: 'trial', user_count: 2, mrr_kes: 0, api_calls_today: 120, storage_mb: 15 }
    ] as any;
  }

  return [] as any;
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

  try {
    const headers: Record<string, string> = {
      'Content-Type': 'application/json',
    };
    if (token) headers['Authorization'] = `Bearer ${token}`;

    const resp = await fetch(url.toString(), {
      method,
      headers,
      body: body ? JSON.stringify(body) : undefined,
    });

    // A 401 only means "session expired" when we actually SENT a session. Without this
    // guard a wrong password on the staff login form (no token yet) triggered logout(),
    // which hard-navigates to /login: the page reloaded and the error was never shown.
    if (resp.status === 401 && token) {
      useAuthStore.getState().logout();
      throw new ApiError(401, 'Session expired');
    }

    if (!resp.ok) {
      const err = await resp.json().catch(() => ({}));
      const raw = err?.error ?? err?.message;
      const fromBody = typeof raw === 'string' ? raw : raw?.message;
      throw new ApiError(resp.status, fromBody || STATUS_FALLBACKS[resp.status] || resp.statusText || 'Request failed');
    }

    if (resp.status === 204) return undefined as T;
    return resp.json();
  } catch (e) {
    // A real, already-classified error from a reachable backend (401 logout,
    // non-2xx response) must never be masked by mock data - re-throw it so
    // callers see the actual failure instead of a silently-fabricated
    // "success" response.
    if (e instanceof ApiError) throw e;

    // Only a genuine network-level failure (backend unreachable) reaches
    // here. Mock fallback is dev-only and opt-in - AUDIT FIX: this used to
    // fall back to mock data unconditionally, in every build, for every
    // error including real backend errors, which meant a production outage
    // or bug would silently render as a working app with fabricated data
    // instead of a visible failure. Now it requires both DEV mode and an
    // explicit opt-in flag, and always logs loudly when it does trigger.
    const mockFallbackEnabled =
      import.meta.env.DEV && import.meta.env.VITE_ENABLE_MOCK_FALLBACK === 'true';

    if (!mockFallbackEnabled) {
      console.error(`API request failed: ${method} ${path}`, e);
      throw e instanceof Error ? e : new ApiError(0, 'Network request failed');
    }

    console.warn(
      `[MOCK DATA] Backend unreachable for ${method} ${path} - serving fabricated ` +
      `local data because VITE_ENABLE_MOCK_FALLBACK=true in a dev build. ` +
      `This never happens in production.`
    );
    return getMockData<T>(method, path, body, params);
  }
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

// Phase 2 (infra roadmap): real Product/Usage/Feature/Tenant Analytics - previously MISSING
// entirely (no trackEvent()-style call existed in any frontend). Fire-and-forget by design
// (analytics must never block or fail the caller's real action) - errors are swallowed, not
// surfaced to the user. See core/api/src/api/handlers/analytics.rs::track for the real
// backend (publishes onto the same Kafka event bus + audit-sink pipeline every other real
// event type already uses).
export function track(event: string, properties: Record<string, any> = {}) {
  api.post('/api/v2/analytics/track', { event, app: 'control_centre', properties }).catch(() => {});
}

// ── AUTH ─────────────────────────────────────────────────────
//
// Real fix: `login` previously posted {email, password} to
// /api/v2/auth/login, whose only handler (personal phone-login) can't
// authenticate staff at all - Login.tsx's role check on the response
// was always false, and it silently fell through to a client-only mock
// auth bypass with no dev-only gate, in every build. Now calls the real
// staff auth endpoints (core/api/src/auth/staff.rs).
export const authApi = {
  login: (email: string, password: string) =>
    api.post<{ token: string; staff_id: string; display_name: string; role: string; expires_in: number }>(
      '/api/v2/auth/staff/login', { email, password }
    ),
  registerFirstStaffAccount: (email: string, password: string, display_name: string) =>
    api.post<{ staff_id: string; role: string }>(
      '/api/v2/auth/staff/register', { email, password, display_name, role: 'superadmin' }
    ),
  me:             () => api.get<any>('/api/v2/auth/me'),
  logout:         () => api.post('/api/v2/auth/logout'),
};

// ── ADMIN ─────────────────────────────────────────────────────
export interface StaffTeam {
  team_id: string;
  name: string;
  department: string | null;
  is_active: boolean;
  lead_name: string | null;
  member_count: number;
}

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
  teams:          () => api.get<{ teams: StaffTeam[] }>('/api/v2/team/teams'),
  createTeam:     (body: { name: string; department?: string }) => api.post('/api/v2/team/teams', body),
  setMemberTeam:  (userId: string, teamId: string | null) =>
    api.put(`/api/v2/team/members/${userId}/team`, { team_id: teamId }),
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
  // Real route is /api/v2/admin/review (routes.rs:230) - list_review_queue,
  // an AI response quality review queue (query/response pairs flagged for
  // human review, optionally fed into training data), not a KYC/PEP case
  // queue. '/review-queue' (the old path here) 404s against the real
  // backend, so this page never loaded real data before this fix.
  reviewQueue:    (p?: any) => api.get<any>('/api/v2/admin/review', p),
  claimReview:    (reviewId: string) => api.post<any>(`/api/v2/admin/review/${reviewId}/claim`),
  resolveReview:  (reviewId: string, action: 'approve' | 'reject' | 'escalate', reviewerNotes?: string) =>
    api.post<any>(`/api/v2/admin/review/${reviewId}/resolve`, { action, reviewer_notes: reviewerNotes }),

  // Company Memory (core/api/src/company_memory.rs) - decisions and
  // knowledge-hub articles linked into the org knowledge graph
  // (kg_entities, entity_type IN ('decision','knowledge_article')).
  companyMemory:       () => api.get<any>('/api/v2/company-memory'),
  linkDecision:        (decisionId: string) => api.post<any>(`/api/v2/company-memory/decisions/${decisionId}/link`),
  linkKnowledgeArticle:(articleId: string) => api.post<any>(`/api/v2/company-memory/articles/${articleId}/link`),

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
  // Phase 2 (infra roadmap): real AI Cost Tracker - see admin.rs::ai_cost's own header.
  aiCost:         () => api.get<any>('/api/v2/admin/ai-cost'),

  // Announcements
  announcements:  () => api.get<{ announcements: any[] }>('/api/v2/admin/announcements').then(r => r.announcements),
  createAnnouncement:(a: { title: string; body: string; announcement_type: string; target_roles: string[] }) =>
    api.post('/api/v2/admin/announcements', a),
  deleteAnnouncement:(id: string) => api.delete(`/api/v2/admin/announcements/${id}`),

  // Changelog
  changelog:      () => api.get<{ changelog: any[] }>('/api/v2/admin/changelog').then(r => r.changelog),
  addChangelog:   (c: { version: string; title: string; change_type: string; affected_areas: string[] }) =>
    api.post('/api/v2/admin/changelog', c),

  // Command centre (core/api/src/platform_ops.rs, trust/mod.rs)
  connectors:      () => api.get<any>('/api/v2/admin/connectors'),
  saveConnector:   (c: any) => api.post('/api/v2/admin/connectors', c),
  syncConnector:   (key: string) => api.post<any>(`/api/v2/admin/connectors/${encodeURIComponent(key)}/sync`),
  deleteConnector: (key: string) => api.delete(`/api/v2/admin/connectors/${encodeURIComponent(key)}`),
  clientErrors:    () => api.get<any>('/api/v2/admin/client-errors'),
  ciRuns:          () => api.get<any>('/api/v2/admin/ci-runs'),
  roadmap:         () => api.get<any>('/api/v2/admin/roadmap'),
  addRoadmapItem:  (i: any) => api.post('/api/v2/admin/roadmap', i),
  updateRoadmapItem: (id: string, i: any) => api.patch(`/api/v2/admin/roadmap/${id}`, i),
  supportTickets:  () => api.get<any>('/api/v2/admin/support/tickets'),
  updateTicket:    (id: string, t: any) => api.patch(`/api/v2/admin/support/tickets/${id}`, t),
  dataQuality:     () => api.get<any>('/api/v2/admin/data-quality'),
  aiQuality:       () => api.get<any>('/api/v2/admin/ai-quality'),
  financialIntelligence: () => api.get<any>('/api/v2/admin/financial-intelligence'),
  trustAccounts:   (maxScore: number) => api.get<any>('/api/v2/admin/trust/accounts', { max_score: maxScore }),
  trustAccount:    (user: string) => api.get<any>(`/api/v2/admin/trust/accounts/${encodeURIComponent(user)}`),
  adjustTrust:     (user: string, delta: number, reason: string) =>
    api.post(`/api/v2/admin/trust/accounts/${encodeURIComponent(user)}/adjust`, { delta, reason }),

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
  // #223: real maker-checker submission — core/api/src/api/handlers/
  // approvals.rs::submit_approval, same table/endpoint Approvals.tsx
  // already lists/decides from. `tenant_id` is a required NOT NULL
  // column on approval_requests even though staff-initiated actions
  // (user suspension, role assignment) aren't tenant-scoped - 'platform'
  // is used as the sentinel value for these, consistent with this
  // codebase's existing "no real tenant applies" convention elsewhere.
  submitApproval: (body: { operation_type: string; operation_data: any; requested_by: string; source_id?: string; tenant_id?: string }) =>
    api.post<{ request_id: string; status: string; expires_at: string }>('/api/v2/approvals', { tenant_id: 'platform', ...body }),

  // Kafka
  kafkaTopics:    () => api.get<any>('/api/v2/admin/kafka/topics'),
  kafkaGroups:    () => api.get<any>('/api/v2/admin/kafka/groups'),

  // ERP
  erpConnections: (p?: any) => api.get<any>('/api/v2/admin/erp/connections', p),
  forceERPSync:   (id: string) => api.post(`/api/v2/erp/sync/${id}`),

  // Payments
  paymentDashboard:() => api.get<any>('/api/v2/admin/payments/dashboard'),
  payments:       (p?: any) => api.get<any>('/api/v2/admin/payments', p),

  // Branches (task #211 — real branch-scoped RBAC + rollup reporting)
  branchRollup:   () => api.get<any>('/api/v2/admin/branches/rollup'),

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

  // Marketplace catalog management (task: real staff CRUD, was calling a
  // route that was never registered - /api/v2/marketplace/items 404'd on
  // every real request, which is why this page always fell through to a
  // hardcoded fake list before this fix)
  marketplaceItems:     () => api.get<any>('/api/v2/admin/marketplace/items'),
  createMarketplaceItem:(body: any) => api.post<any>('/api/v2/admin/marketplace/items', body),
  updateMarketplaceItem:(id: string, body: any) => api.patch<any>(`/api/v2/admin/marketplace/items/${id}`, body),
  setMarketplaceItemVisibility:(id: string, isActive: boolean) =>
    api.patch<any>(`/api/v2/admin/marketplace/items/${id}/visibility`, { is_active: isActive }),
  deleteMarketplaceItem:(id: string) => api.delete<any>(`/api/v2/admin/marketplace/items/${id}`),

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

  // Staff sessions & passkeys (#222) — core/api/src/auth/staff.rs,
  // registered under /api/v2/admin/* so require_staff_middleware gates
  // them automatically. Mirrors apps/web/personal's me.rs session/passkey
  // pattern, scoped to staff_sessions/staff_passkey_credentials instead.
  staffSessions:        () => api.get<any>('/api/v2/admin/staff/sessions'),
  revokeStaffSession:   (sessionId: string) => api.delete(`/api/v2/admin/staff/sessions/${sessionId}`),
  staffPasskeys:        () => api.get<any>('/api/v2/admin/staff/passkeys'),
  deleteStaffPasskey:   (createdAtIso: string) => api.delete(`/api/v2/admin/staff/passkeys/${createdAtIso}`),
  staffPasskeyRegisterStart:    () => api.post<any>('/api/v2/admin/staff/passkeys/register/start'),
  staffPasskeyRegisterComplete: (regData: any, deviceName?: string) =>
    api.post<any>('/api/v2/admin/staff/passkeys/register/complete', { reg_data: regData, device_name: deviceName }),
};
