// senti_control_centre/src/pages/infrastructure/Alerts.tsx
//
// Real infrastructure alerts, computed live from the same node telemetry
// that powers Node Registry/Providers (agent.rs's list_nodes: cpu_percent/
// mem_percent/disk_percent/online per node - already real, never had an
// alerting view built on top of it). No fabricated alert history: there
// is no infra_alerts table in this codebase (confirmed by migration
// search), so rather than invent one, this derives alerts on read from
// whatever's currently true, the same "computed from real live data"
// pattern already used for Dashboard cards elsewhere in the app. Was
// previously an inline placeholder pointing at Incidents (a different,
// real, manually-tracked-case system - this page is its infra-signal
// complement, not a duplicate).

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable, Badge } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';

const CPU_WARN = 80, CPU_CRIT = 95;
const MEM_WARN = 80, MEM_CRIT = 95;
const DISK_WARN = 85, DISK_CRIT = 95;

type Alert = { severity: 'critical' | 'high' | 'medium'; node_id: string; role: string; message: string; metric: string };

function deriveAlerts(nodes: any[]): Alert[] {
  const alerts: Alert[] = [];
  for (const n of nodes) {
    if (!n.online) {
      alerts.push({ severity: 'critical', node_id: n.node_id, role: n.role, message: `No heartbeat for ${n.last_seen_s}s`, metric: 'availability' });
      continue; // resource metrics on an offline node are stale, not actionable
    }
    if (n.cpu_percent >= CPU_CRIT) alerts.push({ severity: 'critical', node_id: n.node_id, role: n.role, message: `CPU at ${n.cpu_percent}%`, metric: 'cpu' });
    else if (n.cpu_percent >= CPU_WARN) alerts.push({ severity: 'medium', node_id: n.node_id, role: n.role, message: `CPU at ${n.cpu_percent}%`, metric: 'cpu' });

    if (n.mem_percent >= MEM_CRIT) alerts.push({ severity: 'critical', node_id: n.node_id, role: n.role, message: `Memory at ${n.mem_percent}%`, metric: 'memory' });
    else if (n.mem_percent >= MEM_WARN) alerts.push({ severity: 'medium', node_id: n.node_id, role: n.role, message: `Memory at ${n.mem_percent}%`, metric: 'memory' });

    if (n.disk_percent >= DISK_CRIT) alerts.push({ severity: 'critical', node_id: n.node_id, role: n.role, message: `Disk at ${n.disk_percent}%`, metric: 'disk' });
    else if (n.disk_percent >= DISK_WARN) alerts.push({ severity: 'high', node_id: n.node_id, role: n.role, message: `Disk at ${n.disk_percent}%`, metric: 'disk' });
  }
  return alerts.sort((a, b) => (a.severity === 'critical' ? -1 : 1) - (b.severity === 'critical' ? -1 : 1));
}

export default function Alerts() {
  const { data, isLoading } = useQuery({
    queryKey: ['nodes-for-alerts'],
    queryFn: () => adminApi.nodes(),
    refetchInterval: 15_000,
  });

  const alerts = deriveAlerts(data?.nodes || []);
  const critical = alerts.filter(a => a.severity === 'critical').length;

  return (
    <>
      <PageHeader
        title="Infrastructure Alerts"
        subtitle="Live thresholds computed from node telemetry - not a stored alert log. For tracked, resolvable incidents, see Operations → Incidents."
      />

      <div className="grid-3">
        <MetricCard label="Active Alerts" value={String(alerts.length)} color={alerts.length > 0 ? 'amber' : 'default'} />
        <MetricCard label="Critical" value={String(critical)} color={critical > 0 ? 'red' : 'default'} />
        <MetricCard label="Nodes Monitored" value={String((data?.nodes || []).length)} />
      </div>

      {isLoading ? (
        <div className="card"><p style={{ fontSize: 12, color: 'var(--text-muted)' }}>Loading node telemetry…</p></div>
      ) : alerts.length === 0 ? (
        <div className="card">
          <p style={{ fontSize: 12, color: 'var(--text-muted)' }}>
            No active infrastructure alerts - every monitored node is online and within CPU/memory/disk thresholds.
          </p>
        </div>
      ) : (
        <DataTable
          data={alerts}
          columns={[
            { key: 'severity', header: 'Severity', type: 'badge' },
            { key: 'node_id', header: 'Node', render: (v: any) => <span style={{ fontFamily: 'monospace', fontSize: 11 }}>{v}</span> },
            { key: 'role', header: 'Role', type: 'text' },
            { key: 'metric', header: 'Metric', render: (v: any) => <Badge variant="gray">{v}</Badge> },
            { key: 'message', header: 'Detail', type: 'text' },
          ]}
        />
      )}
    </>
  );
}
