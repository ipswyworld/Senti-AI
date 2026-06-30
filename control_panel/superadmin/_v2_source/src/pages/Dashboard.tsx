import { useQuery } from '@tanstack/react-query';
import { useNavigate } from 'react-router-dom';
import { adminApi } from '../lib/api';
import { MetricCard } from '../components/common/MetricCard';
import { Badge } from '../components/common/DataTable';
import { PageHeader } from '../components/common/PageHeader';
import { useAuthStore } from '../stores/authStore';
import { getRoleByKey } from '../lib/roles';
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

  const d = dash || {};
  const h = health || {};
  const r = rev || {};
  const onlineNodes = (nodes?.nodes || []).filter((n: any) => n.online).length;
  const totalNodes = (nodes?.nodes || []).length;
  const openIncidents = (incs?.incidents || []).length;

  // Resolve user role workstation
  const userRoleKey = user?.role || 'superadmin';
  const roleInfo = getRoleByKey(userRoleKey);
  const workstationKey = roleInfo?.workstation || 'superadmin';

  // State for HR workstation invitations lookup
  const [invites, setInvites] = useState<any[]>([]);
  useEffect(() => {
    if (workstationKey === 'hr') {
      const invitesRaw = localStorage.getItem('senti_mock_invitations');
      if (invitesRaw) {
        setInvites(JSON.parse(invitesRaw).slice(-5).reverse());
      }
    }
  }, [workstationKey]);

  // Render Access Denied or Dashboard depending on workstation Key
  // Note: superadmin and org_admin see the master "Mission Control" dashboard
  if (workstationKey === 'superadmin' || workstationKey === 'org_admin') {
    return (
      <>
        <PageHeader
          title={workstationKey === 'superadmin' ? "Mission Control" : "Org Administration"}
          subtitle={`Platform overview — ${new Date().toLocaleString()}`}
        />

        {/* Platform Health Score */}
        {h.overall_score != null && (
          <div className="card" style={{
            marginBottom: 16, display: 'flex', alignItems: 'center', gap: 16,
            borderColor: h.overall_score >= 90 ? 'rgba(0,200,150,.25)' : h.overall_score >= 70 ? 'rgba(245,160,0,.25)' : 'rgba(255,56,88,.2)'
          }}>
            <div style={{
              fontFamily: 'monospace', fontSize: 48, fontWeight: 700,
              color: h.overall_score >= 90 ? '#00C896' : h.overall_score >= 70 ? '#F5A000' : '#FF3858'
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
        )}

        {/* Top metrics */}
        <div className="grid-4">
          <MetricCard label="Active Tenants" value={d.active_tenants ?? '—'} color="green" onClick={() => navigate('/platform/tenants')} />
          <MetricCard label="Platform Users" value={d.total_users ?? '—'} onClick={() => navigate('/platform/users')} />
          <MetricCard label="MRR" value={r.mrr_kes != null ? `KES ${Number(r.mrr_kes).toLocaleString()}` : '—'} color="green" onClick={() => navigate('/analytics/revenue')} />
          <MetricCard label="Open Incidents" value={openIncidents} color={openIncidents > 0 ? 'red' : 'green'} onClick={() => navigate('/operations/incidents')} />
        </div>

        <div className="grid-4">
          <MetricCard label="Nodes Online" value={`${onlineNodes}/${totalNodes}`} color={onlineNodes < totalNodes ? 'amber' : 'green'} onClick={() => navigate('/infrastructure/nodes')} />
          <MetricCard label="API Calls (24h)" value={d.api_calls_24h != null ? Number(d.api_calls_24h).toLocaleString() : '—'} onClick={() => navigate('/analytics/usage')} />
          <MetricCard label="Error Rate" value={d.error_rate_pct != null ? `${d.error_rate_pct.toFixed(2)}%` : '—'} color={d.error_rate_pct > 1 ? 'red' : d.error_rate_pct > 0.5 ? 'amber' : 'green'} />
          <MetricCard label="Certs Expiring" value={h.cert_expiring ?? 0} color={h.cert_expiring > 0 ? 'amber' : 'green'} onClick={() => navigate('/security/key-rotation')} />
        </div>

        <div className="grid-2" style={{ alignItems: 'start' }}>
          {/* Service health summary */}
          <div className="card">
            <div style={{
              fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12,
              display: 'flex', justifyItems: 'center', justifyContent: 'space-between'
            }}>
              Service Health
              <span style={{ fontSize: 10, color: '#3B7FFF', cursor: 'pointer' }}
                onClick={() => navigate('/infrastructure/health')}>View all →</span>
            </div>
            {(h.services || []).slice(0, 8).map((svc: any) => (
              <div key={svc.name}
                style={{
                  display: 'flex', alignItems: 'center', justifyContent: 'space-between',
                  padding: '6px 0', borderBottom: '1px solid rgba(10,24,40,.5)'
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

          {/* Recent security events */}
          <div className="card">
            <div style={{
              fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12,
              display: 'flex', justifyItems: 'center', justifyContent: 'space-between'
            }}>
              Recent Security Events
              <span style={{ fontSize: 10, color: '#3B7FFF', cursor: 'pointer' }}
                onClick={() => navigate('/security/events')}>View all →</span>
            </div>
            {(events?.events || []).slice(0, 6).map((evt: any) => (
              <div key={evt.event_id}
                style={{ display: 'flex', gap: 10, padding: '6px 0', borderBottom: '1px solid rgba(10,24,40,.5)' }}>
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
        </div>

        {/* Infrastructure + Revenue row */}
        <div className="grid-2" style={{ alignItems: 'start' }}>
          {/* Kafka lag */}
          <div className="card">
            <div style={{
              fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12,
              display: 'flex', justifyItems: 'center', justifyContent: 'space-between'
            }}>
              Kafka Consumer Lag
              <span style={{ fontSize: 10, color: '#3B7FFF', cursor: 'pointer' }}
                onClick={() => navigate('/infrastructure/kafka')}>View →</span>
            </div>
            {Object.entries(h.kafka_lag || {}).map(([topic, lag]: any) => (
              <div key={topic}
                style={{
                  display: 'flex', alignItems: 'center', justifyContent: 'space-between',
                  padding: '5px 0', borderBottom: '1px solid rgba(10,24,40,.5)'
                }}>
                <span style={{
                  fontFamily: 'monospace', fontSize: 10, color: 'var(--text-muted)',
                  maxWidth: 160, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap'
                }}>{topic}</span>
                <span style={{
                  fontFamily: 'monospace', fontSize: 11,
                  color: lag > 1000 ? '#FF3858' : lag > 100 ? '#F5A000' : '#00C896'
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

          {/* Revenue summary */}
          <div className="card">
            <div style={{
              fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12,
              display: 'flex', justifyItems: 'center', justifyContent: 'space-between'
            }}>
              Revenue Summary
              <span style={{ fontSize: 10, color: '#3B7FFF', cursor: 'pointer' }}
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
                  padding: '7px 0', borderBottom: '1px solid rgba(10,24,40,.5)'
                }}>
                <span style={{ fontSize: 11, color: 'var(--text-muted)' }}>{row.label}</span>
                <span style={{
                  fontFamily: 'monospace', fontSize: 12, fontWeight: 600,
                  color: row.label === 'Churn Rate' && row.value > 5 ? '#FF3858' :
                    row.label === 'MRR Growth' && row.value > 0 ? '#00C896' : 'var(--text-primary)'
                }}>
                  {row.value == null ? '—' :
                    row.format === 'kes' ? `KES ${Number(row.value).toLocaleString()}` :
                      row.format === 'pct' ? `${Number(row.value).toFixed(1)}%` :
                        Number(row.value).toLocaleString()}
                </span>
              </div>
            ))}
          </div>
        </div>

        {/* Open incidents */}
        {openIncidents > 0 && (
          <div className="card" style={{ borderColor: 'rgba(255,56,88,.2)' }}>
            <div style={{
              fontSize: 12, fontWeight: 700, color: '#FF3858', marginBottom: 12,
              display: 'flex', justifyItems: 'center', justifyContent: 'space-between'
            }}>
              Open Incidents
              <span style={{ fontSize: 10, color: '#3B7FFF', cursor: 'pointer' }}
                onClick={() => navigate('/operations/incidents')}>Manage →</span>
            </div>
            {(incs.incidents || []).map((inc: any) => (
              <div key={inc.incident_id}
                style={{
                  display: 'flex', gap: 10, padding: '8px 0',
                  borderBottom: '1px solid rgba(10,24,40,.5)', alignItems: 'flex-start'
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
        )}
      </>
    );
  }

  // CTO Workstation Dashboard
  if (workstationKey === 'cto') {
    return (
      <>
        <PageHeader title="CTO Command Center" subtitle="Technical Infrastructure & Architectural Health Overview" />
        <div className="grid-4">
          <MetricCard label="Infrastructure Health" value={h.overall_score != null ? `${h.overall_score}%` : '—'} color="green" />
          <MetricCard label="Nodes Active" value={`${onlineNodes}/${totalNodes}`} color="green" onClick={() => navigate('/infrastructure/nodes')} />
          <MetricCard label="Open System Incidents" value={openIncidents} color={openIncidents > 0 ? 'red' : 'green'} onClick={() => navigate('/operations/incidents')} />
          <MetricCard label="Active DB Connections" value="124" color="blue" onClick={() => navigate('/infrastructure/database')} />
        </div>
        <div className="grid-2" style={{ alignItems: 'start' }}>
          <div className="card">
            <div style={{ fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12 }}>Core Service Clusters</div>
            {(h.services || []).map((svc: any) => (
              <div key={svc.name} style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '8px 0', borderBottom: '1px solid var(--border-color)' }}>
                <span style={{ fontFamily: 'monospace', fontSize: 11 }}>{svc.name}</span>
                <Badge variant={svc.status}>{svc.status}</Badge>
              </div>
            ))}
          </div>
          <div className="card">
            <div style={{ fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12 }}>System Incident Backlog</div>
            {openIncidents === 0 ? (
              <div style={{ color: 'var(--text-muted)', fontSize: 11, textAlign: 'center', padding: '20px 0' }}>No active outages. Healthy state.</div>
            ) : (
              (incs.incidents || []).map((inc: any) => (
                <div key={inc.incident_id} style={{ padding: '8px 0', borderBottom: '1px solid var(--border-color)' }}>
                  <div style={{ fontSize: 11, fontWeight: 600, color: 'var(--text-primary)' }}>{inc.title}</div>
                  <div style={{ fontSize: 9, color: 'var(--text-muted)', marginTop: 2 }}>{inc.severity} · {inc.status}</div>
                </div>
              ))
            )}
          </div>
        </div>
      </>
    );
  }

  // CEO Dashboard
  if (workstationKey === 'ceo') {
    return (
      <>
        <PageHeader title="CEO Insights Portal" subtitle="Strategic Growth, Financial Performance & Operational Approvals" />
        <div className="grid-4">
          <MetricCard label="Monthly Recurring Revenue" value={r.mrr_kes ? `KES ${Number(r.mrr_kes).toLocaleString()}` : '—'} color="green" onClick={() => navigate('/analytics/revenue')} />
          <MetricCard label="Active Tenants" value={d.active_tenants ?? '—'} color="green" onClick={() => navigate('/platform/tenants')} />
          <MetricCard label="API Demands (24h)" value={d.api_calls_24h ? Number(d.api_calls_24h).toLocaleString() : '—'} color="blue" />
          <MetricCard label="Customer Approvals Queue" value="3 Pending" color="amber" onClick={() => navigate('/platform/approvals')} />
        </div>
        <div className="grid-2" style={{ alignItems: 'start' }}>
          <div className="card">
            <div style={{ fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12 }}>Subscription MRR Health</div>
            <div style={{ fontSize: 24, fontWeight: 800, color: '#00C896', fontFamily: 'monospace' }}>+{r.mrr_growth_pct}%</div>
            <p style={{ fontSize: 11, color: 'var(--text-muted)', marginTop: 4, marginBottom: 16 }}>Compounded growth rate month-on-month.</p>
            <div style={{ borderTop: '1px solid var(--border-color)', paddingTop: 10 }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11, padding: '4px 0' }}>
                <span style={{ color: 'var(--text-muted)' }}>Customer Churn Rate:</span>
                <span style={{ fontWeight: 600 }}>{r.churn_rate_pct}%</span>
              </div>
              <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11, padding: '4px 0' }}>
                <span style={{ color: 'var(--text-muted)' }}>Annualized Run Rate (ARR):</span>
                <span style={{ fontWeight: 600, fontFamily: 'monospace' }}>KES {Number(r.arr_kes).toLocaleString()}</span>
              </div>
            </div>
          </div>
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
        </div>
      </>
    );
  }

  // HR Manager Dashboard
  if (workstationKey === 'hr') {
    return (
      <>
        <PageHeader title="HR Administration Desk" subtitle="Employee Onboarding, Personnel Files & System Access Credentials" />
        <div className="grid-3">
          <MetricCard label="Internal Operations Team" value="3 Staff Members" color="blue" onClick={() => navigate('/operations/team')} />
          <MetricCard label="Pending Account Activation" value={invites.filter(i => i.status === 'pending').length} color="amber" />
          <MetricCard label="Awaiting Access Approval" value="1 Request" color="amber" onClick={() => navigate('/operations/access')} />
        </div>
        
        <div className="grid-2" style={{ alignItems: 'start' }}>
          <div className="card">
            <div style={{ fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12 }}>Recent Onboarding Invitations (Mock Tokens)</div>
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
                        style={{ fontSize: 8, fontWeight: 700, padding: '3px 8px', background: '#3B7FFF', border: 'none', color: 'white', borderRadius: 4, cursor: 'pointer' }}
                      >
                        Open Setup Link
                      </button>
                    </div>
                  )}
                </div>
              ))
            )}
          </div>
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
        </div>
      </>
    );
  }

  // Default Fallback workstation (Security, Compliance, CFO, Engineering, support etc.)
  return (
    <>
      <PageHeader 
        title={`${config.name}`} 
        subtitle={`${config.subtitle} — Welcome back, ${user?.display_name || 'User'}`} 
      />
      <div className="card" style={{ padding: 24, textAlign: 'center', marginTop: 20 }}>
        <div style={{ fontSize: '32px', marginBottom: '12px' }}>💻</div>
        <h3 style={{ fontSize: 15, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 6, fontFamily: '"Syne", sans-serif' }}>
          Workstation Environment Ready
        </h3>
        <p style={{ fontSize: 12, color: 'var(--text-muted)', maxWidth: 460, margin: '0 auto 18px', lineHeight: 1.5 }}>
          Your workstation console has been configured with security context and role badges. Select any of the items in the sidebar menu to monitor logs, manage configurations, or perform governance actions.
        </p>
        <div style={{ display: 'flex', gap: 8, justifyContent: 'center' }}>
          {config.sections.length > 1 && config.sections[1].items.slice(0, 2).map(item => (
            <button 
              key={item.path} 
              onClick={() => navigate(item.path)}
              style={{
                background: 'var(--bg-hover)', border: '1px solid var(--border-color)', 
                color: 'var(--text-secondary)', padding: '6px 14px', borderRadius: 6, 
                fontSize: 11, fontWeight: 600, cursor: 'pointer'
              }}
            >
              Go to {item.label}
            </button>
          ))}
        </div>
      </div>
    </>
  );
}
