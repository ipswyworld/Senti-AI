// frontend/apps/superadmin/src/pages/security/Sessions.tsx

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { DataTable } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { ConfirmDialog } from '../../components/common/ConfirmDialog';
import { useState } from 'react';
import { useNotificationStore } from '../../stores/notificationStore';

export default function Sessions() {
  const qc       = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);
  const [confirm,setConfirm] = useState<any>(null);

  const { data, isLoading } = useQuery({
    queryKey: ['sessions'],
    queryFn:  adminApi.activeSessions,
    refetchInterval: 30_000,
  });

  const forceLogoutMut = useMutation({
    mutationFn: (id: string) => adminApi.forceLogout(id),
    onSuccess: () => {
      addNotif({ type:'success', title:'Session terminated', message:'' });
      qc.invalidateQueries({ queryKey:['sessions'] });
      setConfirm(null);
    },
    onError: (e:any) => addNotif({ type:'error', title:'Failed', message: e.message }),
  });

  const sessions = data?.sessions || [];

  return (
    <>
      <PageHeader
        title="Active Sessions"
        subtitle={`${sessions.length} concurrent sessions`}
        actions={
          <Btn variant="danger" onClick={()=>setConfirm({type:'all'})}>
            Force Logout All
          </Btn>
        }
      />
      <div className="grid-4" style={{marginBottom:18}}>
        <MetricCard label="Active Sessions" value={sessions.length} />
        <MetricCard label="MFA Sessions"    value={sessions.filter((s:any)=>s.is_mfa).length} color="green" />
        <MetricCard label="Non-MFA"         value={sessions.filter((s:any)=>!s.is_mfa).length} color={sessions.filter((s:any)=>!s.is_mfa).length>0?'amber':'green'} />
        <MetricCard label="Unique Users"    value={new Set(sessions.map((s:any)=>s.user_id)).size} />
      </div>

      <DataTable
        data={sessions}
        loading={isLoading}
        columns={[
          {key:'display_name', header:'User',      type:'text', sortable:true},
          {key:'tenant_id',    header:'Tenant',    type:'text'},
          {key:'ip_address',   header:'IP',
            render:(v:any)=><span style={{fontFamily:'monospace',fontSize:10,color:'var(--text-secondary)'}}>{v}</span>},
          {key:'is_mfa',       header:'MFA',       type:'boolean'},
          {key:'created_at',   header:'Started',   type:'date', sortable:true},
          {key:'expires_at',   header:'Expires',   type:'date'},
          {key:'user_agent',   header:'Agent',
            render:(v:any)=><span style={{fontSize:9,color:'var(--text-muted)',
              maxWidth:160,overflow:'hidden',textOverflow:'ellipsis',display:'block',whiteSpace:'nowrap'}}>{v}</span>},
        ]}
        actions={[
          {label:'Force Logout', variant:'danger', onClick:(r)=>setConfirm({type:'single',session:r})},
        ]}
      />

      <ConfirmDialog
        open={!!confirm}
        title={confirm?.type==='all' ? 'Force Logout All Sessions' : 'Force Logout Session'}
        message={confirm?.type==='all'
          ? 'This will immediately terminate ALL active sessions across all users and tenants. They will need to log in again.'
          : `Terminate session for ${confirm?.session?.display_name}? They will be logged out.`}
        variant="danger"
        confirmLabel="Force Logout"
        onConfirm={() => {
          if (confirm?.type==='all') {
            sessions.forEach((s:any) => forceLogoutMut.mutate(s.session_id));
          } else {
            forceLogoutMut.mutate(confirm?.session?.session_id);
          }
        }}
        onCancel={() => setConfirm(null)}
      />
    </>
  );
}
