// frontend/apps/superadmin/src/pages/finance/Payments.tsx

import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { DataTable } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';
import { PageHeader } from '../../components/common/PageHeader';

export default function Payments() {
  const navigate = useNavigate();
  const [page, setPage] = useState(1);
  const { data: dash } = useQuery({ queryKey:['payment-dashboard'], queryFn: adminApi.paymentDashboard, refetchInterval:60_000 });
  const { data: txns, isLoading } = useQuery({
    queryKey: ['payments', page],
    queryFn:  () => adminApi.payments({ page, limit:25 }),
    placeholderData: (prev) => prev,
  });

  const d = dash || {};

  return (
    <>
      <PageHeader title="Payment Operations" subtitle="M-Pesa, card, and bank payment monitoring" />
      <div className="grid-4" style={{marginBottom:18}}>
        <MetricCard label="Success Rate (24h)"  value={d.success_rate ? `${d.success_rate.toFixed(1)}%` : '—'} color={d.success_rate>95?'green':d.success_rate>90?'amber':'red'} />
        <MetricCard label="Volume Today"        value={d.volume_today ? `KES ${Number(d.volume_today).toLocaleString()}` : '—'} color="green" />
        <MetricCard label="Failed Payments"     value={d.failed_today ?? '—'} color={d.failed_today>0?'amber':'green'} />
        <MetricCard label="M-Pesa Success Rate" value={d.mpesa_success_rate ? `${d.mpesa_success_rate.toFixed(1)}%` : '—'} color={d.mpesa_success_rate>95?'green':'amber'} />
      </div>

      <DataTable
        data={txns?.transactions || []}
        loading={isLoading}
        exportable
        exportFilename="payments"
        pagination={{ page, limit:25, total: txns?.total||0 }}
        onPageChange={setPage}
        columns={[
          {key:'tenant_name',   header:'Tenant',    type:'text', sortable:true},
          {key:'amount_kes',    header:'Amount',    type:'currency', sortable:true},
          {key:'method',        header:'Method',    type:'badge',
            badgeMap:{mpesa:{label:'M-Pesa',variant:'green'},card:{label:'Card',variant:'blue'},bank:{label:'Bank',variant:'gray'}}},
          {key:'status',        header:'Status',    type:'badge'},
          {key:'mpesa_receipt', header:'M-Pesa Ref',
            render:(v:any)=><span style={{fontFamily:'monospace',fontSize:10,color:'var(--text-secondary)'}}>{v||'—'}</span>},
          {key:'created_at',    header:'Time',      type:'date', sortable:true},
        ]}
        actions={[
          // #225: real inline "view history" affordance — jumps to the
          // Audit Chain page pre-filtered to this payment via the new
          // ?resource=&resource_id= query params list_audit_chain_log
          // now supports server-side.
          {label:'View history', variant:'ghost', onClick:(r:any)=>navigate(`/security/audit-chain?resource=payment&resource_id=${encodeURIComponent(r.transaction_id)}`)},
        ]}
      />
    </>
  );
}
