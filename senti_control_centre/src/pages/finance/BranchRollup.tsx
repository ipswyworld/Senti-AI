// senti_control_centre/src/pages/finance/BranchRollup.tsx
//
// Real branch rollup reporting (task #211). Renders
// GET /api/v2/admin/branches/rollup — a real GROUP BY branch_id
// aggregation over canonical_payments, gated server-side through
// require_staff_middleware and branch-scoped RBAC (a staff member
// assigned to a single branch only ever gets that branch's row back;
// see core/api/src/api/admin.rs::branch_rollup for the full reasoning).

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { DataTable } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';
import { PageHeader } from '../../components/common/PageHeader';

export default function BranchRollup() {
  const { data, isLoading, error } = useQuery({
    queryKey: ['branch-rollup'],
    queryFn:  adminApi.branchRollup,
    refetchInterval: 60_000,
  });

  const branches: any[] = data?.branches || [];
  const totalAmount = branches.reduce((sum, b) => sum + Number(b.total_amount || 0), 0);
  const totalPayments = branches.reduce((sum, b) => sum + Number(b.payment_count || 0), 0);

  return (
    <>
      <PageHeader title="Branch Rollup" subtitle="Payment volume and activity aggregated per branch" />
      <div className="grid-4" style={{marginBottom:18}}>
        <MetricCard label="Branches"        value={branches.length || '—'} />
        <MetricCard label="Total Payments"  value={totalPayments || '—'} />
        <MetricCard label="Total Volume"    value={totalAmount ? `KES ${Number(totalAmount).toLocaleString()}` : '—'} color="green" />
      </div>

      <DataTable
        data={branches}
        loading={isLoading}
        error={error ? String(error) : null}
        exportable
        exportFilename="branch-rollup"
        emptyMessage="No branches configured yet"
        columns={[
          {key:'branch_name',   header:'Branch',     type:'text', sortable:true},
          {key:'branch_code',   header:'Code',        type:'text', sortable:true},
          {key:'region',        header:'Region',      type:'text', sortable:true,
            render:(v:any)=> v || '—'},
          {key:'tenant_id',     header:'Tenant',      type:'text',
            render:(v:any)=><span style={{fontFamily:'monospace',fontSize:10,color:'var(--text-secondary)'}}>{v||'—'}</span>},
          {key:'payment_count', header:'Payments',    type:'number', sortable:true},
          {key:'total_amount',  header:'Volume',      type:'currency', sortable:true},
        ]}
      />
    </>
  );
}
