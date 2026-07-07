// web/superadmin/src/pages/platform/Approvals.tsx

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';

export default function Approvals() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);

  const { data: approvals, isLoading } = useQuery({
    queryKey: ['approvals'],
    queryFn: () => adminApi.approvals(),
  });

  const approveMut = useMutation({
    mutationFn: ({ id, note }: { id: string; note: string }) => adminApi.approveRequest(id, { note }),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Request Approved', message: 'Action approved successfully.' });
      qc.invalidateQueries({ queryKey: ['approvals'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Approval Failed', message: e.message }),
  });

  const rejectMut = useMutation({
    mutationFn: ({ id, note }: { id: string; note: string }) => adminApi.rejectRequest(id, { note }),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Request Rejected', message: 'Action rejected successfully.' });
      qc.invalidateQueries({ queryKey: ['approvals'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Rejection Failed', message: e.message }),
  });

  return (
    <>
      <PageHeader title="Maker-Checker Queue" subtitle="Approve or reject high-privilege platform actions" />
      <DataTable
        data={approvals || []}
        loading={isLoading}
        columns={[
          { key: 'id', header: 'Request ID', type: 'text', sortable: true },
          { key: 'request_type', header: 'Request Type', type: 'badge',
            badgeMap: {
              deploy: { label: 'Deploy', variant: 'blue' },
              config: { label: 'Config', variant: 'amber' },
              payroll: { label: 'Payroll', variant: 'green' },
              key_rotation: { label: 'Key Rotation', variant: 'purple' }
            }
          },
          { key: 'requested_by', header: 'Requested By', type: 'text' },
          { key: 'details', header: 'Details', type: 'text' },
          { key: 'status', header: 'Status', type: 'badge' },
          { key: 'id', header: 'Actions', render: (id: any, row: any) => (
            row.status === 'pending' ? (
              <div style={{ display: 'flex', gap: 6 }}>
                <Btn size="sm" onClick={() => approveMut.mutate({ id, note: 'Approved by superadmin' })}>Approve</Btn>
                <Btn size="sm" variant="danger" onClick={() => rejectMut.mutate({ id, note: 'Rejected by superadmin' })}>Reject</Btn>
              </div>
            ) : <span>—</span>
          ) },
        ]}
      />
    </>
  );
}
