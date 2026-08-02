// senti_control_centre/src/pages/analytics/TenantAnalytics.tsx (stale pre-merge path fixed; real current path)

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';

export default function TenantAnalytics() {
  // Real gap fixed: this table previously rendered api_calls_today and
  // storage_mb columns that don't exist anywhere in GET /api/v2/admin/tenants'
  // real response (core/api/src/api/admin.rs::list_tenants only returns
  // tenant_id, name, tier, product_name, is_active, created_at, user_count) -
  // both columns always rendered their hardcoded '0'/'0 MB' fallback. Per-tenant
  // API/storage metering isn't tracked yet (see the capability audit's Usage
  // Analytics / Tenant Analytics findings) - show the columns that are real
  // instead of two that were silently fake.
  const { data: tenantData, isLoading } = useQuery({
    queryKey: ['tenants-list'],
    queryFn: () => adminApi.tenants(),
  });

  return (
    <>
      <PageHeader title="Multi-Tenant Analytics" subtitle="Compare tenant tier, activity status, and user counts" />
      <DataTable
        data={tenantData?.tenants || []}
        loading={isLoading}
        columns={[
          { key: 'name', header: 'Tenant Name', type: 'text', sortable: true },
          { key: 'product_name', header: 'Product', render: (v: any) => <span>{v || '—'}</span> },
          { key: 'tier', header: 'Tier', type: 'badge' },
          { key: 'is_active', header: 'Status', render: (v: any) => <span>{v ? 'Active' : 'Inactive'}</span>, sortable: true },
          { key: 'user_count', header: 'Users', render: (v: any) => <span>{v ?? '—'}</span>, sortable: true },
          { key: 'created_at', header: 'Created', render: (v: any) => <span>{v ? new Date(v).toLocaleDateString() : '—'}</span>, sortable: true },
        ]}
      />
      <div style={{ marginTop: 12, fontSize: 12, color: 'var(--text-muted)' }}>
        Per-tenant API call volume and storage usage aren't metered yet — not shown here rather than shown as a fake number.
      </div>
    </>
  );
}
