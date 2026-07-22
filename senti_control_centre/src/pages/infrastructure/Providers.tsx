// senti_control_centre/src/pages/infrastructure/Providers.tsx
//
// Real cloud-provider inventory - core/api/src/api/admin.rs's
// list_providers/provider_nodes/provider_cost (routes.rs:201-203), which
// existed on the backend with no frontend page until this fix. Was an
// inline placeholder in App.tsx pointing users at Node Registry instead.

import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable, Badge } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';

const PROVIDER_COLORS: Record<string, string> = {
  aws: '#FF9900', gcp: '#34A853', hf_spaces: '#FFD700',
  on_prem: '#3B7FFF', oracle: '#F44336', hetzner: '#D50000', digitalocean: '#0080FF',
};

export default function Providers() {
  const [expanded, setExpanded] = useState<string | null>(null);

  const { data, isLoading } = useQuery({
    queryKey: ['providers'],
    queryFn: () => adminApi.providers(),
    refetchInterval: 60_000,
  });

  const providers: any[] = data?.providers || [];
  const totalNodes = providers.reduce((s, p) => s + (p.node_count || 0), 0);
  const totalCostToday = providers.reduce((s, p) => s + (p.cost_today_usd || 0), 0);
  const totalCostMtd = providers.reduce((s, p) => s + (p.cost_mtd_usd || 0), 0);

  const { data: nodeData } = useQuery({
    queryKey: ['provider-nodes', expanded],
    queryFn: () => adminApi.providerNodes(expanded as string),
    enabled: !!expanded,
  });

  return (
    <>
      <PageHeader title="Cloud Providers" subtitle="Every infrastructure account backing the platform, with live cost and node counts" />

      <div className="grid-3">
        <MetricCard label="Providers" value={String(providers.length)} />
        <MetricCard label="Total Nodes" value={String(totalNodes)} />
        <MetricCard label="Cost Today" value={`$${totalCostToday.toFixed(2)}`} sub={`$${totalCostMtd.toFixed(2)} MTD`} />
      </div>

      <DataTable
        data={providers}
        loading={isLoading}
        columns={[
          { key: 'name', header: 'Provider', type: 'text', sortable: true, render: (v: any, row: any) => (
            <span style={{ display: 'flex', alignItems: 'center', gap: 7 }}>
              <span style={{ width: 7, height: 7, borderRadius: '50%', background: PROVIDER_COLORS[row.provider_type] || 'var(--text-muted)' }} />
              {v}
            </span>
          ) },
          { key: 'provider_type', header: 'Type', type: 'text' },
          { key: 'region', header: 'Region', type: 'text' },
          { key: 'status', header: 'Status', type: 'badge' },
          { key: 'node_count', header: 'Nodes', type: 'text' },
          { key: 'cost_today_usd', header: 'Cost Today', render: (v: any) => <span style={{ fontFamily: 'monospace' }}>{v != null ? `$${Number(v).toFixed(2)}` : '—'}</span> },
          { key: 'cost_mtd_usd', header: 'Cost MTD', render: (v: any) => <span style={{ fontFamily: 'monospace' }}>{v != null ? `$${Number(v).toFixed(2)}` : '—'}</span> },
          { key: 'last_synced_at', header: 'Last Synced', type: 'date' },
          { key: 'provider_id', header: '', render: (id: any) => (
            <button
              onClick={() => setExpanded(expanded === id ? null : id)}
              style={{ background: 'none', border: 'none', color: 'var(--accent-blue-text)', cursor: 'pointer', fontSize: 11, fontWeight: 600 }}
            >
              {expanded === id ? 'Hide nodes' : 'View nodes'}
            </button>
          ) },
        ]}
      />

      {expanded && (
        <div className="card" style={{ marginTop: 14 }}>
          <p style={{ fontSize: 11, fontWeight: 700, color: 'var(--text-muted)', marginBottom: 10, textTransform: 'uppercase', letterSpacing: '.08em' }}>
            Nodes on this provider
          </p>
          {(nodeData?.nodes || []).length === 0 ? (
            <p style={{ fontSize: 12, color: 'var(--text-muted)' }}>
              No live node telemetry for this provider (only on-prem nodes report through the agent registry today).
            </p>
          ) : (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
              {nodeData.nodes.map((n: any) => (
                <div key={n.node_id} style={{ display: 'flex', alignItems: 'center', gap: 10, fontSize: 12 }}>
                  <Badge variant={n.online ? 'healthy' : 'down'}>{n.online ? 'Online' : 'Offline'}</Badge>
                  <span style={{ fontFamily: 'monospace' }}>{n.node_id}</span>
                  <span style={{ color: 'var(--text-muted)' }}>{n.role}</span>
                  <span style={{ color: 'var(--text-muted)', marginLeft: 'auto' }}>
                    CPU {n.cpu_percent}% · MEM {n.mem_percent}% · DISK {n.disk_percent}%
                  </span>
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </>
  );
}
