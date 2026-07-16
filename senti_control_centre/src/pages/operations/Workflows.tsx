// senti_control_centre/src/pages/operations/Workflows.tsx (stale pre-merge path fixed; real current path)

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';

export default function Workflows() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);

  const { data: rules, isLoading } = useQuery({
    queryKey: ['workflow-rules'],
    queryFn: () => adminApi.workflowRules(),
  });

  const toggleMut = useMutation({
    mutationFn: ({ id, active }: { id: string; active: boolean }) => adminApi.toggleWorkflow(id, active),
    onSuccess: (_, vars) => {
      addNotif({
        type: vars.active ? 'success' : 'error',
        title: 'Rule Status Updated',
        message: `Workflow rule is now ${vars.active ? 'ACTIVE' : 'INACTIVE'}.`
      });
      qc.invalidateQueries({ queryKey: ['workflow-rules'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Update Failed', message: e.message }),
  });

  const displayRules = rules || [];

  return (
    <>
      <PageHeader title="Workflow Engine & SLA Settings" subtitle="Configure and monitor platform automation triggers and maker-checker rules" />
      <DataTable
        data={displayRules}
        loading={isLoading}
        columns={[
          { key: 'rule_id', header: 'Rule ID', type: 'text', sortable: true },
          { key: 'event_trigger', header: 'Event Trigger', type: 'text', sortable: true },
          { key: 'action', header: 'Action Target', type: 'text' },
          { key: 'is_active', header: 'Status', render: (val: any) => val ? <span style={{ color: 'var(--accent-green-text)', fontWeight: 'bold' }}>Active</span> : <span style={{ color: 'var(--accent-red-text)' }}>Inactive</span> },
          { key: 'rule_id', header: 'Actions', render: (id: any, row: any) => (
            <Btn
              size="sm"
              variant={row.is_active ? 'danger' : 'primary'}
              onClick={() => toggleMut.mutate({ id, active: !row.is_active })}
            >
              {row.is_active ? 'Deactivate' : 'Activate'}
            </Btn>
          ) }
        ]}
      />
    </>
  );
}
