// frontend/apps/superadmin/src/pages/security/SecurityEvents.tsx

import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { DataTable } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';
import { PageHeader } from '../../components/common/PageHeader';

// Mobile treatment (<=768px) - security events is one of the on-call
// pages someone might need at 2am from a phone; the 4-up metric grid
// and severity-filter row need to stay usable at narrow widths.
// Scoped to this page only via the security-events-* classes below.
const MOBILE_STYLE = `
  @media (max-width:768px){
    .security-events-metrics{grid-template-columns:repeat(2,1fr)!important}
    .security-events-filters{flex-wrap:wrap}
  }
`;

export default function SecurityEvents() {
  const [page,    setPage]    = useState(1);
  const [severity,setSeverity]= useState('');

  const { data, isLoading } = useQuery({
    queryKey: ['security-events', page, severity],
    queryFn:  () => adminApi.securityEvents({ page, limit:25, severity:severity||undefined }),
    refetchInterval: 15_000,
    placeholderData: (prev) => prev,
  });

  const events  = data?.events || [];
  const stats   = data?.stats  || {};

  return (
    <>
      <style>{MOBILE_STYLE}</style>
      <PageHeader title="Security Events" subtitle="Real-time threat detection feed" />
      <div className="grid-4 security-events-metrics" style={{marginBottom:18}}>
        <MetricCard label="Events (24h)"  value={stats.total_24h  ?? '—'} />
        <MetricCard label="Critical"      value={stats.critical   ?? '—'} color="red" />
        <MetricCard label="High"          value={stats.high       ?? '—'} color="amber" />
        <MetricCard label="Blocked IPs"   value={stats.blocked_ips?? '—'} />
      </div>

      <div className="security-events-filters" style={{display:'flex',gap:6,marginBottom:12}}>
        {['','critical','high','medium','low'].map(s=>(
          <button key={s} onClick={()=>setSeverity(s)}
            style={{fontSize:10,fontWeight:700,padding:'4px 10px',borderRadius:6,cursor:'pointer',
              border:severity===s?'none':'1px solid var(--border-color)',
              background:severity===s?'#3B7FFF':'var(--bg-card)',
              color:severity===s?'white':'var(--text-muted)',fontFamily:'inherit'}}>
            {s||'All Severity'}
          </button>
        ))}
      </div>

      <DataTable
        data={events}
        loading={isLoading}
        exportable
        exportFilename="security-events"
        pagination={{ page, limit:25, total: data?.total||0 }}
        onPageChange={setPage}
        columns={[
          {key:'created_at',  header:'Time',     type:'date', sortable:true},
          {key:'severity',    header:'Severity', type:'badge'},
          {key:'event_type',  header:'Type',
            render:(v:any)=><span style={{fontFamily:'monospace',fontSize:10,color:'var(--accent-blue-text)'}}>{v?.replace(/_/g,' ')}</span>},
          {key:'source_ip',   header:'Source IP',
            render:(v:any)=><span style={{fontFamily:'monospace',fontSize:10,color:'var(--text-secondary)'}}>{v||'—'}</span>},
          {key:'endpoint',    header:'Endpoint',
            render:(v:any)=><span style={{fontFamily:'monospace',fontSize:10,color:'var(--text-muted)',
              maxWidth:200,overflow:'hidden',textOverflow:'ellipsis',display:'block',whiteSpace:'nowrap'}}>{v||'—'}</span>},
          {key:'tenant_id',   header:'Tenant',   type:'text'},
          {key:'trace_id',    header:'Trace',
            render:(v:any)=><span style={{fontFamily:'monospace',fontSize:8,color:'var(--text-muted)'}}>{v?.slice(0,12)||'—'}</span>},
        ]}
        emptyMessage="No security events found"
      />
    </>
  );
}
