// senti_control_centre/src/pages/ml/ModelRegistry.tsx (stale pre-merge path fixed; real current path)

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';

export default function ModelRegistry() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);

  const { data: models, isLoading } = useQuery({
    queryKey: ['models'],
    queryFn: adminApi.models,
  });

  const promoteMut = useMutation({
    mutationFn: (id: string) => adminApi.promoteModel(id),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Model Promoted', message: 'Model promoted to production successfully.' });
      qc.invalidateQueries({ queryKey: ['models'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Promotion Failed', message: e.message }),
  });

  const archiveMut = useMutation({
    mutationFn: (id: string) => adminApi.archiveModel(id),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Model Archived', message: 'Model archived successfully.' });
      qc.invalidateQueries({ queryKey: ['models'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Archive Failed', message: e.message }),
  });

  return (
    <>
      <PageHeader title="Model Registry" subtitle="Manage machine learning model versions, promotions, and archiving" />
      <DataTable
        data={models || []}
        loading={isLoading}
        columns={[
          { key: 'name', header: 'Model Name', type: 'text', sortable: true },
          { key: 'version', header: 'Version', type: 'text' },
          { key: 'accuracy', header: 'Accuracy', render: (v: any) => <span>{(Number(v) * 100).toFixed(1)}%</span> },
          { key: 'latency_ms', header: 'Latency (ms)', render: (v: any) => <span>{v} ms</span> },
          { key: 'status', header: 'Status', type: 'badge',
            badgeMap: { production: { label: 'Production', variant: 'green' }, candidate: { label: 'Candidate', variant: 'blue' }, archived: { label: 'Archived', variant: 'gray' } } },
          { key: 'id', header: 'Actions', render: (id: any, row: any) => (
            <div style={{ display: 'flex', gap: 6 }}>
              {row.status === 'candidate' && (
                <Btn size="sm" onClick={() => promoteMut.mutate(id)}>Promote</Btn>
              )}
              {row.status !== 'archived' && (
                <Btn size="sm" variant="danger" onClick={() => archiveMut.mutate(id)}>Archive</Btn>
              )}
            </div>
          ) },
        ]}
      />
    </>
  );
}
