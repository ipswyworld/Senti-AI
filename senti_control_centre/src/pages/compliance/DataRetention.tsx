// senti_control_centre/src/pages/compliance/DataRetention.tsx (stale pre-merge path fixed; real current path)

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';

export default function DataRetention() {
  const { data: retention, isLoading } = useQuery({
    queryKey: ['data-retention'],
    queryFn: () => adminApi.dataRetention(),
  });

  return (
    <>
      <PageHeader title="Data Retention & Deletion Schedule" subtitle="Configure and monitor automatic data purging cycles for various entities" />
      <DataTable
        data={retention || []}
        loading={isLoading}
        columns={[
          { key: 'entity_type', header: 'Entity Category', type: 'text', sortable: true },
          { key: 'retention_days', header: 'Retention Period', render: (v: any) => <span>{v} Days</span> },
          { key: 'action_type', header: 'Action', type: 'badge',
            badgeMap: { delete: { label: 'Hard Delete', variant: 'red' }, anonymize: { label: 'Anonymize', variant: 'blue' } } },
          { key: 'last_run_at', header: 'Last Execution Run', type: 'date', sortable: true },
        ]}
      />
    </>
  );
}
