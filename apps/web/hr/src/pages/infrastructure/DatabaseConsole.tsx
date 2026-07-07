// frontend/apps/superadmin/src/pages/infrastructure/DatabaseConsole.tsx

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { DataTable, Badge } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';
import { PageHeader } from '../../components/common/PageHeader';

export default function DatabaseConsole() {
  const { data: status }  = useQuery({ queryKey:['db-status'],     queryFn: adminApi.dbStatus,     refetchInterval:30_000 });
  const { data: migs }    = useQuery({ queryKey:['db-migrations'], queryFn: adminApi.dbMigrations                         });
  const { data: slow }    = useQuery({ queryKey:['db-slow'],       queryFn: adminApi.dbSlowQueries, refetchInterval:60_000 });

  const s = status || {};
  const pendingMigs = (migs?.migrations||[]).filter((m:any)=>m.status==='pending').length;

  return (
    <>
      <PageHeader title="Database Console" subtitle="PostgreSQL · Redis · ClickHouse · Qdrant" />
      <div className="grid-4" style={{marginBottom:18}}>
        <MetricCard label="DB Connections"  value={s.pg_connections ?? '—'} color={s.pg_connections>80?'red':s.pg_connections>50?'amber':'green'} />
        <MetricCard label="Query P95"       value={s.query_p95_ms   ? `${s.query_p95_ms}ms` : '—'} color={s.query_p95_ms>500?'red':s.query_p95_ms>200?'amber':'green'} />
        <MetricCard label="Pending Migrations" value={pendingMigs}  color={pendingMigs>0?'amber':'green'} />
        <MetricCard label="PITR Window"     value={s.pitr_window    ?? '—'} />
      </div>

      <div className="grid-2" style={{alignItems:'start'}}>
        <div>
          <div style={{fontSize:12,fontWeight:700,color:'var(--text-primary)',marginBottom:10}}>Migrations</div>
          <DataTable
            data={migs?.migrations || []}
            columns={[
              {key:'version',   header:'Version',  type:'text'},
              {key:'name',      header:'Migration', type:'text'},
              {key:'applied_at',header:'Applied',   type:'date'},
              {key:'status',    header:'Status',    type:'badge',
                badgeMap:{applied:{label:'Applied',variant:'active'},pending:{label:'Pending',variant:'amber'}}},
            ]}
            emptyMessage="No migrations found"
          />
        </div>

        <div>
          <div style={{fontSize:12,fontWeight:700,color:'var(--text-primary)',marginBottom:10}}>Slow Queries (P95 threshold)</div>
          <DataTable
            data={slow?.queries || []}
            columns={[
              {key:'query',    header:'Query',    render:(v:any)=>(
                <span style={{fontFamily:'monospace',fontSize:9,color:'var(--text-secondary)',
                  maxWidth:200,overflow:'hidden',textOverflow:'ellipsis',
                  display:'block',whiteSpace:'nowrap'}}>{v}</span>
              )},
              {key:'avg_ms',   header:'Avg ms',  type:'number'},
              {key:'calls',    header:'Calls',   type:'number'},
              {key:'total_ms', header:'Total ms',type:'number'},
            ]}
            emptyMessage="No slow queries detected"
          />
        </div>
      </div>

      {/* Backup status */}
      <div className="card">
        <div style={{fontSize:11,fontWeight:700,color:'var(--text-primary)',marginBottom:12}}>Backup Status</div>
        <div style={{display:'grid',gridTemplateColumns:'repeat(3,1fr)',gap:12}}>
          {[
            {label:'Last Backup',    value: s.last_backup_at ? new Date(s.last_backup_at).toLocaleString() : 'Unknown'},
            {label:'Backup Size',    value: s.last_backup_size || 'Unknown'},
            {label:'PITR Available', value: s.pitr_enabled ? 'Yes' : 'No'},
          ].map(r=>(
            <div key={r.label} style={{background:'var(--bg-primary)',border:'1px solid var(--border-color)',borderRadius:7,padding:'12px 14px'}}>
              <div style={{fontSize:9,textTransform:'uppercase',letterSpacing:'.08em',color:'var(--text-muted)',marginBottom:4}}>{r.label}</div>
              <div style={{fontFamily:'monospace',fontSize:13,color:'var(--text-primary)',fontWeight:700}}>{r.value}</div>
            </div>
          ))}
        </div>
      </div>
    </>
  );
}
