// senti_control_centre/src/pages/analytics/Usage.tsx (stale pre-merge path fixed; real current path)

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { MetricCard } from '../../components/common/MetricCard';

export default function Usage() {
  // Real gap fixed: this page previously read dash.stats.total_api_calls_24h /
  // dash.stats.avg_latency_ms, but GET /api/v2/admin/dashboard
  // (core/api/src/api/admin.rs::get_dashboard) returns a FLAT object with
  // api_calls_24h and no stats wrapper at all - so `stats` was always {} and
  // every card silently rendered its hardcoded fallback ("148,932", "18 ms",
  // a totally made-up "482 req/sec" with no backing field whatsoever).
  const { data: dash, isLoading, isError } = useQuery({
    queryKey: ['admin-dashboard'],
    queryFn: () => adminApi.dashboard(),
  });

  const hasApiCalls = dash?.api_calls_24h != null;

  return (
    <>
      <PageHeader title="API Request Telemetry" subtitle="Real-time API request volumes and error rates" />
      <div className="grid-3" style={{ marginBottom: 18 }}>
        <MetricCard
          label="Total API Queries (24h)"
          value={isLoading ? '…' : hasApiCalls ? Number(dash.api_calls_24h).toLocaleString() : 'Unavailable'}
          color="blue"
        />
        <MetricCard
          label="Error Rate"
          value={isLoading ? '…' : dash?.error_rate_pct != null ? `${(dash.error_rate_pct * 100).toFixed(2)}%` : 'Unavailable'}
          color="green"
        />
        <MetricCard label="Open Incidents" value={isLoading ? '…' : dash?.open_incidents ?? 'Unavailable'} />
      </div>
      <div className="card">
        <div style={{ fontSize: 11, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 14 }}>Real-Time Throughput</div>
        <div style={{ padding: '40px', textAlign: 'center', color: 'var(--text-muted)', fontSize: 12 }}>
          {isError
            ? 'Could not load telemetry.'
            : 'Per-second/peak request-rate metrics are not tracked yet - this page currently shows the 24h aggregate count above only.'}
        </div>
      </div>
    </>
  );
}
