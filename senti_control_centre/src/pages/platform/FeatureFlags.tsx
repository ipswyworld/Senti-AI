// senti_control_centre/src/pages/platform/FeatureFlags.tsx (stale pre-merge path fixed; real current path)

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';

export default function FeatureFlags() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);

  const { data: flags, isLoading } = useQuery({
    queryKey: ['feature-flags'],
    queryFn: () => adminApi.flags(),
  });

  const toggleMut = useMutation({
    mutationFn: ({ key, enabled }: { key: string; enabled: boolean }) => adminApi.updateFlag(key, { enabled }),
    onSuccess: (_, vars) => {
      addNotif({
        type: vars.enabled ? 'success' : 'error',
        title: 'Feature Flag Updated',
        message: `${vars.key} is now ${vars.enabled ? 'ENABLED' : 'DISABLED'}.`
      });
      qc.invalidateQueries({ queryKey: ['feature-flags'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Update Failed', message: e.message }),
  });

  const displayFlags = flags || [];

  return (
    <>
      <PageHeader title="Feature Flags" subtitle="Toggle platform features dynamically without code deploys" />
      <DataTable
        data={displayFlags}
        loading={isLoading}
        columns={[
          { key: 'key', header: 'Flag Key', type: 'text', sortable: true },
          { key: 'description', header: 'Description', type: 'text' },
          { key: 'is_active', header: 'Status', render: (val: any) => val ? <span style={{ color: 'var(--accent-green-text)', fontWeight: 'bold' }}>Enabled</span> : <span style={{ color: 'var(--accent-red-text)' }}>Disabled</span> },
          { key: 'key', header: 'Actions', render: (key: any, row: any) => (
            <Btn
              size="sm"
              variant={row.is_active ? 'danger' : 'primary'}
              onClick={() => toggleMut.mutate({ key, enabled: !row.is_active })}
            >
              {row.is_active ? 'Disable' : 'Enable'}
            </Btn>
          ) }
        ]}
      />
    </>
  );
}
