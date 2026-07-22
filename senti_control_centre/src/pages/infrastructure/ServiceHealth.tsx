// frontend/apps/superadmin/src/pages/infrastructure/ServiceHealth.tsx

import { useEffect, useRef } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { MetricCard } from '../../components/common/MetricCard';
import { Badge } from '../../components/common/DataTable';
import { PageHeader } from '../../components/common/PageHeader';
import { QueryState } from '../../components/common/QueryState';
import { useAuthStore } from '../../stores/authStore';

const BASE_URL = import.meta.env.VITE_API_URL || 'http://localhost:8000';

export default function ServiceHealth() {
  const qc = useQueryClient();
  const { data, isLoading, error, dataUpdatedAt } = useQuery({
    queryKey: ['service-health'],
    queryFn:  adminApi.serviceHealth,
    // Real push (#214) below now delivers updates the instant the backend
    // recomputes health; this interval is kept only as a resync safety
    // net (e.g. if the WS never connects behind a proxy that blocks
    // upgrades), same hybrid pattern established for NotificationBell.jsx.
    refetchInterval: 15_000,
  });

  // Live push replacing pure polling: subscribe to the staff broadcast
  // socket and, on a "service_health" event, write the fresh payload
  // straight into the query cache (avoids an extra round-trip refetch).
  useEffect(() => {
    const token = useAuthStore.getState().token;
    if (!token) return undefined;

    const wsUrl = `${BASE_URL.replace(/^http/, 'ws')}/api/v2/ws/staff?token=${encodeURIComponent(token)}`;
    let socket: WebSocket | undefined;
    let reconnectTimer: ReturnType<typeof setTimeout> | undefined;

    const connect = () => {
      socket = new WebSocket(wsUrl);
      socket.onmessage = (e) => {
        try {
          const msg = JSON.parse(e.data);
          if (msg.event === 'service_health') {
            qc.setQueryData(['service-health'], msg.payload);
          }
        } catch { /* ignore malformed frame */ }
      };
      socket.onclose = () => {
        reconnectTimer = setTimeout(connect, 10_000);
      };
      socket.onerror = () => socket?.close();
    };
    connect();

    return () => {
      clearTimeout(reconnectTimer);
      socket?.close();
    };
  }, [qc]);

  const services = data?.services || [];
  const healthy  = services.filter((s: any) => s.status === 'healthy').length;
  const degraded = services.filter((s: any) => s.status === 'degraded').length;
  const down     = services.filter((s: any) => s.status === 'down').length;

  return (
    <>
      <PageHeader
        title="Service Health"
        subtitle={dataUpdatedAt ? `Last updated ${new Date(dataUpdatedAt).toLocaleTimeString()}` : 'Loading...'}
      />
      <div className="grid-4" style={{marginBottom:18}}>
        <MetricCard label="Healthy"  value={healthy}  color="green" />
        <MetricCard label="Degraded" value={degraded} color={degraded>0?'amber':'green'} />
        <MetricCard label="Down"     value={down}     color={down>0?'red':'green'} />
        <MetricCard label="Avg P95"  value={services.length?`${Math.round(services.reduce((a:any,s:any)=>a+(s.latency_p95||0),0)/services.length)}ms`:'—'} />
      </div>
      <div className="card">
        <QueryState
          loading={isLoading}
          error={error}
          empty={!isLoading && !error && services.length === 0}
          loadingMessage="Loading service health..."
          emptyMessage="No health data available"
        >
          <table style={{width:'100%',borderCollapse:'collapse',fontSize:11}}>
            <thead>
              <tr>{['Service','Port','Status','Node','P50','P95','P99','Error %','Uptime','Req/min'].map(h=>(
                <th key={h} style={{padding:'8px 10px',textAlign:'left',fontSize:8,fontWeight:700,
                  textTransform:'uppercase',letterSpacing:'.08em',color:'var(--text-muted)',
                  background:'var(--bg-primary)',borderBottom:'1px solid var(--border-color)'}}>{h}</th>
              ))}</tr>
            </thead>
            <tbody>
              {services.map((s: any) => (
                <tr key={s.name}
                  style={{borderBottom:'1px solid rgba(10,24,40,.6)'}}
                  onMouseEnter={e=>(e.currentTarget.style.background='rgba(6,12,24,.5)')}
                  onMouseLeave={e=>(e.currentTarget.style.background='')}>
                  <td style={{padding:'9px 10px',fontFamily:'monospace',color:'var(--text-primary)'}}>{s.name}</td>
                  <td style={{padding:'9px 10px',fontFamily:'monospace',color:'var(--accent-blue-text)'}}>{s.port}</td>
                  <td style={{padding:'9px 10px'}}><Badge variant={s.status}>{s.status}</Badge></td>
                  <td style={{padding:'9px 10px',fontSize:10,color:'var(--text-muted)'}}>{s.node || '—'}</td>
                  {[s.latency_p50,s.latency_p95,s.latency_p99].map((v,i)=>(
                    <td key={i} style={{padding:'9px 10px',fontFamily:'monospace',color:'var(--text-secondary)',fontSize:11}}>
                      {v != null ? `${v}ms` : '—'}
                    </td>
                  ))}
                  <td style={{padding:'9px 10px',fontFamily:'monospace',fontSize:11,
                    color: s.error_rate > 1 ? 'var(--accent-red-text)' : s.error_rate > 0.5 ? 'var(--accent-amber-text)' : 'var(--accent-green-text)'}}>
                    {s.error_rate != null ? `${s.error_rate.toFixed(2)}%` : '—'}
                  </td>
                  <td style={{padding:'9px 10px',fontFamily:'monospace',fontSize:11,
                    color: s.uptime_pct >= 99.9 ? 'var(--accent-green-text)' : s.uptime_pct >= 99 ? 'var(--accent-amber-text)' : 'var(--accent-red-text)'}}>
                    {s.uptime_pct != null ? `${s.uptime_pct.toFixed(2)}%` : '—'}
                  </td>
                  <td style={{padding:'9px 10px',fontFamily:'monospace',color:'var(--text-muted)',fontSize:10}}>
                    {s.requests_min != null ? Number(s.requests_min).toLocaleString() : '—'}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </QueryState>
      </div>

      {/* Infrastructure legend */}
      <div className="card">
        <div style={{fontSize:11,fontWeight:700,color:'var(--text-primary)',marginBottom:12}}>Infrastructure Details</div>
        <div style={{display:'grid',gridTemplateColumns:'1fr 1fr',gap:16}}>
          {data?.db && (
            <div>
              <div style={{fontSize:10,fontWeight:600,color:'var(--text-secondary)',marginBottom:8}}>PostgreSQL</div>
              {[
                {label:'Connections', value: data.db_connections},
                {label:'Query P95',   value: data.db_query_p95_ms ? `${data.db_query_p95_ms}ms` : null},
              ].map(r=>(
                <div key={r.label} style={{display:'flex',justifyContent:'space-between',
                  padding:'4px 0',borderBottom:'1px solid rgba(10,24,40,.5)'}}>
                  <span style={{fontSize:10,color:'var(--text-muted)'}}>{r.label}</span>
                  <span style={{fontFamily:'monospace',fontSize:11,color:'var(--text-primary)'}}>{r.value ?? '—'}</span>
                </div>
              ))}
            </div>
          )}
          {data?.redis_memory_pct != null && (
            <div>
              <div style={{fontSize:10,fontWeight:600,color:'var(--text-secondary)',marginBottom:8}}>Redis</div>
              {[
                {label:'Memory Used', value: `${data.redis_memory_pct?.toFixed(1)}%`},
                {label:'Hit Rate',    value: `${data.redis_hit_rate?.toFixed(1)}%`},
              ].map(r=>(
                <div key={r.label} style={{display:'flex',justifyContent:'space-between',
                  padding:'4px 0',borderBottom:'1px solid rgba(10,24,40,.5)'}}>
                  <span style={{fontSize:10,color:'var(--text-muted)'}}>{r.label}</span>
                  <span style={{fontFamily:'monospace',fontSize:11,color:'var(--text-primary)'}}>{r.value}</span>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </>
  );
}
