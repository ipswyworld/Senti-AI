// frontend/apps/superadmin/src/pages/analytics/Revenue.tsx

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { MetricCard } from '../../components/common/MetricCard';
import { DataTable } from '../../components/common/DataTable';
import { PageHeader } from '../../components/common/PageHeader';

export default function Revenue() {
  const { data: rev }  = useQuery({ queryKey:['revenue'],       queryFn: adminApi.revenue,       refetchInterval:60_000 });
  const { data: subs } = useQuery({ queryKey:['subs-summary'],  queryFn: () => adminApi.subscriptions({ limit:100 }) });

  const r = rev || {};

  const byTier = [
    {tier:'Institutional', count: subs?.stats?.institutional || 0, mrr: subs?.stats?.mrr_institutional || 0},
    {tier:'Business',      count: subs?.stats?.business      || 0, mrr: subs?.stats?.mrr_business      || 0},
    {tier:'Personal',      count: subs?.stats?.personal      || 0, mrr: subs?.stats?.mrr_personal      || 0},
  ];

  return (
    <>
      <PageHeader title="Revenue Analytics" subtitle="MRR, ARR, churn, and growth metrics" />
      <div className="grid-4" style={{marginBottom:18}}>
        <MetricCard label="MRR"         value={r.mrr_kes ? `KES ${Number(r.mrr_kes).toLocaleString()}` : '—'} color="green" />
        <MetricCard label="ARR"         value={r.arr_kes ? `KES ${Number(r.arr_kes).toLocaleString()}` : '—'} color="green" />
        <MetricCard label="MRR Growth"  value={r.mrr_growth_pct != null ? `${r.mrr_growth_pct.toFixed(1)}%` : '—'} color={r.mrr_growth_pct>0?'green':'red'} />
        <MetricCard label="Churn Rate"  value={r.churn_rate_pct != null ? `${r.churn_rate_pct.toFixed(1)}%` : '—'} color={r.churn_rate_pct>5?'red':r.churn_rate_pct>2?'amber':'green'} />
      </div>
      <div className="grid-4" style={{marginBottom:18}}>
        <MetricCard label="Active Subs"    value={r.active_subs ?? '—'} />
        <MetricCard label="Churned (MTD)"  value={r.churned_subs ?? '—'} color="amber" />
        <MetricCard label="Avg Rev/Tenant" value={r.avg_revenue_per_tenant ? `KES ${Number(r.avg_revenue_per_tenant).toLocaleString()}` : '—'} />
        <MetricCard label="LTV (est)"      value={r.ltv_kes ? `KES ${Number(r.ltv_kes).toLocaleString()}` : '—'} />
      </div>

      <div className="card">
        <div style={{fontSize:12,fontWeight:700,color:'var(--text-primary)',marginBottom:14}}>Revenue by Tier</div>
        <table style={{width:'100%',borderCollapse:'collapse',fontSize:11}}>
          <thead><tr>{['Tier','Subscriptions','MRR','% of Total'].map(h=>(
            <th key={h} style={{padding:'8px 10px',textAlign:'left',fontSize:8,fontWeight:700,
              textTransform:'uppercase',letterSpacing:'.08em',color:'var(--text-muted)',
              background:'var(--bg-primary)',borderBottom:'1px solid var(--border-color)'}}>{h}</th>
          ))}</tr></thead>
          <tbody>
            {byTier.map(t=>(
              <tr key={t.tier} style={{borderBottom:'1px solid rgba(10,24,40,.6)'}}>
                <td style={{padding:'9px 10px',color:'var(--text-primary)',fontWeight:600}}>{t.tier}</td>
                <td style={{padding:'9px 10px',fontFamily:'monospace',color:'var(--text-secondary)'}}>{t.count}</td>
                <td style={{padding:'9px 10px',fontFamily:'monospace',color:'var(--accent-green-text)'}}>KES {Number(t.mrr).toLocaleString()}</td>
                <td style={{padding:'9px 10px',fontFamily:'monospace',color:'var(--text-muted)'}}>
                  {r.mrr_kes && t.mrr ? `${((t.mrr/r.mrr_kes)*100).toFixed(1)}%` : '—'}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </>
  );
}
