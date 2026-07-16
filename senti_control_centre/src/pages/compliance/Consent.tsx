// senti_control_centre/src/pages/compliance/Consent.tsx (stale pre-merge path fixed; real current path)

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';

export default function Consent() {
  const { data: consent, isLoading } = useQuery({
    queryKey: ['consent-records'],
    queryFn: () => adminApi.consentRecords(),
  });

  return (
    <>
      <PageHeader title="Consent Records Registry" subtitle="Track user-opt-in permissions and regulatory data access agreements" />
      <DataTable
        data={consent || []}
        loading={isLoading}
        columns={[
          { key: 'user_id', header: 'User Hash ID', type: 'text', sortable: true },
          { key: 'purpose', header: 'Consent Purpose', type: 'text' },
          { key: 'granted_at', header: 'Granted Time', type: 'date', sortable: true },
          { key: 'withdrawn_at', header: 'Withdrawn Time', render: (v: any) => v ? <span style={{ color: 'var(--accent-red-text)' }}>{new Date(v).toLocaleDateString()}</span> : <span style={{ color: 'var(--accent-green-text)' }}>Active</span> }
        ]}
      />
    </>
  );
}
