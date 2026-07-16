// senti_control_centre/src/pages/analytics/TenantAnalytics.tsx (stale pre-merge path fixed; real current path)

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';

export default function TenantAnalytics() {
  const { data: tenantData, isLoading } = useQuery({
    queryKey: ['tenants-list'],
    queryFn: () => adminApi.tenants(),
  });

  return (
    <>
      <PageHeader title="Multi-Tenant Analytics" subtitle="Compare tenant API request volume, resource consumption, and billing stats" />
      <DataTable
        data={tenantData?.tenants || []}
        loading={isLoading}
        columns={[
          { key: 'name', header: 'Tenant Name', type: 'text', sortable: true },
          { key: 'tier', header: 'Tier', type: 'badge' },
          { key: 'api_calls_today', header: 'API Queries (24h)', render: (v: any) => <span>{v ? Number(v).toLocaleString() : '0'}</span>, sortable: true },
          { key: 'storage_mb', header: 'Storage Used', render: (v: any) => <span>{v ? `${v} MB` : '0 MB'}</span>, sortable: true },
          { key: 'user_count', header: 'Active Users', render: (v: any) => <span>{v ?? '—'}</span>, sortable: true },
        ]}
      />
    </>
  );
}
