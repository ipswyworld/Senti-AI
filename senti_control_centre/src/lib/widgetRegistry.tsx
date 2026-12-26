// senti_control_centre/src/lib/widgetRegistry.tsx
//
// Task #220/#221 — role-adaptive dashboard widget registry.
//
// DESIGN NOTE (read before editing):
// Senti Control Centre already has a *backend-driven* adaptive-workspace
// mechanism: GET /api/v2/workspace/compose (core/api/src/api/workspace.rs)
// resolves a staff member's `team_role_assignments` -> `platform_roles`
// -> `workspace_templates` (with inheritance) into a `components` array
// and a `nav_sections` array, and both Dashboard.tsx and
// WorkstationLayout.tsx already consume it fully (see the `components`/
// `navSections` variables in those files). That system is real, live,
// and already does per-role dashboard composition + nav collapse for
// any staff member who has a `team_role_assignments` row.
//
// This registry does NOT replace that. It exists for the case the DB
// template system doesn't cover today: a staff member with a role but
// with *no* resolved workspace_templates rows (e.g. their role_key has
// no `team_role_assignments` entry yet, or every template layer they
// inherit from is empty) — Dashboard.tsx's `hasOperationalWidgets`
// check already special-cases this and rendered a generic, contentless
// "Workstation Environment Ready" placeholder. This registry replaces
// that placeholder with real, role-appropriate widgets derived
// statically from `roles.ts`'s `category` field, which every role has
// unconditionally, no DB template row required.
//
// Reused, not reinvented: `category` is the same 9-value taxonomy
// already seeded 1:1 into the `platform_roles.category` DB column (see
// migrations/20250101000020_senti_control_center.sql) that the backend
// system above already uses — this frontend fallback and the backend
// primary system are two views onto the same taxonomy, not a competing
// one.
//
// Every widget below is a thin presentational wrapper around data
// Dashboard.tsx already fetches via useQuery (adminApi.systemHealth,
// adminApi.revenue, adminApi.incidents, adminApi.securityEvents,
// adminApi.nodes, adminApi.dashboard) or the real GET /api/v2/my-day
// endpoint (core/api/src/api/my_day.rs) — no widget fabricates a
// number; every value traces to a real query result, and every widget
// renders an honest "connecting..." / empty state when its source has
// no data yet (mirroring the existing renderXWidget helpers in
// Dashboard.tsx).

import type { ReactNode, CSSProperties } from 'react';
import { Badge } from '../components/common/DataTable';

export interface WidgetContext {
  health?:  any;   // adminApi.systemHealth()
  revenue?: any;   // adminApi.revenue()
  incidents?: any; // adminApi.incidents({status:'open'})
  events?:  any;   // adminApi.securityEvents()
  nodes?:   any;   // adminApi.nodes()
  dash?:    any;   // adminApi.dashboard()
  myDay?:   any;   // GET /api/v2/my-day
  invites?: any[]; // local onboarding-invite records (see Dashboard.tsx)
  reviewQueue?: any[]; // adminApi.reviewQueue({status:'pending'}) — GET /api/v2/admin/review, list_review_queue (enterprise/review_queue.rs)
  auditLog?: any;      // adminApi.auditLog({limit}) — GET /api/v2/admin/audit/log, list_audit_chain_log (admin.rs)
  navigate: (path: string) => void;
}

export interface WidgetDef {
  id:    string;
  title: string;
  render: (ctx: WidgetContext) => ReactNode;
}

const cardStyle: CSSProperties = { }; // widgets use the shared ".card" class from WorkstationLayout's STYLE

const headerStyle: CSSProperties = {
  fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12,
  display: 'flex', justifyContent: 'space-between', alignItems: 'center',
};

const linkStyle: CSSProperties = { fontSize: 10, color: 'var(--accent-blue-text)', cursor: 'pointer' };

function MetricRow({ label, value, color }: { label: string; value: ReactNode; color?: string }) {
  return (
    <div style={{ display: 'flex', justifyContent: 'space-between', padding: '7px 0', borderBottom: '1px solid var(--border-color)' }}>
      <span style={{ fontSize: 11, color: 'var(--text-muted)' }}>{label}</span>
      <span style={{ fontFamily: 'monospace', fontSize: 12, fontWeight: 600, color: color || 'var(--text-primary)' }}>{value}</span>
    </div>
  );
}

