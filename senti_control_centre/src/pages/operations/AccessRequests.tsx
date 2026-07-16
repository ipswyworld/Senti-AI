// senti_control_centre/src/pages/operations/AccessRequests.tsx (stale pre-merge path fixed; real current path)

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';

export default function AccessRequests() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);

  const { data: requests, isLoading } = useQuery({
    queryKey: ['jit-requests'],
    queryFn: () => adminApi.jitRequests(),
  });

  const approveMut = useMutation({
    mutationFn: ({ id, reason }: { id: string; reason: string }) => adminApi.approveJit(id, { reason }),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Elevation Approved', message: 'Just-In-Time access granted.' });
      qc.invalidateQueries({ queryKey: ['jit-requests'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Approval Failed', message: e.message }),
  });

  const denyMut = useMutation({
    mutationFn: ({ id, reason }: { id: string; reason: string }) => adminApi.denyJit(id, { reason }),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Elevation Denied', message: 'Access request was rejected.' });
      qc.invalidateQueries({ queryKey: ['jit-requests'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Rejection Failed', message: e.message }),
  });

  return (
    <>
      <PageHeader title="Just-In-Time (JIT) Elevation Requests" subtitle="Maker-checker approval queue for ephemeral privilege escalation" />
      <DataTable
        data={requests || []}
        loading={isLoading}
        columns={[
          { key: 'request_id', header: 'Request ID', type: 'text', sortable: true },
          { key: 'user_name', header: 'User', type: 'text', sortable: true },
          { key: 'requested_role', header: 'Requested Privilege', type: 'text' },
          { key: 'duration_minutes', header: 'Duration', render: (v: any) => <span>{v} mins</span> },
          { key: 'justification', header: 'Justification', type: 'text' },
          { key: 'status', header: 'Status', type: 'badge' },
          { key: 'request_id', header: 'Actions', render: (id: any, row: any) => (
            row.status === 'pending' ? (
              <div style={{ display: 'flex', gap: 6 }}>
                <Btn size="sm" onClick={() => approveMut.mutate({ id, reason: 'Approved JIT access' })}>Approve</Btn>
                <Btn size="sm" variant="danger" onClick={() => denyMut.mutate({ id, reason: 'Rejected JIT access' })}>Deny</Btn>
              </div>
            ) : <span>—</span>
          ) }
        ]}
      />
    </>
  );
}
