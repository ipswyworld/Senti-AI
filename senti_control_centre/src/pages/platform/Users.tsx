// frontend/apps/superadmin/src/pages/platform/Users.tsx

import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { DataTable } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { ConfirmDialog } from '../../components/common/ConfirmDialog';
import { QueryState } from '../../components/common/QueryState';
import { useNotificationStore } from '../../stores/notificationStore';
import { useApprovalGate } from '../../lib/useApprovalGate';

export default function AllUsers() {
  const qc      = useQueryClient();
  const navigate= useNavigate();
  const addNotif= useNotificationStore(s => s.add);
  const { gate } = useApprovalGate();
  const [page,   setPage]   = useState(1);
  const [search, setSearch] = useState('');
  const [tier,   setTier]   = useState('');
  const [confirm,setConfirm]= useState<{type:string;user:any}|null>(null);

  const { data, isLoading, error } = useQuery({
    queryKey: ['all-users', page, search, tier],
    queryFn:  () => adminApi.users({ page, limit:25, q:search, tier:tier||undefined }),
    placeholderData: (prev) => prev,
  });

  const suspendMut = useMutation({
    mutationFn: ({ hash, reason }: any) => adminApi.suspendUser(hash, reason),
    onSuccess: () => { addNotif({ type:'success', title:'User suspended', message:'' }); qc.invalidateQueries({ queryKey:['all-users'] }); setConfirm(null); },
    onError: (e:any) => addNotif({ type:'error', title:'Failed', message: e.message }),
  });

  const resetMut = useMutation({
    mutationFn: (hash: string) => adminApi.forcePasswordReset(hash),
    onSuccess: () => addNotif({ type:'success', title:'Password reset email sent', message:'' }),
    onError: (e:any) => addNotif({ type:'error', title:'Failed', message: e.message }),
  });

  const users = data?.users || [];

  return (
    <>
      <PageHeader title="All Platform Users" subtitle={`${data?.total ?? 0} users across all tenants`} />
      <div className="grid-4" style={{marginBottom:18}}>
        <MetricCard label="Total Users"   value={data?.total ?? '—'} />
        <MetricCard label="Active"        value={data?.stats?.active ?? '—'}    color="green" />
        <MetricCard label="MFA Enabled"   value={data?.stats?.mfa_enabled ?? '—'} />
        <MetricCard label="Active Sessions"value={data?.stats?.sessions_active ?? '—'} />
      </div>

      <div style={{display:'flex',gap:6,marginBottom:12}}>
        {['','personal','business','institutional'].map(t=>(
          <button key={t} onClick={()=>setTier(t)}
            style={{fontSize:10,fontWeight:700,padding:'4px 10px',borderRadius:6,cursor:'pointer',
              border:tier===t?'none':'1px solid var(--border-color)',
              background:tier===t?'#3B7FFF':'var(--bg-card)',
              color:tier===t?'white':'var(--text-muted)',fontFamily:'inherit'}}>
            {t||'All Tiers'}
          </button>
        ))}
      </div>

      {/* DataTable already renders its own loading/empty states internally
          (skeleton rows / "No records found") - QueryState here is only
          the shared error surface, so a failed fetch shows a real message
          instead of silently rendering as an empty table. */}
      <QueryState error={error}>
        <DataTable
          data={users}
          loading={isLoading}
          searchPlaceholder="Search by name, email, tenant..."
          onSearch={setSearch}
          exportable
          exportFilename="platform-users"
          pagination={{ page, limit:25, total: data?.total||0 }}
          onPageChange={setPage}
          columns={[
            {key:'display_name', header:'Name',    type:'text', sortable:true},
            {key:'email',        header:'Email',   type:'text'},
            {key:'tenant_name',  header:'Tenant',  type:'text', sortable:true},
            {key:'tier',         header:'Tier',    type:'badge'},
            {key:'status',       header:'Status',  type:'badge'},
            {key:'mfa_enabled',  header:'MFA',     type:'boolean'},
            {key:'last_login_at',header:'Last Login',type:'date', sortable:true},
            {key:'api_calls_today',header:'API Today',type:'number'},
            {key:'consent_given',header:'Consent', type:'boolean'},
          ]}
          actions={[
            {label:'Reset Pwd',  variant:'ghost',  onClick:(r)=>resetMut.mutate(r.hashed_profile)},
            {label:'Suspend',    variant:'danger', onClick:(r)=>setConfirm({type:'suspend',user:r}), hidden:(r)=>r.status!=='active'},
            // #225: real inline "view history" affordance — jumps to the
            // Audit Chain page pre-filtered to this record via the new
            // ?resource=&resource_id= query params list_audit_chain_log
            // now supports server-side.
            {label:'View history', variant:'ghost', onClick:(r)=>navigate(`/security/audit-chain?resource=user&resource_id=${encodeURIComponent(r.hashed_profile)}`)},
          ]}
        />
      </QueryState>

      <ConfirmDialog
        open={!!confirm}
        title="Suspend User"
        message={`Suspend ${confirm?.user?.display_name}? They will immediately lose access to the platform.`}
        variant="danger"
        confirmLabel="Suspend"
        onConfirm={() => {
          // #223: staged approval gate — if the acting staff member's
          // role requires approval, this queues a real pending
          // approval_requests row instead of suspending immediately.
          gate(
            {
              operationType: 'staff_user_suspend',
              description: `Suspend user ${confirm?.user?.display_name || confirm?.user?.hashed_profile}`,
              data: { hashed_profile: confirm?.user?.hashed_profile, reason: 'Suspended by staff action' },
              sourceId: confirm?.user?.hashed_profile,
            },
            () => suspendMut.mutate({ hash: confirm?.user?.hashed_profile, reason: 'Suspended by staff action' }),
          ).then((outcome) => { if (!outcome.executed) setConfirm(null); });
        }}
        onCancel={() => setConfirm(null)}
      />
    </>
  );
}