function EmptyNote({ children }: { children: ReactNode }) {
  return <div style={{ color: 'var(--text-muted)', fontSize: 11, textAlign: 'center', padding: '12px 0' }}>{children}</div>;
}

// ── Widget: service health (reuses adminApi.systemHealth().services — same source as Dashboard.tsx's renderServiceHealthWidget) ──
const ServiceHealthWidget: WidgetDef = {
  id: 'service_health_summary',
  title: 'Service Health',
  render: ({ health, navigate }) => (
    <div className="card" style={cardStyle}>
      <div style={headerStyle}>
        Service Health
        <span style={linkStyle} onClick={() => navigate('/infrastructure/health')}>View all →</span>
      </div>
      {(health?.services || []).slice(0, 6).map((svc: any) => (
        <div key={svc.name} style={{ display: 'flex', justifyContent: 'space-between', padding: '6px 0', borderBottom: '1px solid var(--border-color)' }}>
          <span style={{ fontFamily: 'monospace', fontSize: 10, color: 'var(--text-secondary)' }}>{svc.name}</span>
          <Badge variant={svc.status}>{svc.status}</Badge>
        </div>
      ))}
      {!health?.services?.length && <EmptyNote>Connecting to health API...</EmptyNote>}
    </div>
  ),
};

// ── Widget: incidents (reuses adminApi.incidents() — same source as renderOpenIncidentsWidget) ──
const IncidentsWidget: WidgetDef = {
  id: 'incidents_summary',
  title: 'Open Incidents',
  render: ({ incidents, navigate }) => {
    const list = incidents?.incidents || [];
    return (
      <div className="card" style={cardStyle}>
        <div style={headerStyle}>
          Open Incidents
          <span style={linkStyle} onClick={() => navigate('/operations/incidents')}>Manage →</span>
        </div>
        {list.slice(0, 5).map((inc: any) => (
          <div key={inc.incident_id} style={{ display: 'flex', gap: 10, padding: '6px 0', borderBottom: '1px solid var(--border-color)' }}>
            <Badge variant={inc.severity}>{inc.severity}</Badge>
            <span style={{ fontSize: 11, color: 'var(--text-primary)', flex: 1, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{inc.title}</span>
          </div>
        ))}
        {!list.length && <EmptyNote>No open incidents</EmptyNote>}
      </div>
    );
  },
};

// ── Widget: security events (reuses adminApi.securityEvents() — same source as renderSecurityEventsWidget) ──
const SecurityEventsWidget: WidgetDef = {
  id: 'security_events_summary',
  title: 'Recent Security Events',
  render: ({ events, navigate }) => {
    const list = events?.events || [];
    return (
      <div className="card" style={cardStyle}>
        <div style={headerStyle}>
          Recent Security Events
          <span style={linkStyle} onClick={() => navigate('/security/events')}>View all →</span>
        </div>
        {list.slice(0, 5).map((evt: any) => (
          <div key={evt.event_id} style={{ display: 'flex', gap: 10, padding: '6px 0', borderBottom: '1px solid var(--border-color)' }}>
            <Badge variant={evt.severity}>{evt.severity}</Badge>
            <span style={{ fontSize: 11, color: 'var(--text-primary)', flex: 1, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{evt.event_type?.replace(/_/g, ' ')}</span>
          </div>
        ))}
        {!list.length && <EmptyNote>No recent events</EmptyNote>}
      </div>
    );
  },
};

// ── Widget: revenue (reuses adminApi.revenue() — same source as renderRevenueSummaryWidget) ──
const RevenueWidget: WidgetDef = {
  id: 'revenue_summary',
  title: 'Revenue Summary',
  render: ({ revenue, navigate }) => {
    const r = revenue || {};
    return (
      <div className="card" style={cardStyle}>
        <div style={headerStyle}>
          Revenue Summary
          <span style={linkStyle} onClick={() => navigate('/analytics/revenue')}>View →</span>
        </div>
        <MetricRow label="MRR" value={r.mrr_kes != null ? `KES ${Number(r.mrr_kes).toLocaleString()}` : '—'} color="var(--accent-green-text)" />
        <MetricRow label="ARR" value={r.arr_kes != null ? `KES ${Number(r.arr_kes).toLocaleString()}` : '—'} />
        <MetricRow label="Churn Rate" value={r.churn_rate_pct != null ? `${Number(r.churn_rate_pct).toFixed(1)}%` : '—'} color={r.churn_rate_pct > 5 ? 'var(--accent-red-text)' : undefined} />
      </div>
    );
  },
};

// ── Widget: Kafka consumer lag (reuses adminApi.systemHealth().kafka_lag — same source as renderKafkaLagWidget) ──
const KafkaLagWidget: WidgetDef = {
  id: 'kafka_lag_summary',
  title: 'Kafka Consumer Lag',
  render: ({ health, navigate }) => {
    const entries = Object.entries(health?.kafka_lag || {});
    return (
      <div className="card" style={cardStyle}>
        <div style={headerStyle}>
          Kafka Consumer Lag
          <span style={linkStyle} onClick={() => navigate('/infrastructure/kafka')}>View →</span>
        </div>
        {entries.slice(0, 5).map(([topic, lag]: any) => (
          <MetricRow key={topic} label={topic} value={Number(lag).toLocaleString()}
            color={lag > 1000 ? 'var(--accent-red-text)' : lag > 100 ? 'var(--accent-amber-text)' : 'var(--accent-green-text)'} />
        ))}
        {!entries.length && <EmptyNote>Connecting to Kafka metrics...</EmptyNote>}
      </div>
    );
  },
};

// ── Widget: node fleet + API usage (reuses adminApi.nodes() + adminApi.dashboard() — same sources as Dashboard.tsx's KPI row) ──
const NodesUsageWidget: WidgetDef = {
  id: 'nodes_usage_summary',
  title: 'Fleet & Usage',
  render: ({ nodes, dash, navigate }) => {
    const list = nodes?.nodes || [];
    const online = list.filter((n: any) => n.online).length;
    return (
      <div className="card" style={cardStyle}>
        <div style={headerStyle}>
          Fleet & Usage
          <span style={linkStyle} onClick={() => navigate('/infrastructure/nodes')}>View →</span>
        </div>
        <MetricRow label="Nodes Online" value={`${online}/${list.length}`} color={online < list.length ? 'var(--accent-amber-text)' : 'var(--accent-green-text)'} />
        <MetricRow label="API Calls (24h)" value={dash?.api_calls_24h != null ? Number(dash.api_calls_24h).toLocaleString() : '—'} />
      </div>
    );
  },
};

// ── Widget: My Day priorities (reuses GET /api/v2/my-day — the real "My Day" endpoint, my_day.rs) ──
const MyDayPrioritiesWidget: WidgetDef = {
  id: 'my_day_priorities',
  title: "Today's Priorities",
  render: ({ myDay, navigate }) => {
    const priorities = myDay?.priorities || [];
    return (
      <div className="card" style={cardStyle}>
        <div style={headerStyle}>
          Today's Priorities
          <span style={linkStyle} onClick={() => navigate('/')}>My Day →</span>
        </div>
        {priorities.slice(0, 5).map((p: any, i: number) => (
          <div key={i} style={{ display: 'flex', justifyContent: 'space-between', padding: '7px 0', borderBottom: '1px solid var(--border-color)' }}>
            <span style={{ fontSize: 11, color: 'var(--text-primary)' }}>{p.title}</span>
            <span style={{ fontSize: 9, fontWeight: 700, color: p.priority === 'urgent' ? 'var(--accent-red-text)' : p.priority === 'high' ? 'var(--accent-amber-text)' : 'var(--text-muted)' }}>{p.priority}</span>
          </div>
        ))}
        {!priorities.length && <EmptyNote>No open priority tasks</EmptyNote>}
      </div>
    );
  },
};

// ── Widget: My Day approvals + announcements (reuses GET /api/v2/my-day's approvals/unread_announcements/overdue fields) ──
const MyDayApprovalsWidget: WidgetDef = {
  id: 'my_day_approvals',
  title: 'Approvals & Announcements',
  render: ({ myDay, navigate }) => (
    <div className="card" style={cardStyle}>
      <div style={headerStyle}>
        Approvals & Announcements
        <span style={linkStyle} onClick={() => navigate('/platform/approvals')}>Review →</span>
      </div>
      <MetricRow label="Pending Approvals" value={myDay?.approvals ?? 0} color={myDay?.approvals > 0 ? 'var(--accent-amber-text)' : undefined} />
      <MetricRow label="Overdue Tasks" value={myDay?.overdue ?? 0} color={myDay?.overdue > 0 ? 'var(--accent-red-text)' : 'var(--accent-green-text)'} />
      <MetricRow label="Unread Announcements" value={myDay?.unread_announcements ?? 0} />
    </div>
  ),
};

// ── Widget: onboarding invites (reuses the real local invite records already read by Dashboard.tsx's renderOnboardingInvitesWidget) ──
const TeamInvitesWidget: WidgetDef = {
  id: 'team_invites_summary',
  title: 'Onboarding Invitations',
  render: ({ invites, navigate }) => {
    const list = invites || [];
    return (
      <div className="card" style={cardStyle}>
        <div style={headerStyle}>
          Onboarding Invitations
          <span style={linkStyle} onClick={() => navigate('/operations/team')}>Team →</span>
        </div>
        {list.slice(0, 5).map((inv: any) => (
          <div key={inv.token} style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', padding: '6px 0', borderBottom: '1px solid var(--border-color)' }}>
            <span style={{ fontSize: 11, color: 'var(--text-primary)' }}>{inv.display_name}</span>
            <Badge variant={inv.status === 'completed' ? 'success' : 'warning'}>{inv.status === 'completed' ? 'Active' : 'Pending'}</Badge>
          </div>
        ))}
        {!list.length && <EmptyNote>No recent staff invitations</EmptyNote>}
      </div>
    );
  },
};

// ── Widget: review queue depth (reuses adminApi.reviewQueue({status:'pending'}) — GET /api/v2/admin/review, list_review_queue) ──
const ReviewQueueDepthWidget: WidgetDef = {
  id: 'review_queue_depth',
  title: 'Review Queue Depth',
  render: ({ reviewQueue, navigate }) => {
    const list = reviewQueue || [];
    const critical = list.filter((r: any) => r.priority === 'critical').length;
    return (
      <div className="card" style={cardStyle}>
        <div style={headerStyle}>
          Review Queue Depth
          <span style={linkStyle} onClick={() => navigate('/security/review-queue')}>Review →</span>
        </div>
        <MetricRow label="Pending Items" value={list.length} color={list.length > 0 ? 'var(--accent-amber-text)' : 'var(--accent-green-text)'} />
        <MetricRow label="Critical Priority" value={critical} color={critical > 0 ? 'var(--accent-red-text)' : undefined} />
        {!list.length && <EmptyNote>Queue is clear</EmptyNote>}
      </div>
    );
  },
};

// ── Widget: recent audit activity (reuses adminApi.auditLog({limit}) — GET /api/v2/admin/audit/log, list_audit_chain_log) ──
const AuditActivityWidget: WidgetDef = {
  id: 'audit_activity_summary',
  title: 'Recent Audit Activity',
  render: ({ auditLog, navigate }) => {
    const entries = auditLog?.entries || [];
    return (
      <div className="card" style={cardStyle}>
        <div style={headerStyle}>
          Recent Audit Activity
          <span style={linkStyle} onClick={() => navigate('/security/audit-chain')}>View chain →</span>
        </div>
        {entries.slice(0, 5).map((e: any) => (
          <div key={e.id} style={{ display: 'flex', gap: 10, padding: '6px 0', borderBottom: '1px solid var(--border-color)' }}>
            <span style={{ fontSize: 11, color: 'var(--text-primary)', flex: 1, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{(e.action || '').replace(/_/g, ' ')}</span>
            <span style={{ fontSize: 9, color: 'var(--text-muted)', fontFamily: 'monospace' }}>{e.resource}</span>
          </div>
        ))}
        {!entries.length && <EmptyNote>No recent audit entries</EmptyNote>}
      </div>
    );
  },
};

export const WIDGETS: Record<string, WidgetDef> = {
  [ServiceHealthWidget.id]:    ServiceHealthWidget,
  [IncidentsWidget.id]:        IncidentsWidget,
  [SecurityEventsWidget.id]:   SecurityEventsWidget,
  [RevenueWidget.id]:          RevenueWidget,
  [KafkaLagWidget.id]:         KafkaLagWidget,
  [NodesUsageWidget.id]:       NodesUsageWidget,
  [MyDayPrioritiesWidget.id]:  MyDayPrioritiesWidget,
  [MyDayApprovalsWidget.id]:   MyDayApprovalsWidget,
  [TeamInvitesWidget.id]:      TeamInvitesWidget,
  [ReviewQueueDepthWidget.id]: ReviewQueueDepthWidget,
  [AuditActivityWidget.id]:    AuditActivityWidget,
};

// Step 2 design decision (documented per task instructions): reuse
// roles.ts's real `category` field (9 values, already shared with the
// DB's platform_roles.category column) as the widget-mapping key,
// rather than invent a parallel taxonomy. Each category maps to an
// ordered list of 2-4 widget ids appropriate to that function:
//
//   leadership          -> company-wide rollups: revenue, incidents, fleet/usage, approvals+announcements
//   product_business    -> growth/usage: revenue, fleet/usage, today's priorities
//   engineering         -> service health: service health, incidents, kafka lag, fleet/usage
//   data_ml             -> pipeline/infra health relevant to ML workloads: kafka lag, service health, fleet/usage
//   security_governance -> security posture: security events, incidents, review queue depth, audit activity
//   customer_support    -> personal workload + comms: today's priorities, approvals+announcements
//   finance             -> money: revenue, approvals+announcements, fleet/usage
//   hr                  -> people ops: onboarding invitations, approvals+announcements, today's priorities
//   system              -> infra/integration: fleet/usage, kafka lag, service health
// #220 (nav collapse): ordered list of WorkstationLayout.tsx's
// `ALL_NAV_SECTIONS[key].category` label strings that are relevant to
// each of roles.ts's 9 real role categories. WorkstationLayout shows
// nav-section groups matching this list first/expanded, and collapses
// everything else (already-resolved via the real backend
// GET /api/v2/workspace/compose `nav_sections`) under an expandable
// "More" section — a UX prioritization, not a permission boundary
// (workspace/compose already enforces the real access boundary).
export const ROLE_CATEGORY_NAV_GROUPS: Record<string, string[]> = {
  leadership:          ['PLATFORM', 'COMMAND CENTRE', 'ANALYTICS', 'FINANCE', 'TEAM & OPS'],
  product_business:    ['COMMAND CENTRE', 'ANALYTICS', 'PLATFORM', 'TOOLS'],
  engineering:         ['INFRASTRUCTURE', 'COMMAND CENTRE', 'ML & MODELS', 'TEAM & OPS'],
  data_ml:             ['ML & MODELS', 'COMMAND CENTRE', 'INFRASTRUCTURE', 'ANALYTICS'],
  security_governance: ['SECURITY', 'COMPLIANCE', 'COMMAND CENTRE', 'PLATFORM'],
  customer_support:    ['COMMAND CENTRE', 'TEAM & OPS', 'PLATFORM', 'TOOLS'],
  finance:             ['FINANCE', 'COMMAND CENTRE', 'ANALYTICS', 'COMPLIANCE'],
  hr:                  ['TEAM & OPS', 'PLATFORM'],
  system:              ['INFRASTRUCTURE', 'SETTINGS', 'PLATFORM'],
};

export const ROLE_CATEGORY_WIDGETS: Record<string, string[]> = {
  leadership:          ['revenue_summary', 'incidents_summary', 'nodes_usage_summary', 'my_day_approvals'],
  product_business:    ['revenue_summary', 'nodes_usage_summary', 'my_day_priorities'],
  engineering:         ['service_health_summary', 'incidents_summary', 'kafka_lag_summary', 'nodes_usage_summary'],
  data_ml:             ['kafka_lag_summary', 'service_health_summary', 'nodes_usage_summary'],
  security_governance: ['security_events_summary', 'incidents_summary', 'review_queue_depth', 'audit_activity_summary'],
  customer_support:    ['my_day_priorities', 'my_day_approvals'],
  finance:             ['revenue_summary', 'my_day_approvals', 'nodes_usage_summary'],
  hr:                  ['team_invites_summary', 'my_day_approvals', 'my_day_priorities'],
  system:              ['nodes_usage_summary', 'kafka_lag_summary', 'service_health_summary'],
};
