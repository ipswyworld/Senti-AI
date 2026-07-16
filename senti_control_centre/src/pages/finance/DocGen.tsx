// senti_control_centre/src/pages/finance/DocGen.tsx (stale pre-merge path fixed; real current path)

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';

export default function DocGen() {
  const { data: queue, isLoading } = useQuery({
    queryKey: ['docgen-queue'],
    queryFn: () => adminApi.docgenQueue(),
  });

  return (
    <>
      <PageHeader title="Document Generation Operations" subtitle="Monitor board packs, P9 forms, payslips, and ESG reports generation pipeline" />
      <DataTable
        data={queue || []}
        loading={isLoading}
        columns={[
          { key: 'job_id', header: 'Job ID', type: 'text', sortable: true },
          { key: 'tenant_name', header: 'Tenant Name', type: 'text', sortable: true },
          { key: 'doc_type', header: 'Doc Type', type: 'badge',
            badgeMap: {
              invoice: { label: 'Invoice', variant: 'blue' },
              board_pack: { label: 'Board Pack', variant: 'purple' },
              esg_report: { label: 'ESG Report', variant: 'green' },
              p9: { label: 'P9 Form', variant: 'amber' }
            }
          },
          { key: 'status', header: 'Status', type: 'badge',
            badgeMap: { pending: { label: 'Pending', variant: 'amber' }, processing: { label: 'Processing', variant: 'blue' }, completed: { label: 'Completed', variant: 'green' }, failed: { label: 'Failed', variant: 'red' } } },
          { key: 'duration_ms', header: 'Duration (ms)', render: (v: any) => <span>{v ? `${v} ms` : '—'}</span> },
          { key: 'created_at', header: 'Created Time', type: 'date', sortable: true }
        ]}
      />
    </>
  );
}
