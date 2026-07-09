// frontend/apps/superadmin/src/pages/finance/ERPConnections.tsx

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { DataTable, Badge } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { useNotificationStore } from '../../stores/notificationStore';

export default function ERPConnections() {
  const qc       = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);

  const { data, isLoading } = useQuery({
    queryKey: ['erp-connections'],
    queryFn:  adminApi.erpConnections,
    refetchInterval: 60_000,
  });

  const syncMut = useMutation({
    mutationFn: adminApi.forceERPSync,
    onSuccess: (_,id) => { addNotif({ type:'success', title:'Sync triggered', message: id }); qc.invalidateQueries({ queryKey:['erp-connections'] }); },
    onError: (e:any) => addNotif({ type:'error', title:'Sync failed', message: e.message }),
  });

  const connections = data?.connections || [];
  const healthy     = connections.filter((c:any)=>c.status==='active').length;
  const conflicts   = connections.reduce((a:any,c:any)=>a+(c.conflicts_pending||0),0);

  return (
    <>
      <PageHeader title="ERP Connections" subtitle="All ERP integrations across all tenants" />
      <div className="grid-4" style={{marginBottom:18}}>
        <MetricCard label="Total Connections" value={connections.length} />
        <MetricCard label="Active"            value={healthy}   color="green" />
        <MetricCard label="Conflicts Pending" value={conflicts} color={conflicts>0?'amber':'green'} />
        <MetricCard label="Total Records Synced" value={connections.reduce((a:any,c:any)=>a+(c.total_records_synced||0),0).toLocaleString()} />
      </div>

      <DataTable
        data={connections}
        loading={isLoading}
        exportable
        exportFilename="erp-connections"
        columns={[
          {key:'tenant_name',   header:'Tenant',   type:'text', sortable:true},
          {key:'erp_type',      header:'ERP',      type:'badge',
            badgeMap:{zoho_books:{label:'Zoho Books',variant:'blue'},quickbooks:{label:'QuickBooks',variant:'green'},
              sage:{label:'Sage',variant:'blue'},xero:{label:'Xero',variant:'blue'},odoo:{label:'Odoo',variant:'purple'}}},
          {key:'status',        header:'Status',   type:'badge'},
          {key:'erp_org_name',  header:'Org',      type:'text'},
          {key:'last_sync_at',  header:'Last Sync',type:'date', sortable:true},
          {key:'last_sync_status',header:'Sync Status',type:'badge',
            badgeMap:{success:{label:'Success',variant:'green'},failed:{label:'Failed',variant:'red'},
              running:{label:'Running',variant:'blue'}}},
          {key:'total_records_synced',header:'Records',type:'number'},
          {key:'conflicts_pending',   header:'Conflicts',
            render:(v:any)=><span style={{fontFamily:'monospace',fontSize:12,fontWeight:700,
              color:v>0?'var(--accent-amber-text)':'var(--accent-green-text)'}}>{v}</span>},
          {key:'last_error',    header:'Last Error',
            render:(v:any)=>v?<span style={{fontSize:9,color:'var(--accent-red-text)',maxWidth:120,overflow:'hidden',
              textOverflow:'ellipsis',display:'block',whiteSpace:'nowrap'}}>{v}</span>:<span style={{color:'var(--text-muted)'}}>—</span>},
        ]}
        actions={[
          {label:'Force Sync', variant:'primary', onClick:(r)=>syncMut.mutate(r.connection_id)},
        ]}
      />
    </>
  );
}
