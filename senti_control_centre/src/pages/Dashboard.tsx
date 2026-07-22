import { useQuery } from '@tanstack/react-query';
import { useNavigate } from 'react-router-dom';
import { adminApi, api } from '../lib/api';
import { MetricCard } from '../components/common/MetricCard';
import { Badge } from '../components/common/DataTable';
import { PageHeader } from '../components/common/PageHeader';
import { QueryState } from '../components/common/QueryState';
import { useAuthStore } from '../stores/authStore';
import { getRoleByKey } from '../lib/roles';
import { ROLE_CATEGORY_WIDGETS } from '../lib/widgetRegistry';
import { WidgetGrid } from '../components/WidgetGrid';
import { useState, useEffect } from 'react';

export default function Dashboard() {
  const navigate = useNavigate();
  const user = useAuthStore(s => s.user);

  // Queries
  const { data: dash } = useQuery({ queryKey: ['dashboard'], queryFn: adminApi.dashboard, refetchInterval: 30_000 });
  const { data: health } = useQuery({ queryKey: ['system-health'], queryFn: adminApi.systemHealth, refetchInterval: 15_000 });
  const { data: nodes } = useQuery({ queryKey: ['nodes'], queryFn: adminApi.nodes, refetchInterval: 15_000 });
  const { data: rev } = useQuery({ queryKey: ['revenue'], queryFn: adminApi.revenue, refetchInterval: 60_000 });
  const { data: incs } = useQuery({ queryKey: ['incidents'], queryFn: () => adminApi.incidents({ status: 'open', limit: 5 }) });
  const { data: events } = useQuery({ queryKey: ['security-events-recent'], queryFn: () => adminApi.securityEvents({ limit: 5 }), refetchInterval: 30_000 });

  // Dynamic Compose API Layout Query
  const { data: workspace, isLoading: workspaceLoading, error: workspaceError } = useQuery<any>({
    queryKey: ['workspace', user?.user_id],
    queryFn:  () => api.get(`/api/v2/workspace/compose`, { user_id: user?.user_id }),
    enabled:  !!user?.user_id,
  });

  // Real "My Day" briefing (core/api/src/api/my_day.rs) — reused by the
  // role-category widget fallback below (#221: My Day feeds the
  // role-adaptive landing page, not just its own route). Also carries the
  // server-computed `role_category`/`priority_widgets` fields this page
  // uses to order the fallback widget grid.
  const { data: myDay } = useQuery<any>({
    queryKey: ['my-day', user?.user_id],
    queryFn:  () => api.get('/api/v2/my-day', { user_id: user?.user_id }),
    enabled:  !!user?.user_id,
  });

  // Backing data for the review-queue-depth / audit-activity widgets
  // (#220) — same real endpoints ReviewQueue.tsx and AuditChain.tsx use.
  const { data: reviewQueue } = useQuery<any>({
    queryKey: ['review-queue-dashboard'],
    queryFn:  () => adminApi.reviewQueue({ status: 'pending', limit: 20 }),
  });
  const { data: auditLog } = useQuery<any>({
    queryKey: ['audit-log-dashboard'],
    queryFn:  () => adminApi.auditLog({ limit: 10 }),
  });

  const d = dash || {};
  const h = health || {};
  const r = rev || {};
  const onlineNodes = (nodes?.nodes || []).filter((n: any) => n.online).length;
  const totalNodes = (nodes?.nodes || []).length;
  const openIncidents = (incs?.incidents || []).length;

  const userRoleKey = user?.role || 'superadmin';
  const roleInfo = getRoleByKey(userRoleKey);

  // State for HR invitations lookup
  const [invites, setInvites] = useState<any[]>([]);
  useEffect(() => {
    const invitesRaw = localStorage.getItem('senti_mock_invitations');
    if (invitesRaw) {
      setInvites(JSON.parse(invitesRaw).slice(-5).reverse());
    }
  }, []);

  if (workspaceLoading || workspaceError) {
    return (
      <>
        <PageHeader title="Operational Workspace" subtitle="Loading your workspace composition..." />
        <QueryState loading={workspaceLoading} error={workspaceError} loadingMessage="Loading workspace composition...">
          <div />
        </QueryState>
      </>
    );
  }

  const components = workspace?.components || [];

  // Filter metrics cards dynamically based on workspace composed widgets
  const showActiveTenantsMetric = components.includes('customer_widget') || components.includes('rbac_widget') || userRoleKey === 'superadmin';
  const showUsersMetric = components.includes('team_widget') || components.includes('rbac_widget') || userRoleKey === 'superadmin';
  const showRevenueMetric = components.includes('revenue_widget') || userRoleKey === 'superadmin';
  const showIncidentsMetric = components.includes('incidents_widget') || userRoleKey === 'superadmin';
  const showNodesMetric = components.includes('infra_widget') || userRoleKey === 'superadmin';
  const showCallsMetric = components.includes('services_widget') || userRoleKey === 'superadmin';
  const showCertsMetric = components.includes('security_widget') || userRoleKey === 'superadmin';

  // Sub-renderers for dynamic widgets
  const renderHealthScoreWidget = () => (
    h.overall_score != null && (
      <div className="card" style={{
        marginBottom: 16, display: 'flex', alignItems: 'center', gap: 16,
        borderColor: h.overall_score >= 90 ? 'rgba(0,200,150,.25)' : h.overall_score >= 70 ? 'rgba(245,160,0,.25)' : 'rgba(255,56,88,.2)'
      }}>
        <div style={{
          fontFamily: 'monospace', fontSize: 48, fontWeight: 700,
          color: h.overall_score >= 90 ? 'var(--accent-green-text)' : h.overall_score >= 70 ? 'var(--accent-amber-text)' : 'var(--accent-red-text)'
        }}>
          {h.overall_score}
        </div>
        <div>
          <div style={{ fontSize: 14, fontWeight: 700, color: 'var(--text-primary)' }}>Platform Health Score</div>
          <div style={{ fontSize: 12, color: 'var(--text-muted)', marginTop: 3 }}>
            {h.overall_score >= 90 ? 'All systems operational' : h.overall_score >= 70 ? 'Degraded performance detected' : 'Critical issues require attention'}
          </div>
          {openIncidents > 0 && (
            <div style={{ marginTop: 6, cursor: 'pointer' }} onClick={() => navigate('/operations/incidents')}>
              <Badge variant="critical">{openIncidents} open incident{openIncidents !== 1 ? 's' : ''}</Badge>
            </div>
          )}
        </div>
      </div>
    )
  );

  const renderServiceHealthWidget = () => (
    <div className="card">
      <div style={{
        fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12,
        display: 'flex', justifyItems: 'center', justifyContent: 'space-between'
      }}>
        Service Health Status
        <span style={{ fontSize: 10, color: 'var(--accent-blue-text)', cursor: 'pointer' }}
          onClick={() => navigate('/infrastructure/health')}>View all →</span>
      </div>
      {(h.services || []).slice(0, 8).map((svc: any) => (
        <div key={svc.name}
          style={{
            display: 'flex', alignItems: 'center', justifyContent: 'space-between',
            padding: '6px 0', borderBottom: '1px solid var(--border-color)'
          }}>
          <span style={{ fontFamily: 'monospace', fontSize: 10, color: 'var(--text-secondary)' }}>{svc.name}</span>
          <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
            <span style={{ fontFamily: 'monospace', fontSize: 10, color: 'var(--text-muted)' }}>{svc.latency_p95}ms</span>
            <Badge variant={svc.status}>{svc.status}</Badge>
          </div>
        </div>
      ))}
      {!h.services?.length && (
        <div style={{ color: 'var(--text-muted)', fontSize: 11, textAlign: 'center', padding: '12px 0' }}>
          Connecting to health API...
        </div>
      )}
    </div>
  );

  const renderSecurityEventsWidget = () => (
    <div className="card">
      <div style={{
        fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12,
        display: 'flex', justifyItems: 'center', justifyContent: 'space-between'
      }}>
        Recent Security Events
        <span style={{ fontSize: 10, color: 'var(--accent-blue-text)', cursor: 'pointer' }}
          onClick={() => navigate('/security/events')}>View all →</span>
      </div>
      {(events?.events || []).slice(0, 6).map((evt: any) => (
        <div key={evt.event_id}
          style={{ display: 'flex', gap: 10, padding: '6px 0', borderBottom: '1px solid var(--border-color)' }}>
          <Badge variant={evt.severity}>{evt.severity}</Badge>
          <div style={{ flex: 1, overflow: 'hidden' }}>
            <div style={{ fontSize: 11, color: 'var(--text-primary)', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
              {evt.event_type.replace(/_/g, ' ')}
            </div>
            <div style={{ fontSize: 9, color: 'var(--text-muted)' }}>
              {new Date(evt.created_at).toLocaleTimeString()} {evt.source_ip && `· ${evt.source_ip}`}
            </div>
          </div>
        </div>))}
      {!events?.events?.length && (
        <div style={{ color: 'var(--text-muted)', fontSize: 11, textAlign: 'center', padding: '12px 0' }}>
          No recent events
        </div>
      )}
    </div>
  );

  const renderKafkaLagWidget = () => (
    <div className="card">
      <div style={{
        fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12,
        display: 'flex', justifyItems: 'center', justifyContent: 'space-between'
      }}>
        Kafka Consumer Lag
        <span style={{ fontSize: 10, color: 'var(--accent-blue-text)', cursor: 'pointer' }}
          onClick={() => navigate('/infrastructure/kafka')}>View →</span>
      </div>
      {Object.entries(h.kafka_lag || {}).map(([topic, lag]: any) => (
        <div key={topic}
          style={{
            display: 'flex', alignItems: 'center', justifyContent: 'space-between',
            padding: '5px 0', borderBottom: '1px solid var(--border-color)'
          }}>
          <span style={{
            fontFamily: 'monospace', fontSize: 10, color: 'var(--text-muted)',
            maxWidth: 160, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap'
          }}>{topic}</span>
          <span style={{
            fontFamily: 'monospace', fontSize: 11,
            color: lag > 1000 ? 'var(--accent-red-text)' : lag > 100 ? 'var(--accent-amber-text)' : 'var(--accent-green-text)'
          }}>
            {Number(lag).toLocaleString()}
          </span>
        </div>
      ))}
      {!Object.keys(h.kafka_lag || {}).length && (
        <div style={{ color: 'var(--text-muted)', fontSize: 11, textAlign: 'center', padding: '12px 0' }}>
          Connecting to Kafka metrics...
        </div>
      )}
    </div>
  );

  const renderRevenueSummaryWidget = () => (
    <div className="card">
      <div style={{
        fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12,
        display: 'flex', justifyItems: 'center', justifyContent: 'space-between'
      }}>
        Revenue Summary
        <span style={{ fontSize: 10, color: 'var(--accent-blue-text)', cursor: 'pointer' }}
          onClick={() => navigate('/analytics/revenue')}>View →</span>
      </div>
      {[
        { label: 'MRR', value: r.mrr_kes, format: 'kes' },
        { label: 'ARR', value: r.arr_kes, format: 'kes' },
        { label: 'MRR Growth', value: r.mrr_growth_pct, format: 'pct' },
        { label: 'Churn Rate', value: r.churn_rate_pct, format: 'pct' },
        { label: 'Active Subs', value: r.active_subs, format: 'num' },
      ].map(row => (
        <div key={row.label}
          style={{
            display: 'flex', justifyContent: 'space-between',
            padding: '7px 0', borderBottom: '1px solid var(--border-color)'
          }}>
          <span style={{ fontSize: 11, color: 'var(--text-muted)' }}>{row.label}</span>
          <span style={{
            fontFamily: 'monospace', fontSize: 12, fontWeight: 600,
            color: row.label === 'Churn Rate' && row.value > 5 ? 'var(--accent-red-text)' :
              row.label === 'MRR Growth' && row.value > 0 ? 'var(--accent-green-text)' : 'var(--text-primary)'
          }}>
            {row.value == null ? '—' :
              row.format === 'kes' ? `KES ${Number(row.value).toLocaleString()}` :
                row.format === 'pct' ? `${Number(row.value).toFixed(1)}%` :
                  Number(row.value).toLocaleString()}
          </span>
        </div>
      ))}
    </div>
  );

  const renderOpenIncidentsWidget = () => (
    openIncidents > 0 ? (
      <div className="card" style={{ borderColor: 'rgba(255,56,88,.2)', marginBottom: 16 }}>
        <div style={{
          fontSize: 12, fontWeight: 700, color: 'var(--accent-red-text)', marginBottom: 12,
          display: 'flex', justifyItems: 'center', justifyContent: 'space-between'
        }}>
          Open Incidents Outages
          <span style={{ fontSize: 10, color: 'var(--accent-blue-text)', cursor: 'pointer' }}
            onClick={() => navigate('/operations/incidents')}>Manage →</span>
        </div>
        {(incs.incidents || []).map((inc: any) => (
          <div key={inc.incident_id}
            style={{
              display: 'flex', gap: 10, padding: '8px 0',
              borderBottom: '1px solid var(--border-color)', alignItems: 'flex-start'
            }}>
            <Badge variant={inc.severity}>{inc.severity}</Badge>
            <div style={{ flex: 1 }}>
              <div style={{ fontSize: 12, fontWeight: 600, color: 'var(--text-primary)' }}>{inc.title}</div>
              <div style={{ fontSize: 10, color: 'var(--text-muted)', marginTop: 2 }}>
                {inc.status} · {new Date(inc.created_at).toLocaleString()}
                {inc.affected_services?.length > 0 && ` · ${inc.affected_services.join(', ')}`}
              </div>
            </div>
            <Badge variant={inc.status}>{inc.status}</Badge>
          </div>
        ))}
      </div>
    ) : null
  );

  const renderDecisionLogWidget = () => (
    <div className="card">
      <div style={{ fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12 }}>Corporate Decisions Awaiting Signature</div>
      <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
        <div style={{ padding: 10, background: 'var(--bg-hover)', borderRadius: 8, border: '1px solid var(--border-color)' }}>
          <div style={{ fontSize: 11, fontWeight: 600, color: 'var(--text-primary)' }}>Limit Extension: Standard Bank</div>
          <div style={{ fontSize: 9, color: 'var(--text-muted)', marginTop: 2 }}>Requesting +10M daily API calls quota.</div>
        </div>
        <div style={{ padding: 10, background: 'var(--bg-hover)', borderRadius: 8, border: '1px solid var(--border-color)' }}>
          <div style={{ fontSize: 11, fontWeight: 600, color: 'var(--text-primary)' }}>Partnership Integration: Safaricom M-Pesa</div>
          <div style={{ fontSize: 9, color: 'var(--text-muted)', marginTop: 2 }}>Production OAuth token generation approval.</div>
        </div>
      </div>
    </div>
  );

  const renderOnboardingInvitesWidget = () => (
    <div className="card">
      <div style={{ fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12 }}>Onboarding Invitations & Setup Tokens</div>
      {invites.length === 0 ? (
        <div style={{ color: 'var(--text-muted)', fontSize: 11, textAlign: 'center', padding: '20px 0' }}>
          No recent staff invitations. Onboard a team member to generate a setup link.
        </div>
      ) : (
        invites.map((inv: any) => (
          <div key={inv.token} style={{ padding: '10px 12px', background: 'var(--bg-primary)', border: '1px solid var(--border-color)', borderRadius: 8, marginBottom: 8 }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
              <div>
                <div style={{ fontSize: 11, fontWeight: 600, color: 'var(--text-primary)' }}>{inv.display_name}</div>
                <div style={{ fontSize: 9, color: 'var(--text-muted)', fontFamily: 'monospace', marginTop: 2 }}>{inv.email}</div>
              </div>
              <Badge variant={inv.status === 'completed' ? 'success' : 'warning'}>
                {inv.status === 'completed' ? 'Active' : 'Pending Password'}
              </Badge>
            </div>
            {inv.status === 'pending' && (
              <div style={{ marginTop: 8, borderTop: '1px solid var(--border-color)', paddingTop: 6, display: 'flex', gap: 6, alignItems: 'center' }}>
                <span style={{ fontSize: 9, color: 'var(--text-muted)', flex: 1, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                  Token: {inv.token}
                </span>
                <button 
                  onClick={() => navigate(`/set-password/${inv.token}`)}
                  style={{ fontSize: 8, fontWeight: 700, padding: '3px 8px', background: '#3B7FFF', border: 'none', color: 'var(--ink-on-accent)', borderRadius: 4, cursor: 'pointer' }}
                >
                  Open Setup Link
                </button>
              </div>
            )}
          </div>
        ))
      )}
    </div>
  );

  const renderAccessRequestsWidget = () => (
    <div className="card">
      <div style={{ fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12 }}>Workstation Access Requests</div>
      <div style={{ padding: 10, background: 'var(--bg-hover)', borderRadius: 8, border: '1px solid var(--border-color)' }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start' }}>
          <div>
            <div style={{ fontSize: 11, fontWeight: 600, color: 'var(--text-primary)' }}>Sarah Miller (Compliance Officer)</div>
            <div style={{ fontSize: 9, color: 'var(--text-muted)', marginTop: 2 }}>Requesting temporary access to Security Events logs.</div>
          </div>
          <button onClick={() => navigate('/operations/access')} style={{ fontSize: 8, padding: '4px 8px', background: 'transparent', border: '1px solid var(--border-color)', color: 'var(--text-secondary)', borderRadius: 4, cursor: 'pointer' }}>Review</button>
        </div>
      </div>
    </div>
  );

  // If no metric dashboard widgets are enabled, render the fallback ready screen
  const hasOperationalWidgets = components.some((c: string) => c !== 'my_day');

  // #220/#221: role-category widget fallback. This only engages when the
  // backend's workspace_templates system (see workspace.rs) hasn't
  // resolved any real components for this staff member — see the design
  // note at the top of widgetRegistry.tsx for why this is a fallback
  // layer, not a replacement for the DB-driven `components` mechanism
  // above. Ordering prefers GET /api/v2/my-day's server-computed
  // `priority_widgets` (role_category-driven, see my_day.rs's
  // `priority_widgets_for_category`) and falls back to widgetRegistry's
  // own static ROLE_CATEGORY_WIDGETS table when the backend didn't
  // resolve a staff role_category (e.g. token missing/expired).
  const categoryWidgetIds: string[] =
    (myDay?.priority_widgets?.length ? myDay.priority_widgets : null) ||
    (roleInfo ? (ROLE_CATEGORY_WIDGETS[roleInfo.category] || []) : []);
  const widgetCtx = { health: h, revenue: r, incidents: incs, events, nodes, dash: d, myDay, invites, reviewQueue, auditLog, navigate };

  if (!hasOperationalWidgets) {
    return (
      <>
        <PageHeader
          title="Operational Workspace"
          subtitle={`${roleInfo?.name || userRoleKey} Template — Welcome back, ${user?.display_name || 'User'}`}
        />
        {myDay?.summary && (
          <p style={{ fontSize: 12, color: 'var(--text-secondary)', marginBottom: 16, lineHeight: 1.6 }}>{myDay.summary}</p>
        )}
        {categoryWidgetIds.length > 0 ? (
          <WidgetGrid widgetIds={categoryWidgetIds} ctx={widgetCtx} columns={2} />
        ) : (
          <div className="card" style={{ padding: 24, textAlign: 'center', marginTop: 20 }}>
            <div style={{ fontSize: '32px', marginBottom: '12px' }}>💻</div>
            <h3 style={{ fontSize: 15, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 6, fontFamily: '"Syne", sans-serif' }}>
              Workstation Environment Ready
            </h3>
            <p style={{ fontSize: 12, color: 'var(--text-muted)', maxWidth: 460, margin: '0 auto 18px', lineHeight: 1.5 }}>
              Your workstation console has been configured with security context and role badges. Select any of the items in the sidebar menu to monitor logs, manage configurations, or perform governance actions.
            </p>
          </div>
        )}
      </>
    );
  }

  return (
    <>
      <PageHeader
        title={userRoleKey === 'superadmin' ? "Mission Control" : `${roleInfo?.name || 'Senti'} Dashboard`}
        subtitle={`Unified operational workspace — ${new Date().toLocaleString()}`}
      />

      {/* Health Score Banner (Dynamic) */}
      {(components.includes('company_health') || components.includes('system_health_widget')) && renderHealthScoreWidget()}

      {/* Dynamic KPI Row */}
      <div className="grid-4" style={{ marginBottom: 14 }}>
        {showActiveTenantsMetric && <MetricCard label="Active Tenants" value={d.active_tenants ?? '—'} color="green" onClick={() => navigate('/platform/tenants')} />}
        {showUsersMetric && <MetricCard label="Platform Users" value={d.total_users ?? '—'} onClick={() => navigate('/platform/users')} />}
        {showRevenueMetric && <MetricCard label="MRR" value={r.mrr_kes != null ? `KES ${Number(r.mrr_kes).toLocaleString()}` : '—'} color="green" onClick={() => navigate('/analytics/revenue')} />}
        {showIncidentsMetric && <MetricCard label="Open Incidents" value={openIncidents} color={openIncidents > 0 ? 'red' : 'green'} onClick={() => navigate('/operations/incidents')} />}
      </div>

      <div className="grid-4" style={{ marginBottom: 20 }}>
        {showNodesMetric && <MetricCard label="Nodes Online" value={`${onlineNodes}/${totalNodes}`} color={onlineNodes < totalNodes ? 'amber' : 'green'} onClick={() => navigate('/infrastructure/nodes')} />}
        {showCallsMetric && <MetricCard label="API Calls (24h)" value={d.api_calls_24h != null ? Number(d.api_calls_24h).toLocaleString() : '—'} onClick={() => navigate('/analytics/usage')} />}
        {showRevenueMetric && <MetricCard label="ARR" value={r.arr_kes != null ? `KES ${Number(r.arr_kes).toLocaleString()}` : '—'} color="green" onClick={() => navigate('/analytics/revenue')} />}
        {showCertsMetric && <MetricCard label="Certs Expiring" value={h.cert_expiring ?? 0} color={h.cert_expiring > 0 ? 'amber' : 'green'} onClick={() => navigate('/security/key-rotation')} />}
      </div>

      {/* Dynamic Grid Components */}
      {components.includes('incidents_widget') && renderOpenIncidentsWidget()}

      <div className="grid-2" style={{ alignItems: 'start' }}>
        {components.includes('services_widget') && renderServiceHealthWidget()}
        {components.includes('security_widget') && renderSecurityEventsWidget()}
        {components.includes('queues_widget') && renderKafkaLagWidget()}
        {components.includes('revenue_widget') && renderRevenueSummaryWidget()}
        {components.includes('decision_log_widget') && renderDecisionLogWidget()}
        {components.includes('team_widget') && renderOnboardingInvitesWidget()}
        {components.includes('access_requests_widget') && renderAccessRequestsWidget()}
      </div>
    </>
  );
}
