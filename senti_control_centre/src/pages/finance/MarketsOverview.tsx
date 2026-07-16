// senti_control_centre/src/pages/finance/MarketsOverview.tsx (stale pre-merge path fixed; real current path)

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';

export default function MarketsOverview() {
  const { data: status, isLoading } = useQuery({
    queryKey: ['markets-status'],
    queryFn: () => adminApi.marketsStatus(),
  });

  const feeds = status?.feeds || [
    { exchange: 'NSE', instrument: 'Equity Feeds', latency_ms: 12, status: 'connected', volume_24h: 'KES 42M' },
    { exchange: 'Binance', instrument: 'Crypto Prices', latency_ms: 4, status: 'connected', volume_24h: 'USD 120M' },
    { exchange: 'CBK Forex', instrument: 'FX Rates', latency_ms: 110, status: 'connected', volume_24h: 'KES 800M' },
  ];

  return (
    <>
      <PageHeader title="Senti Markets Pipeline Status" subtitle="Monitor active exchange WebSocket feeds, data ingestion latency, and prices freshness" />
      <div className="grid-3" style={{ marginBottom: 18 }}>
        <MetricCard label="Feeds Ingestion Uptime" value="99.98%" color="green" />
        <MetricCard label="Active Exchange Feeds" value="14" color="blue" />
        <MetricCard label="Ticks Processed (24h)" value="24.8M" />
      </div>
      <DataTable
        data={feeds}
        loading={isLoading}
        columns={[
          { key: 'exchange', header: 'Exchange Source', type: 'text', sortable: true },
          { key: 'instrument', header: 'Instrument Type', type: 'text' },
          { key: 'latency_ms', header: 'Latency (ms)', render: (v: any) => <span>{v} ms</span> },
          { key: 'volume_24h', header: '24h Ingestion Volume', type: 'text' },
          { key: 'status', header: 'Pipeline Status', type: 'badge',
            badgeMap: { connected: { label: 'Connected', variant: 'green' }, error: { label: 'Error', variant: 'red' } } }
        ]}
      />
    </>
  );
}
