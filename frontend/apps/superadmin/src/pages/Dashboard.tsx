// frontend/apps/superadmin/src/pages/Dashboard.tsx

import { useQuery } from '@tanstack/react-query';
import { useNavigate } from 'react-router-dom';
import { adminApi } from '../lib/api';
import { MetricCard } from '../components/common/MetricCard';
import { Badge } from '../components/common/DataTable';
import { PageHeader } from '../components/common/PageHeader';

export default function Dashboard() {
  const navigate = useNavigate();
  const { data: dash }   = useQuery({ queryKey:['dashboard'],        queryFn: adminApi.dashboard,     refetchInterval:30_000 });
  const { data: health } = useQuery({ queryKey:['system-health'],    queryFn: adminApi.systemHealth,  refetchInterval:15_000 });
  const { data: nodes }  = useQuery({ queryKey:['nodes'],            queryFn: adminApi.nodes,         refetchInterval:15_000 });
  const { data: rev }    = useQuery({ queryKey:['revenue'],          queryFn: adminApi.revenue,       refetchInterval:60_000 });
  const { data: incs }   = useQuery({ queryKey:['incidents'],        queryFn: () => adminApi.incidents({ status:'open', limit:5 }) });
  const { data: events } = useQuery({ queryKey:['security-events-recent'], queryFn: () => adminApi.securityEvents({ limit:5 }), refetchInterval:30_000 });

  const d     = dash     || {};
  const h     = health   || {};
  const r     = rev      || {};
  const onlineNodes = (nodes?.nodes || []).filter((n: any) => n.online).length;
  const totalNodes  = (nodes?.nodes || []).length;
  const openIncidents = (incs?.incidents || []).length;

  return (
    <>
      <PageHeader
        title="Mission Control"
        subtitle={`Platform overview — ${new Date().toLocaleString()}`}
      />

      {/* Platform Health Score */}
      {h.overall_score != null && (
        <div className="card" style={{marginBottom:16,display:'flex',alignItems:'center',gap:16,
          borderColor: h.overall_score >= 90 ? 'rgba(0,200,150,.25)' : h.overall_score >= 70 ? 'rgba(245,160,0,.25)' : 'rgba(255,56,88,.2)'}}>
          <div style={{fontFamily:'monospace',fontSize:48,fontWeight:700,
            color: h.overall_score >= 90 ? '#00C896' : h.overall_score >= 70 ? '#F5A000' : '#FF3858'}}>
            {h.overall_score}
          </div>
          <div>
            <div style={{fontSize:14,fontWeight:700,color:'#D0E8FF'}}>Platform Health Score</div>
            <div style={{fontSize:12,color:'#3A5570',marginTop:3}}>
              {h.overall_score >= 90 ? 'All systems operational' : h.overall_score >= 70 ? 'Degraded performance detected' : 'Critical issues require attention'}
            </div>
            {openIncidents > 0 && (
              <div style={{marginTop:6,cursor:'pointer'}} onClick={() => navigate('/operations/incidents')}>
                <Badge variant="critical">{openIncidents} open incident{openIncidents !== 1 ? 's' : ''}</Badge>
              </div>
            )}
          </div>
        </div>
      )}

      {/* Top metrics */}
      <div className="grid-4">
        <MetricCard label="Active Tenants"     value={d.active_tenants ?? '—'}   color="green"   onClick={()=>navigate('/platform/tenants')} />
        <MetricCard label="Platform Users"     value={d.total_users ?? '—'}      onClick={()=>navigate('/platform/users')} />
        <MetricCard label="MRR"                value={r.mrr_kes != null ? `KES ${Number(r.mrr_kes).toLocaleString()}` : '—'} color="green" onClick={()=>navigate('/analytics/revenue')} />
        <MetricCard label="Open Incidents"     value={openIncidents}             color={openIncidents > 0 ? 'red' : 'green'} onClick={()=>navigate('/operations/incidents')} />
      </div>

      <div className="grid-4">
        <MetricCard label="Nodes Online"       value={`${onlineNodes}/${totalNodes}`} color={onlineNodes < totalNodes ? 'amber' : 'green'} onClick={()=>navigate('/infrastructure/nodes')} />
        <MetricCard label="API Calls (24h)"    value={d.api_calls_24h != null ? Number(d.api_calls_24h).toLocaleString() : '—'} onClick={()=>navigate('/analytics/usage')} />
        <MetricCard label="Error Rate"         value={d.error_rate_pct != null ? `${d.error_rate_pct.toFixed(2)}%` : '—'} color={d.error_rate_pct > 1 ? 'red' : d.error_rate_pct > 0.5 ? 'amber' : 'green'} />
        <MetricCard label="Certs Expiring"     value={h.cert_expiring ?? 0} color={h.cert_expiring > 0 ? 'amber' : 'green'} onClick={()=>navigate('/security/key-rotation')} />
      </div>

      <div className="grid-2" style={{alignItems:'start'}}>
        {/* Service health summary */}
        <div className="card">
          <div style={{fontSize:12,fontWeight:700,color:'#D0E8FF',marginBottom:12,
            display:'flex',justifyContent:'space-between'}}>
            Service Health
            <span style={{fontSize:10,color:'#3B7FFF',cursor:'pointer'}}
              onClick={()=>navigate('/infrastructure/health')}>View all →</span>
          </div>
          {(h.services || []).slice(0, 8).map((svc: any) => (
            <div key={svc.name}
              style={{display:'flex',alignItems:'center',justifyContent:'space-between',
                padding:'6px 0',borderBottom:'1px solid rgba(10,24,40,.5)'}}>
              <span style={{fontFamily:'monospace',fontSize:10,color:'#8AAED4'}}>{svc.name}</span>
              <div style={{display:'flex',alignItems:'center',gap:8}}>
                <span style={{fontFamily:'monospace',fontSize:10,color:'#3A5570'}}>{svc.latency_p95}ms</span>
                <Badge variant={svc.status}>{svc.status}</Badge>
              </div>
            </div>
          ))}
          {!h.services?.length && (
            <div style={{color:'#3A5570',fontSize:11,textAlign:'center',padding:'12px 0'}}>
              Connecting to health API...
            </div>
          )}
        </div>

        {/* Recent security events */}
        <div className="card">
          <div style={{fontSize:12,fontWeight:700,color:'#D0E8FF',marginBottom:12,
            display:'flex',justifyContent:'space-between'}}>
            Recent Security Events
            <span style={{fontSize:10,color:'#3B7FFF',cursor:'pointer'}}
              onClick={()=>navigate('/security/events')}>View all →</span>
          </div>
          {(events?.events || []).slice(0, 6).map((evt: any) => (
            <div key={evt.event_id}
              style={{display:'flex',gap:10,padding:'6px 0',borderBottom:'1px solid rgba(10,24,40,.5)'}}>
              <Badge variant={evt.severity}>{evt.severity}</Badge>
              <div style={{flex:1,overflow:'hidden'}}>
                <div style={{fontSize:11,color:'#D0E8FF',overflow:'hidden',textOverflow:'ellipsis',whiteSpace:'nowrap'}}>
                  {evt.event_type.replace(/_/g,' ')}
                </div>
                <div style={{fontSize:9,color:'#3A5570'}}>
                  {new Date(evt.created_at).toLocaleTimeString()} {evt.source_ip && `· ${evt.source_ip}`}
                </div>
              </div>
            </div>))}
          {!events?.events?.length && (
            <div style={{color:'#3A5570',fontSize:11,textAlign:'center',padding:'12px 0'}}>
              No recent events
            </div>
          )}
        </div>
      </div>

      {/* Infrastructure + Revenue row */}
      <div className="grid-2" style={{alignItems:'start'}}>
        {/* Kafka lag */}
        <div className="card">
          <div style={{fontSize:12,fontWeight:700,color:'#D0E8FF',marginBottom:12,
            display:'flex',justifyContent:'space-between'}}>
            Kafka Consumer Lag
            <span style={{fontSize:10,color:'#3B7FFF',cursor:'pointer'}}
              onClick={()=>navigate('/infrastructure/kafka')}>View →</span>
          </div>
          {Object.entries(h.kafka_lag || {}).map(([topic, lag]: any) => (
            <div key={topic}
              style={{display:'flex',alignItems:'center',justifyContent:'space-between',
                padding:'5px 0',borderBottom:'1px solid rgba(10,24,40,.5)'}}>
              <span style={{fontFamily:'monospace',fontSize:10,color:'#3A5570',
                maxWidth:160,overflow:'hidden',textOverflow:'ellipsis',whiteSpace:'nowrap'}}>{topic}</span>
              <span style={{fontFamily:'monospace',fontSize:11,
                color: lag > 1000 ? '#FF3858' : lag > 100 ? '#F5A000' : '#00C896'}}>
                {Number(lag).toLocaleString()}
              </span>
            </div>
          ))}
          {!Object.keys(h.kafka_lag || {}).length && (
            <div style={{color:'#3A5570',fontSize:11,textAlign:'center',padding:'12px 0'}}>
              Connecting to Kafka metrics...
            </div>
          )}
        </div>

        {/* Revenue summary */}
        <div className="card">
          <div style={{fontSize:12,fontWeight:700,color:'#D0E8FF',marginBottom:12,
            display:'flex',justifyContent:'space-between'}}>
            Revenue Summary
            <span style={{fontSize:10,color:'#3B7FFF',cursor:'pointer'}}
              onClick={()=>navigate('/analytics/revenue')}>View →</span>
          </div>
          {[
            {label:'MRR',    value: r.mrr_kes, format:'kes'},
            {label:'ARR',    value: r.arr_kes, format:'kes'},
            {label:'MRR Growth', value: r.mrr_growth_pct, format:'pct'},
            {label:'Churn Rate', value: r.churn_rate_pct, format:'pct'},
            {label:'Active Subs', value: r.active_subs, format:'num'},
          ].map(row => (
            <div key={row.label}
              style={{display:'flex',justifyContent:'space-between',
                padding:'7px 0',borderBottom:'1px solid rgba(10,24,40,.5)'}}>
              <span style={{fontSize:11,color:'#3A5570'}}>{row.label}</span>
              <span style={{fontFamily:'monospace',fontSize:12,fontWeight:600,
                color: row.label==='Churn Rate' && row.value > 5 ? '#FF3858' :
                       row.label==='MRR Growth' && row.value > 0 ? '#00C896' : '#D0E8FF'}}>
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
      {(incs?.incidents || []).length > 0 && (
        <div className="card" style={{borderColor:'rgba(255,56,88,.2)'}}>
          <div style={{fontSize:12,fontWeight:700,color:'#FF3858',marginBottom:12,
            display:'flex',justifyContent:'space-between'}}>
            Open Incidents
            <span style={{fontSize:10,color:'#3B7FFF',cursor:'pointer'}}
              onClick={()=>navigate('/operations/incidents')}>Manage →</span>
          </div>
          {(incs.incidents || []).map((inc: any) => (
            <div key={inc.incident_id}
              style={{display:'flex',gap:10,padding:'8px 0',
                borderBottom:'1px solid rgba(10,24,40,.5)',alignItems:'flex-start'}}>
              <Badge variant={inc.severity}>{inc.severity}</Badge>
              <div style={{flex:1}}>
                <div style={{fontSize:12,fontWeight:600,color:'#D0E8FF'}}>{inc.title}</div>
                <div style={{fontSize:10,color:'#3A5570',marginTop:2}}>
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
