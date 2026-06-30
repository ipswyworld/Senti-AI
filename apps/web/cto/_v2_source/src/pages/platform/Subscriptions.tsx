// frontend/apps/superadmin/src/pages/platform/Subscriptions.tsx

import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { DataTable, Badge } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';
import { PageHeader } from '../../components/common/PageHeader';

export default function Subscriptions() {
  const [page, setPage] = useState(1);
  const [status, setStatus] = useState('');

  const { data: subs,  isLoading } = useQuery({
    queryKey: ['subscriptions', page, status],
    queryFn:  () => adminApi.subscriptions({ page, limit:20, status:status||undefined }),
    placeholderData: (prev) => prev,
  });
  const { data: rev } = useQuery({ queryKey:['revenue'], queryFn: adminApi.revenue, refetchInterval: 60_000 });

  const r = rev || {};

  return (
    <>
      <PageHeader title="Subscriptions & Billing" subtitle="All active subscriptions across tiers" />
      <div className="grid-4" style={{marginBottom:18}}>
        <MetricCard label="MRR"           value={r.mrr_kes ? `KES ${Number(r.mrr_kes).toLocaleString()}` : '—'} color="green" />
        <MetricCard label="ARR"           value={r.arr_kes ? `KES ${Number(r.arr_kes).toLocaleString()}` : '—'} color="green" />
        <MetricCard label="Active Subs"   value={r.active_subs ?? '—'} />
        <MetricCard label="Churn Rate"    value={r.churn_rate_pct != null ? `${r.churn_rate_pct.toFixed(1)}%` : '—'} color={r.churn_rate_pct > 5 ? 'red' : 'green'} />
      </div>

      <div style={{display:'flex',gap:6,marginBottom:12}}>
        {['','active','past_due','trialing','cancelled','paused'].map(s=>(
          <button key={s} onClick={()=>setStatus(s)}
            style={{fontSize:10,fontWeight:700,padding:'4px 10px',borderRadius:6,cursor:'pointer',
              border:status===s?'none':'1px solid var(--border-color)',
              background:status===s?'#3B7FFF':'var(--bg-card)',
              color:status===s?'white':'var(--text-muted)',fontFamily:'inherit'}}>
            {s||'All'}
          </button>
        ))}
      </div>

      <DataTable
        data={subs?.subscriptions || []}
        loading={isLoading}
        exportable
        exportFilename="subscriptions"
        pagination={{ page, limit:20, total: subs?.total||0 }}
        onPageChange={setPage}
        columns={[
          {key:'tenant_name',    header:'Tenant',   type:'text',  sortable:true},
          {key:'tier',           header:'Tier',     type:'badge'},
          {key:'status',         header:'Status',   type:'badge'},
          {key:'amount_kes',     header:'Amount',   type:'currency', sortable:true},
          {key:'billing_cycle',  header:'Cycle',    type:'text'},
          {key:'payment_method', header:'Payment',  type:'badge',
            badgeMap:{mpesa:{label:'M-Pesa',variant:'green'},card:{label:'Card',variant:'blue'},bank:{label:'Bank',variant:'gray'}}},
          {key:'current_period_end',header:'Renews', type:'date', sortable:true},
          {key:'created_at',     header:'Started',  type:'date',  sortable:true},
        ]}
      />
    </>
  );
}
